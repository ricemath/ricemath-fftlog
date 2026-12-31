"""Tests of pyrmathfftlog: coverage, fixture replay, errors and threads. Standard library only."""

from __future__ import annotations

import inspect
import re
import threading
import unittest
from pathlib import Path

import pyrmathfftlog as api  # pyright: ignore[reportMissingImports]

__all__ = ["Coverage", "Errors", "Replay", "Threads"]

ROOT = Path(__file__).resolve().parents[2]
EPS = 2.0**-52


def _lst(s: str) -> list[float]:
    return [float(x) for x in s.split(",")]


def _flat(values: list[complex]) -> list[float]:
    return [part for z in values for part in (z.real, z.imag)]


def _near(test: unittest.TestCase, got: list[float], want: list[float], scale: float) -> None:
    test.assertEqual(len(got), len(want))
    for i, (g, w) in enumerate(zip(got, want, strict=True)):
        test.assertLessEqual(abs(g - w), 512 * EPS * scale, f"[{i}] {g} {w}")


class Coverage(unittest.TestCase):
    def test_each_public_rust_function_has_a_typed_documented_function(self) -> None:
        names: set[str] = set()
        for part in ("gamma", "coefficient", "transform", "grid", "complex", "spherical", "mellin", "ogata", "uncertainty"):
            source = (ROOT / "src" / f"{part}.rs").read_text()
            names.update(re.findall(r"^\s*pub (?:const )?fn (\w+)", source, re.MULTILINE))
        trait = (ROOT / "src" / "float.rs").read_text().split("pub trait Float:")[1]
        trait = trait.split("macro_rules!")[0]
        names.update(re.findall(r"^\s*fn (\w+)\(", trait, re.MULTILINE))
        self.assertGreaterEqual(len(names), 15)
        for name in sorted(names - {"fht_u", "ifht_u", "spherical_bessel_u", "ispherical_bessel_u", "mellin_u", "reciprocal_center_u"}):
            fn = getattr(api, name, None)
            assert fn is not None and callable(fn), f"missing function {name}"
            self.assertTrue(fn.__doc__ and "Example" in fn.__doc__, f"no docstring {name}")
            sig = inspect.signature(fn)
            self.assertIsNot(sig.return_annotation, inspect.Signature.empty, name)
            for p in sig.parameters.values():
                self.assertIsNot(p.annotation, inspect.Parameter.empty, f"{name}.{p.name}")

    def test_package_data(self) -> None:
        self.assertTrue((ROOT / "python/pyrmathfftlog/py.typed").is_file())
        toml = (ROOT / "python/pyproject.toml").read_text()
        version = re.search(r'^version = "(.*)"', (ROOT / "Cargo.toml").read_text(), re.MULTILINE)
        assert version is not None
        self.assertIn(f'version = "{version.group(1)}"', toml)
        self.assertIn("dependencies = []", toml)
        self.assertIn("MIT OR Apache-2.0", toml)


