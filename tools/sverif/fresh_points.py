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
import datetime
import importlib.util
import math
import random
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
FIXTURES = ROOT / "tests" / "fixtures" / "values.tsv"


def f32(x: float) -> float:
    """Round to the nearest f32 and give it back as a float."""
    return struct.unpack("f", struct.pack("f", x))[0]


def load_oracle():
    """Import tools/oracle/gen_fixtures.py as a module without running its main."""
    spec = importlib.util.spec_from_file_location("gen_fixtures", ROOT / "tools/oracle/gen_fixtures.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def fixture_keys() -> set:
    """The input rows of tests/fixtures/values.tsv, rounded to f32 (and f64)."""
    keys = set()
    for line in FIXTURES.read_text(encoding="utf-8").splitlines()[2:]:
        cols = line.split("\t")
        flat = []
        for item in cols[1].replace(";", ",").split(","):
            if item:
                flat.append(float(item))
        keys.add((cols[0], tuple(flat)))
        keys.add((cols[0], tuple(f32(v) for v in flat)))
    return keys


def flat(values) -> tuple:
    """Flatten the input values of one row to a tuple of floats."""
    out = []
    for v in values:
        out += list(v) if isinstance(v, (list, tuple)) else [v]
    return tuple(float(x) for x in out)


def num(x) -> str:
    """17 significant digits."""
    return f"{float(x):.16e}"


def main() -> None:
    """Draw the points, check them against the fixtures, and write the file."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    args = ap.parse_args()
    if args.upstream_src:
        sys.path.insert(0, args.upstream_src)
    import mpmath as mp
    import scipy
    from scipy import fft

    gf = load_oracle()
    mp.mp.dps = 50
    rng = random.Random(20261226)
    seen = fixture_keys()
    rows: list[str] = []

    def add(name, inputs, oracle, upstream, scale, text_inputs=None):
        key = (name, flat(inputs))
        if key in seen or (name, tuple(f32(v) for v in key[1])) in seen:
            return
        seen.add(key)
        cells = text_inputs or [num(v) if not isinstance(v, (list, tuple)) else ",".join(num(x) for x in v) for v in inputs]
        cells += [""] * (5 - len(cells))
        rows.append("\t".join([name, *cells, oracle, upstream, scale]))

    def pick(lo, hi):
        return f32(rng.uniform(lo, hi))

    # ln_gamma: main range, both range ends, and each side of |z| = 10 (the regime change).
    zs = [(pick(0.3, 5), pick(-5, 5)) for _ in range(2)]
    zs += [(f32(1e-3), pick(0.1, 2)), (f32(1e6), f32(2.0)), (pick(1.0, 3.0), f32(1e6)), (f32(5e5), f32(-5e5))]
    for im in (math.sqrt(9.99**2 - 36), math.sqrt(10.01**2 - 36)):
        zs.append((6.0, f32(im)))
    for re, im in zs:
        y = mp.loggamma(mp.mpc(re, im))
        scale = max(1.0, float(abs(y)))
        add("ln_gamma", [re, im], f"{num(y.real)},{num(y.imag)}", "-", num(scale))

    # coefficients: main range, small gamma real part, both parities of n, large imaginary part.
    cs = [(pick(0, 2), pick(-0.3, 0.3), 16, f32(0.1), pick(-0.5, 0.5)),
          (pick(0, 2), pick(-0.3, 0.3), 17, f32(0.1), pick(-0.5, 0.5)),
          (f32(-0.75), 0.0, 8, f32(0.2), 0.0),
          (f32(-0.5), f32(0.4), 10, f32(0.05), pick(-1, 1)),
          (f32(3.5), f32(-0.25), 33, f32(0.01), pick(-1, 1)),
          (pick(0, 2), pick(-0.3, 0.3), 64, f32(1e-5), pick(-1, 1))]
    for mu, bias, n, dln, offset in cs:
        vals = []
        for m in range(n // 2 + 1):
            y = 2 * mp.pi * m / (n * mp.mpf(dln))
            c = gf.coefficient(mu, bias, y) * mp.expj(-y * offset)
            vals += [float(c.real), float(c.imag)]
        big = max(1.0, *(abs(v) for v in vals))
        add("coefficients", [mu, bias, float(n), dln, offset], ",".join(num(v) for v in vals), "-", num(big),
            [num(mu), num(bias), str(n), num(dln), num(offset)])

    # low_ringing_offset: route O from the formula of the spec, route X from scipy.fft.fhtoffset.
    def lro(mu, bias, dln, initial):
        x = mp.mpc(bias, mp.pi / mp.mpf(dln))
        up, dn = (mu + 1 + x) / 2, (mu + 1 - x) / 2
        phase = mp.im(x * mp.log(2) + mp.loggamma(up) - mp.loggamma(dn))
        base = phase * mp.mpf(dln) / mp.pi
        k = mp.nint((base - initial) / mp.mpf(dln))
        return float(base - k * mp.mpf(dln))

    for mu, bias, dln, initial in [(pick(0, 2), pick(-0.3, 0.3), pick(0.02, 0.3), 0.0) for _ in range(3)] + [
            (f32(0.5), 0.0, f32(0.1), f32(0.7)), (f32(-0.75), 0.0, f32(0.2), 0.0), (f32(1.0), f32(0.2), f32(1.6e-6), 0.0)]:
        up = float(fft.fhtoffset(dln, mu, initial=initial, bias=bias))
        add("low_ringing_offset", [mu, bias, dln, initial], num(lro(mu, bias, dln, initial)), num(up), "1.0e+00")

    # fht: scipy.fft.fht (route X); sizes on each side of the power-of-two branch (255, 256, 257).
    for n in (1, 2, 3, 4, 5, 31, 255, 256, 257):
        mu, bias, dln = pick(0, 2), rng.choice([0.0, f32(0.25), f32(-0.2)]), f32(rng.uniform(0.02, 0.2))
        shift = pick(-0.5, 0.5)
        a = [f32((e := math.exp((j - (n - 1) / 2) * dln + shift)) ** (mu + 1) * math.exp(-e * e / 2)) for j in range(n)]
        offset = f32(float(fft.fhtoffset(dln, mu, initial=0.0, bias=bias)))
        try:
            out = [float(v) for v in fft.fht(a, dln, mu, offset=offset, bias=bias)]
        except Exception:  # upstream refuses this size: no row
            continue
        text = ",".join(num(v) for v in out)
        add("fht", [mu, bias, dln, offset, a], text, text, num(max(abs(v) for v in out)))

    # log_grid and reciprocal_center: closed forms at 50 digits.
    for center, dln, n in [(pick(0.1, 10), pick(0.01, 0.5), 9), (pick(0.1, 10), pick(0.01, 0.5), 8), (f32(1e-3), f32(0.5), 33),
                           (f32(1e3), f32(0.05), 2), (pick(0.1, 10), pick(0.01, 0.5), 1), (f32(1e-30), f32(0.2), 5)]:
        vals = [float(mp.mpf(center) * mp.exp((j - mp.mpf(n - 1) / 2) * mp.mpf(dln))) for j in range(n)]
        add("log_grid", [center, dln, float(n)], ",".join(num(v) for v in vals), "-", "1.0e+00",
            [num(center), num(dln), str(n)])
    for center, offset in [(pick(0.1, 10), pick(-3, 3)), (pick(0.1, 10), pick(-3, 3)), (f32(1e-30), f32(10)),
                           (f32(1e30), f32(-10)), (f32(2.0), 0.0)]:
        add("reciprocal_center", [center, offset], num(mp.exp(offset) / mp.mpf(center)), "-", "1.0e+00")

    today = datetime.date.today().isoformat()
    head = f"# generator: tools/sverif/fresh_points.py {today} mpmath {mp.__version__} upstream scipy-{scipy.__version__}"
    OUT.parent.mkdir(parents=True, exist_ok=True)
    cols = "function\tin1\tin2\tin3\tin4\tin5\toracle\tupstream\tscale"
    OUT.write_text("\n".join([head, cols, *rows]) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
