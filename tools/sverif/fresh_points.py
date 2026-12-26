"""Write tests/sverif/generated/fresh_points.tsv: fresh oracle points for tests/sverif.rs.

Run: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH]

The script reads the oracle module tools/oracle/gen_fixtures.py (it does not change it) and uses
mpmath at 50 digits (route O) and scipy.fft (route X, the upstream code). With --upstream-src the
folder PATH goes first on the module path, so a source copy of the upstream code is used.
It never calls the crate. Every input is exactly representable in f32, so f32 and f64 tests read
the same exact input. Columns: function, in1..in5, oracle, upstream, scale.
For `fht` the oracle value is the upstream value (route X): mpmath has no Hankel transform.
"""

import argparse
import datetime as dt
import hashlib
import importlib
import importlib.util
import math
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
FIXTURES = ROOT / "tests" / "fixtures" / "values.tsv"
COLUMNS = "function\tin1\tin2\tin3\tin4\tin5\toracle\tupstream\tscale"


def f32(x: float) -> float:
    """Round to the nearest f32 and give it back as a float."""
    return struct.unpack("f", struct.pack("f", x))[0]


def num(x: float) -> str:
    """Write a number with 17 significant digits."""
    return f"{float(x):.16e}"


def listing(values: list[float]) -> str:
    """Write numbers as a list with commas."""
    return ",".join(num(v) for v in values)


def fixture_keys() -> set[tuple[str, tuple[float, ...]]]:
    """Give the input rows of tests/fixtures/values.tsv, as written and rounded to f32."""
    keys = set()
    for line in FIXTURES.read_text(encoding="utf-8").splitlines()[2:]:
        cols = line.split("\t")
        flat = [float(item) for item in cols[1].replace(";", ",").split(",") if item]
        keys.add((cols[0], tuple(flat)))
        keys.add((cols[0], tuple(f32(v) for v in flat)))
    return keys