class Replay(unittest.TestCase):
    def test_fixtures_match_the_rust_results(self) -> None:
        counts: dict[str, int] = {}
        lines = (ROOT / "tests/fixtures/values.tsv").read_text().split("\n")[2:]
        for line in lines:
            if not line:
                continue
            fn, arg_text, _err, value_text, scale_text = line.split("\t")
            a = arg_text.split(";")
            scale = float(scale_text) if scale_text else 1.0
            want = _lst(value_text) if value_text else []
            counts[fn] = counts.get(fn, 0) + 1
            if fn == "ln_gamma":
                got = _flat([api.ln_gamma(complex(float(a[0]), float(a[1])))])
            elif fn == "low_ringing_offset":
                got = [api.low_ringing_offset(*(float(x) for x in a))]
            elif fn == "coefficients":
                got = _flat(api.coefficients(float(a[0]), float(a[1]), int(a[2]), float(a[3]), float(a[4])))
            elif fn == "fht":
                got = api.fht(_lst(a[4]), mu=float(a[0]), dln=float(a[2]), offset=float(a[3]), bias=float(a[1]))
            elif fn == "gaussian_pair":
                data = _lst(a[2])
                got = api.fht(data, mu=float(a[0]), dln=float(a[1]), offset=0.0, bias=0.0)
                self.assertEqual(len(got), len(data))
                continue
            else:
                self.fail(f"unknown fixture function {fn}")
            _near(self, got, want, scale)
        self.assertEqual(
            counts, {"ln_gamma": 72, "low_ringing_offset": 18, "coefficients": 36, "fht": 18, "gaussian_pair": 2}
        )

    def test_round_trip_and_types(self) -> None:
        data = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]
        back = api.ifht(api.fht(data, 0.5, 0.25, 0.0, 0.0), 0.5, 0.25, 0.0, 0.0)
        _near(self, back, data, 8.0)
        self.assertIsInstance(api.fht_scratch_len(8), int)
        self.assertEqual(len(api.log_grid(2.0, 0.5, 5)), 5)
        self.assertAlmostEqual(api.log_grid(2.0, 0.5, 5)[2], 2.0, places=13)
        self.assertEqual(api.new(1.0, 2.0), 1 + 2j)
        self.assertTrue(api.is_finite(1.0))
        self.assertEqual(api.hypot(3.0, 4.0), 5.0)


class Errors(unittest.TestCase):
    def fails(self, call: object, name: str, kind: str | None = None) -> api.FftlogError:
        assert callable(call)
        with self.assertRaises(api.FftlogError) as ctx:
            call()
        err = ctx.exception
        self.assertIsInstance(err, ValueError)
        self.assertEqual(err.name, name)
        self.assertTrue(err.reason)
        self.assertTrue(err.kind)
        if kind is not None:
            self.assertEqual(err.kind, kind)
        return err

    def test_rust_rejections_carry_kind_name_and_reason(self) -> None:
        self.fails(lambda: api.log_grid(-1.0, 0.5, 4), "center")
        self.fails(lambda: api.log_grid(1.0, 0.0, 4), "dln")
        self.fails(lambda: api.ln_gamma(0j), "z")
        self.fails(lambda: api.fht([], 0.0, 0.1, 0.0, 0.0), "a")

    def test_argument_errors(self) -> None:
        self.fails(lambda: api.log_grid(1.0, 0.5, -1), "n", "invalid-input")
        self.fails(lambda: api.fht_scratch_len(1.5), "n", "invalid-input")  # type: ignore[arg-type]
        self.fails(lambda: api.fht(["x"], 0.0, 0.1, 0.0, 0.0), "a", "invalid-input")  # type: ignore[list-item]
        self.fails(lambda: api.reciprocal_center("1", 0.0), "center", "invalid-input")  # type: ignore[arg-type]

    def test_overflow_is_also_overflow_error(self) -> None:
        with self.assertRaises(OverflowError) as ctx:
            api.log_grid(1.0, 0.5, 2**70)
        err = ctx.exception
        self.assertIsInstance(err, api.FftlogError)
        self.assertEqual(getattr(err, "kind", ""), "overflow")
        self.assertEqual(getattr(err, "name", ""), "n")


class Threads(unittest.TestCase):
    def test_four_threads_give_the_same_results(self) -> None:
        data = [float(i % 7) for i in range(256)]
        want = api.fht(data, 0.0, 0.1, 0.0, 0.0)
        results: list[list[float]] = []
        failures: list[Exception] = []

        def work() -> None:
            try:
                for _ in range(20):
                    results.append(api.fht(data, 0.0, 0.1, 0.0, 0.0))
            except api.FftlogError as exc:
                failures.append(exc)

        threads = [threading.Thread(target=work) for _ in range(4)]
        for t in threads:
            t.start()
        for t in threads:
            t.join()
        self.assertEqual(failures, [])
        self.assertEqual(len(results), 80)
        self.assertTrue(all(r == want for r in results))


if __name__ == "__main__":
    unittest.main()
