"""Number-form dispatch and registry coverage."""

from __future__ import annotations

import csv
import inspect
import os
import subprocess
import sys
import unittest
from fractions import Fraction
from pathlib import Path
from unittest.mock import patch

import pyrmathfftlog as api
from pyrmathfftlog import _native

ROOT = Path(__file__).resolve().parents[2]


class NumberForms(unittest.TestCase):
    def test_registry_coverage(self) -> None:
        from pyrmathfftlog._number_forms import FORMS, OMITTED

        page = (ROOT / 'python/README.md').read_text()
        with (ROOT / 'docs/number-forms.tsv').open() as stream:
            for row in csv.DictReader(stream, delimiter='\t'):
                for form in ('f32', 'ratio', 'integer'):
                    key = (row['function'], form)
                    if row[form] != '-':
                        self.assertTrue(key in FORMS or key in OMITTED, key)
                        if key in OMITTED:
                            self.assertIn(OMITTED[key], page)
                        else:
                            self.assertTrue(callable(getattr(api, key[0])))
                    else:
                        self.assertNotIn(key, FORMS)

    def test_rounded_ratios_and_integers(self) -> None:
        examples = [
            ('reciprocal_center', [2., 0.]),
            ('low_ringing_offset', [0., 0., .25, 0.]),
            ('amplitude_phase_std', [3., 4., .01, .01, 0.]),
        ]
        for name, values in examples:
            fn = getattr(api, name)
            with self.subTest(name=name):
                self.assertEqual(fn(*map(Fraction, values)), fn(*values))
                integers = [int(v) if v.is_integer() else Fraction(v) for v in values]
                self.assertEqual(fn(*integers), fn(*values))
                for mixed in (False, True):
                    bad = list(values if mixed else map(Fraction, values))
                    bad[0] = 2**53 + 1
                    with self.assertRaises(api.FftlogError):
                        fn(*bad)
                with self.assertRaises(api.FftlogError):
                    fn(True, *values[1:])

    def test_zero_denominator(self) -> None:
        from pyrmathfftlog._form_support import ratio

        with self.assertRaises(api.FftlogError):
            ratio('center', _native.Ratio(1, 0))
        with self.assertRaises(ZeroDivisionError):
            Fraction(1, 0)

    def test_plain_call_has_same_bits(self) -> None:
        from pyrmathfftlog._number_forms import PLAIN

        for name, args in (('reciprocal_center', (2., 0.)),
                           ('low_ringing_offset', (0., 0., .25, 0.)),
                           ('log_grid', (2., .5, 3)),
                           ('coefficients', (0., 0., 8, .25, 0.)),
                           ('amplitude_phase_std', (3., 4., .01, .01, 0.))):
            with self.subTest(name=name):
                self.assertEqual(repr(getattr(api, name)(*args)), repr(PLAIN[name](*args)))
                self.assertEqual(inspect.signature(getattr(api, name)), inspect.signature(PLAIN[name]))

    def test_no_numpy_import(self) -> None:
        code = 'import pyrmathfftlog, sys; assert "numpy" not in sys.modules'
        subprocess.run([sys.executable, '-c', code], check=True,
                       env=os.environ | {'PYTHONPATH': str(ROOT / 'python')})

    def test_native_f32_without_numpy(self) -> None:
        from pyrmathfftlog._form_support import single_call
        from pyrmathfftlog._number_forms import FORMS, PLAIN

        examples = {
            'reciprocal_center': (2., 0.),
            'low_ringing_offset': (0., 0., .25, 0.),
            'log_grid': (2., .5, 3),
            'coefficients': (0., 0., 8, .25, 0.),
            'amplitude_phase_std': (3., 4., .01, .01, 0.),
        }
        self.assertEqual(set(examples), {n for n, f in FORMS if f == 'f32'})
        for name, args in examples.items():
            values = dict(zip(inspect.signature(PLAIN[name]).parameters, args, strict=True))
            real_names = tuple(n for n in values if n != 'n')
            got = single_call(name, values, real_names, float)
            want = PLAIN[name](*args)
            actual = got if isinstance(got, (list, tuple)) else [got]
            expected = want if isinstance(want, (list, tuple)) else [want]
            for a, b in zip(actual, expected, strict=True):
                self.assertLessEqual(abs(a - b), 2e-5 * max(1, abs(b)))

    def test_mixed_float_path_and_limits(self) -> None:
        from pyrmathfftlog._number_forms import PLAIN

        with patch.object(_native, 'call', wraps=_native.call) as call:
            self.assertEqual(api.reciprocal_center(2, 0.),
                             PLAIN['reciprocal_center'](2., 0.))
            self.assertTrue(all(c.args[0] == 'reciprocal_center' for c in call.call_args_list))
        self.assertEqual(api.reciprocal_center(Fraction(3, 2), 0.),
                         api.reciprocal_center(1.5, 0.))
        for value in (2**53 + 1, 2**1024):
            with self.assertRaises(api.FftlogError):
                api.reciprocal_center(value, 0.)
        with self.assertRaises(api.FftlogOverflowError):
            api.reciprocal_center(Fraction(1, 2**64), Fraction(0))
        for values in ((Fraction(-1), Fraction(0)), (Fraction(0), Fraction(0))):
            with self.assertRaises(api.FftlogError):
                api.reciprocal_center(*values)
        self.assertEqual(api.amplitude_phase_std(3, 4, 1, 1, 0),
                         api.amplitude_phase_std(3., 4., 1., 1., 0.))

    def test_f32_examples_and_range(self) -> None:
        try:
            import numpy as np
        except ImportError:
            self.skipTest('numpy is optional')
        from pyrmathfftlog._number_forms import PLAIN

        examples = [('reciprocal_center', (2., 0.)),
                    ('low_ringing_offset', (0., 0., .25, 0.)),
                    ('log_grid', (2., .5, 3)),
                    ('coefficients', (0., 0., 8, .25, 0.)),
                    ('amplitude_phase_std', (3., 4., .01, .01, 0.))]
        for name, args in examples:
            real = [p.name for p in inspect.signature(PLAIN[name]).parameters.values()
                    if p.name != 'n']
            converted = [np.float32(v) if p in real else v
                         for p, v in zip(inspect.signature(PLAIN[name]).parameters, args)]
            with self.subTest(name=name):
                with patch.object(_native, 'call', wraps=_native.call) as call:
                    got = getattr(api, name)(*converted)
                    self.assertEqual(call.call_args.args[0], name + '_f32')
                want = PLAIN[name](*args)
                flat_got = got if isinstance(got, (list, tuple)) else [got]
                flat_want = want if isinstance(want, (list, tuple)) else [want]
                for a, b in zip(flat_got, flat_want, strict=True):
                    self.assertLessEqual(abs(a - b), 2e-5 * max(1, abs(b)))
        with self.assertRaises(api.FftlogError):
            api.reciprocal_center(np.float32(float('inf')), np.float32(0))
        from pyrmathfftlog._form_support import real32

        with self.assertRaises(api.FftlogOverflowError):
            real32('center', 1e40)


if __name__ == '__main__':
    unittest.main(defaultTest=NumberForms.__name__)
