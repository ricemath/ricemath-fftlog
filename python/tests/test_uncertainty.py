"""Given transform samples, when bindings run, then values and variances agree."""
from __future__ import annotations

import cmath
import math
import random
import struct
import unittest
from collections.abc import Callable
from functools import partial
from pathlib import Path

import pyrmathfftlog as api  # pyright: ignore[reportMissingImports]

__all__ = ["Uncertainty"]


class Uncertainty(unittest.TestCase):
    def test_given_fixtures_when_real_transforms_run_then_bits_and_direct_variances_match(self) -> None:
        rows = 0
        for line in (Path(__file__).resolve().parents[2] / "tests/fixtures/values.tsv").read_text().splitlines()[2:]:
            fn, args, *_ = line.split("\t")
            if fn != "fht":
                continue
            fields = args.split(";")
            a = [float(v) for v in fields[4].split(",")]
            p = (float(fields[0]), float(fields[2]), float(fields[3]), float(fields[1]))
            sigma = [0.01 * (i + 1) for i in range(len(a))]
            for transform in (api.fht, api.ifht, api.spherical_bessel, api.ispherical_bessel):
                values = transform(a, *p)
                got, std = transform(a, *p, std_dev=sigma)
                self.assertEqual(struct.pack(f"{len(a)}d", *values), struct.pack(f"{len(a)}d", *got))
                variance = [0.0] * len(a)
                for j in range(len(a)):
                    basis = [0.0] * len(a)
                    basis[j] = sigma[j]
                    column = transform(basis, *p)
                    variance = [v + x*x for v, x in zip(variance, column, strict=True)]
                for s, v in zip(std, variance, strict=True):
                    self.assertAlmostEqual(s*s, v, delta=2e-10 * max(1.0, v))
                self.assertEqual(transform(a, *p, std_dev=0.0)[1], [0.0] * len(a))
                self.assertEqual(transform(a, *p, std_dev=0.1), transform(a, *p, std_dev=[0.1] * len(a)))
            rows += 1
        self.assertGreater(rows, 0)

    def test_given_mellin_samples_when_uncertainty_runs_then_covariance_matches_direct_sum(self) -> None:
        for n in (1, 4, 5, 8):
            a = [float(j + 1) for j in range(n)]
            sigma = [.01 * (j+1) for j in range(n)]
            dln, c = .25, .3
            values = api.mellin(a, dln, c)
            got, cov = api.mellin(a, dln, c, std_dev=sigma)
            self.assertEqual(got, values)
            for m, (v, triple) in enumerate(zip(got, cov, strict=True)):
                frequency = m if m <= n//2 else m-n
                kernel = [dln * cmath.exp((c + 2j*math.pi*frequency/(n*dln)) * (j-(n-1)/2)*dln) for j in range(n)]
                exact = sum(x*k for x, k in zip(a, kernel, strict=True))
                self.assertAlmostEqual(v.real, exact.real, places=12)
                self.assertAlmostEqual(v.imag, exact.imag, places=12)
                want = (sum((s*k.real)**2 for s, k in zip(sigma, kernel, strict=True)),
                        sum((s*k.imag)**2 for s, k in zip(sigma, kernel, strict=True)),
                        sum(s*s*k.real*k.imag for s, k in zip(sigma, kernel, strict=True)))
                for g, w in zip(triple, want, strict=True):
                    self.assertAlmostEqual(g, w, places=12)
            for g, w in zip(api.inverse_mellin(got, dln, c), a, strict=True):
                self.assertAlmostEqual(g, w, places=12)
            self.assertEqual(api.mellin(a, dln, c, std_dev=0.0)[1], [(0., 0., 0.)]*n)
            self.assertEqual(api.mellin(a, dln, c, std_dev=.1), api.mellin(a, dln, c, std_dev=[.1]*n))

    def test_given_invalid_std_dev_when_called_then_error_names_std_dev(self) -> None:
        calls: list[Callable[..., object]] = [partial(f, [1.]*4, 0., .25, 0., 0.)
                                             for f in (api.fht, api.ifht, api.spherical_bessel, api.ispherical_bessel)]
        calls.append(partial(api.mellin, [1.]*4, .25, .3))
        for call in calls:
            for sigma in (-.1, math.nan, math.inf, -math.inf, [], [.1]*3, [.1]*5, [.1, -.1, .1, .1], [math.nan]*4):
                with self.assertRaises(api.FftlogError) as ctx:
                    call(std_dev=sigma)
                self.assertEqual(ctx.exception.name, "std_dev")

    def test_given_ogata_callable_when_run_then_gaussian_pair_and_errors_match(self) -> None:
        for nu in (0, 1):
            k = 1.0
            value, estimate = api.hankel_ogata(lambda x, nu=nu: x**nu * math.exp(-x*x/2), nu, k, 2000, .005)
            self.assertAlmostEqual(value, k**nu * math.exp(-k*k/2), delta=1e-6)
            self.assertLess(estimate, 1e-5)
        for nu, k, n, h, name in ((-1, 1., 4, .1, "nu"), (0, 0., 4, .1, "k"),
                                  (0, 1., 0, .1, "n"), (0, 1., 4, math.nan, "h")):
            with self.assertRaises(api.FftlogError) as ctx:
                api.hankel_ogata(lambda x: x, nu, k, n, h)
            self.assertEqual(ctx.exception.name, name)
        with self.assertRaises(api.FftlogError) as ctx:
            api.hankel_ogata(lambda _: math.nan, 0, 1., 4, .1)
        self.assertEqual(ctx.exception.name, "f")

    def test_given_covariance_when_amplitude_phase_runs_then_fixed_seed_monte_carlo_agrees(self) -> None:
        rng = random.Random(31)
        count = 10000
        samples = [complex(3. + rng.gauss(0., .001), 4. + rng.gauss(0., .002)) for _ in range(count)]
        actual = api.amplitude_phase_std(3., 4., 1e-6, 4e-6, 0.)
        for values, want in (([abs(z) for z in samples], actual[0]), ([cmath.phase(z) for z in samples], actual[1])):
            mean = sum(values) / count
            std = math.sqrt(sum((x-mean)**2 for x in values)/(count-1))
            self.assertAlmostEqual(std, want, delta=.04*want)
        with self.assertRaises(api.FftlogError) as ctx:
            api.amplitude_phase_std(.01, 0., .01, .01, 0.)
        self.assertEqual(ctx.exception.name, "y")

    def test_given_sizes_when_scratch_len_runs_then_mellin_and_fht_u_lengths_follow_the_rule(self) -> None:
        for n in (1, 2, 3, 8, 100, 256):
            self.assertGreaterEqual(api.mellin_scratch_len(n), n)
            self.assertGreaterEqual(api.fht_u_scratch_len(n), 2 * n)
            self.assertEqual(api.fht_u_scratch_len(n) - 2 * n, api.mellin_scratch_len(n) - n)
        self.assertEqual(api.fht_u_scratch_len(8), 16 + (api.mellin_scratch_len(8) - 8))
        for name in ("mellin_scratch_len", "fht_u_scratch_len"):
            with self.assertRaises(api.FftlogError):
                getattr(api, name)(0)