class Maker:
    """Hold the modules, the random source and the rows."""

    def __init__(self, upstream_src: str | None) -> None:
        """Import the modules; the upstream folder goes first when it is given."""
        if upstream_src:
            sys.path.insert(0, upstream_src)
        self.mp = importlib.import_module("mpmath")
        self.scipy = importlib.import_module("scipy")
        self.fft = importlib.import_module("scipy.fft")
        path = ROOT / "tools/oracle/gen_fixtures.py"
        spec = importlib.util.spec_from_file_location("gen_fixtures", path)
        if spec is None or spec.loader is None:
            message = "cannot load tools/oracle/gen_fixtures.py"
            raise SystemExit(message)
        self.oracle = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(self.oracle)
        self.mp.mp.dps = 50
        self.counter = 0
        self.seen = fixture_keys()
        self.rows: list[str] = []

    def unit(self) -> float:
        """Draw a number in [0, 1) from a hash counter, the same on every run."""
        self.counter += 1
        digest = hashlib.sha256(f"sverif-{self.counter}".encode()).digest()
        return int.from_bytes(digest[:6], "big") / 2**48

    def pick(self, low: float, high: float) -> float:
        """Draw an f32-exact number."""
        return f32(low + (high - low) * self.unit())

    def add(
        self, name: str, inputs: list[float | list[float]], values: tuple[str, str, str]
    ) -> None:
        """Add a row if its inputs are not in the fixtures (as written or rounded to f32)."""
        flat: list[float] = []
        for v in inputs:
            flat += v if isinstance(v, list) else [v]
        key = (name, tuple(flat))
        if key in self.seen or (name, tuple(f32(v) for v in flat)) in self.seen:
            return
        self.seen.add(key)
        cells = [listing(v) if isinstance(v, list) else num(v) for v in inputs]
        if name in ("coefficients", "log_grid"):
            cells[2] = str(int(float(cells[2])))
        cells += [""] * (5 - len(cells))
        self.rows.append("\t".join([name, *cells, *values]))

    def gamma(self) -> None:
        """Add ln_gamma: main range, both range ends, each side of |z| = 10."""
        mp = self.mp
        zs = [(self.pick(0.3, 5), self.pick(-5, 5)) for _ in range(2)]
        zs += [(f32(1e-3), self.pick(0.1, 2)), (f32(1e6), 2.0), (self.pick(1, 3), f32(1e6))]
        zs += [(f32(5e5), f32(-5e5))]
        zs += [(6.0, f32(math.sqrt(r * r - 36))) for r in (9.99, 10.01)]
        zs += [(self.pick(0.01, 50), self.pick(-50, 50)) for _ in range(22)]
        for re, im in zs:
            y = mp.loggamma(mp.mpc(re, im))
            scale = max(1.0, float(abs(y)))
            self.add("ln_gamma", [re, im], (f"{num(y.real)},{num(y.imag)}", "-", num(scale)))

    def coefficients(self) -> None:
        """Add coefficients: both parities of n, a small gamma real part, a large phase."""
        mp = self.mp
        pick = self.pick
        cases = [
            (pick(0, 2), pick(-0.3, 0.3), 16, f32(0.1), pick(-0.5, 0.5)),
            (pick(0, 2), pick(-0.3, 0.3), 17, f32(0.1), pick(-0.5, 0.5)),
            (f32(-0.75), 0.0, 8, f32(0.2), 0.0),
            (f32(-0.5), f32(0.4), 10, f32(0.05), pick(-1, 1)),
            (f32(3.5), f32(-0.25), 33, f32(0.01), pick(-1, 1)),
            (pick(0, 2), pick(-0.3, 0.3), 64, f32(1e-5), pick(-1, 1)),
        ]
        cases += [
            (pick(0, 2), pick(-0.3, 0.3), 4 + int(self.unit() * 60), pick(0.1, 0.3), pick(-1, 1))
            for _ in range(14)
        ]
        for mu, bias, n, dln, offset in cases:
            vals = []
            for m in range(n // 2 + 1):
                y = 2 * mp.pi * m / (n * mp.mpf(dln))
                c = self.oracle.coefficient(mu, bias, y) * mp.expj(-y * offset)
                vals += [float(c.real), float(c.imag)]
            big = max(1.0, *(abs(v) for v in vals))
            self.add("coefficients", [mu, bias, n, dln, offset], (listing(vals), "-", num(big)))

    def route_o_offset(self, mu: float, bias: float, dln: float, initial: float) -> float:
        """Give the offset from the formula of the spec, nearest to initial."""
        mp = self.mp
        x = mp.mpc(bias, mp.pi / mp.mpf(dln))
        up, down = (mu + 1 + x) / 2, (mu + 1 - x) / 2
        phase = mp.im(x * mp.log(2) + mp.loggamma(up) - mp.loggamma(down))
        base = phase * mp.mpf(dln) / mp.pi
        k = mp.nint((base - initial) / mp.mpf(dln))
        return float(base - k * mp.mpf(dln))

    def offsets(self) -> None:
        """Add low_ringing_offset: route O from the formula, route X from scipy.fft.fhtoffset."""
        pick = self.pick
        cases = [(pick(0, 2), pick(-0.3, 0.3), pick(0.02, 0.3), 0.0) for _ in range(3)]
        cases += [(f32(0.5), 0.0, f32(0.1), f32(0.7)), (f32(-0.75), 0.0, f32(0.2), 0.0)]
        cases += [(f32(1.0), f32(0.2), f32(1.6e-6), 0.0)]
        cases += [(pick(0, 2), pick(-0.3, 0.3), pick(0.02, 0.3), pick(-1, 1)) for _ in range(16)]
        for mu, bias, dln, initial in cases:
            up = float(self.fft.fhtoffset(dln, mu, initial=initial, bias=bias))
            mine = self.route_o_offset(mu, bias, dln, initial)
            self.add(
                "low_ringing_offset", [mu, bias, dln, initial], (num(mine), num(up), "1.0e+00")
            )

    def transforms(self) -> None:
        """Add fht: scipy.fft.fht, sizes on each side of the power-of-two branch."""
        sizes = (1, 2, 3, 4, 5, 31, 255, 256, 257, 6, 7, 8, 9)
        sizes += (16, 17, 33, 63, 64, 65, 100, 127, 128)
        for n in sizes:
            mu, dln = self.pick(0, 2), self.pick(0.02, 0.2)
            bias = (0.0, f32(0.25), f32(-0.2))[int(self.unit() * 3)]
            shift = self.pick(-0.5, 0.5)
            xs = [math.exp((j - (n - 1) / 2) * dln + shift) for j in range(n)]
            a = [f32(x ** (mu + 1) * math.exp(-x * x / 2)) for x in xs]
            offset = f32(float(self.fft.fhtoffset(dln, mu, initial=0.0, bias=bias)))
            out = [float(v) for v in self.fft.fht(a, dln, mu, offset=offset, bias=bias)]
            text = listing(out)
            self.add("fht", [mu, bias, dln, offset, a], (text, text, num(max(abs(v) for v in out))))

    def grids(self) -> None:
        """Add log_grid and reciprocal_center: closed forms at 50 digits."""
        mp = self.mp
        pick = self.pick
        grids = [(pick(0.1, 10), pick(0.01, 0.5), n) for n in (9, 8, 1)]
        grids += [(pick(0.1, 10), pick(0.01, 0.5), 3 + int(self.unit() * 40)) for _ in range(16)]
        grids += [(f32(1e-3), f32(0.5), 33), (f32(1e3), f32(0.05), 2), (f32(1e-30), f32(0.2), 5)]
        for center, dln, n in grids:
            vals = [
                mp.mpf(center) * mp.exp((j - mp.mpf(n - 1) / 2) * mp.mpf(dln)) for j in range(n)
            ]
            self.add("log_grid", [center, dln, n], (listing(vals), "-", "1.0e+00"))
        pairs = [(pick(0.1, 10), pick(-3, 3)), (pick(0.1, 10), pick(-3, 3))]
        pairs += [(pick(0.1, 10), pick(-3, 3)) for _ in range(16)]
        pairs += [(f32(1e-30), 10.0), (f32(1e30), -10.0), (2.0, 0.0)]
        for center, offset in pairs:
            partner = mp.exp(offset) / mp.mpf(center)
            self.add("reciprocal_center", [center, offset], (num(partner), "-", "1.0e+00"))

    def head(self) -> str:
        """Give the first line of the file."""
        today = dt.datetime.now(dt.UTC).date().isoformat()
        return (
            f"# generator: tools/sverif/fresh_points.py {today} "
            f"mpmath {self.mp.__version__} upstream scipy-{self.scipy.__version__}"
        )


def main() -> None:
    """Draw the points and write the file."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--upstream-src", default=None)
    maker = Maker(parser.parse_args().upstream_src)
    for group in (maker.gamma, maker.coefficients, maker.offsets, maker.transforms, maker.grids):
        group()
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join([maker.head(), COLUMNS, *maker.rows]) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
