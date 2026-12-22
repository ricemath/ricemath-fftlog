"""Write tests/fixtures/values.tsv and its MANIFEST: python3 -I tools/oracle/gen_fixtures.py.

The generator uses mpmath at 50 digits for the gamma function and the coefficients, and
scipy.fft.fht for the transforms.
Columns: function, args, error, value, scale. Arguments are separated by a semicolon and list
items by a comma. No route calls the crate.
"""

import hashlib
import math
import platform
from pathlib import Path

import mpmath as mp
import scipy
from scipy import fft

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "tests" / "fixtures" / "values.tsv"
ROWS: list[str] = []


def text(value: object) -> str:
    """Give the text of an argument: a list becomes items with commas."""
    if isinstance(value, (list, tuple)):
        return ",".join(text(v) for v in value)
    if isinstance(value, float):
        return repr(value)
    return str(value)


def row(name: str, args: list[object], value: object, *, error: str = "", scale: str = "") -> None:
    """Add one fixture row."""
    joined = ";".join(text(a) for a in args)
    ROWS.append("\t".join([name, joined, error, text(value), scale]))


mp.mp.dps = 50


def gammas() -> None:
    """Call loggamma of mpmath, the continuous branch, on a grid of dyadic points."""
    for re in (0.25, 0.5, 1.0, 1.5, 2.75, 6.0, 9.5, 40.0, 1024.0):
        for im in (0.0, 0.125, -0.5, 1.0, 3.5, -12.0, 50.0, 700.0):
            y = mp.loggamma(mp.mpc(re, im))
            size = repr(max(1.0, float(abs(y))))
            row("ln_gamma", [re, im], [float(y.real), float(y.imag)], scale=size)


def coefficient(mu: float, bias: float, y: mp.mpf) -> mp.mpc:
    """Give U(x) = 2^x gamma((mu + 1 + x)/2) / gamma((mu + 1 - x)/2) for x = bias + i y."""
    x = mp.mpc(bias, y)
    up, down = (mu + 1 + x) / 2, (mu + 1 - x) / 2
    return mp.exp(x * mp.log(2) + mp.loggamma(up) - mp.loggamma(down))


def coefficients() -> None:
    """Give the coefficients c_m of the transform and the low-ringing offset."""
    for mu in (0.0, 0.5, 2.0):
        for bias in (0.0, 0.25, -0.25):
            for n, dln in ((8, 0.25), (9, 0.125)):
                for offset in (0.0, 0.5):
                    values = []
                    for m in range(n // 2 + 1):
                        y = 2 * mp.pi * m / (n * mp.mpf(dln))
                        c = coefficient(mu, bias, y) * mp.expj(-y * offset)
                        values += [float(c.real), float(c.imag)]
                    big = repr(max(1.0, *(abs(v) for v in values)))
                    row("coefficients", [mu, bias, n, dln, offset], values, scale=big)
                found = float(fft.fhtoffset(dln, mu, initial=0.0, bias=bias))
                row("low_ringing_offset", [mu, bias, dln, 0.0], found, scale="1.0")


def transforms() -> None:
    """Compare with scipy.fft.fht (BSD) on r^(mu+1) e^(-r^2/2), whose transform is itself."""
    for mu in (0.0, 0.5, 1.0):
        for n, dln in ((64, 0.125), (65, 0.125), (128, 0.0625)):
            r = [math.exp((j - (n - 1) / 2) * dln) for j in range(n)]
            a = [x ** (mu + 1) * math.exp(-x * x / 2) for x in r]
            for bias in (0.0, 0.25):
                offset = float(fft.fhtoffset(dln, mu, initial=0.0, bias=bias))
                out = [float(v) for v in fft.fht(a, dln, mu, offset=offset, bias=bias)]
                row("fht", [mu, bias, dln, offset, a], out, scale=repr(max(abs(v) for v in out)))
    for mu in (0.0, 1.0):
        r = [math.exp((j - 127.5) * 0.0625) for j in range(256)]
        k = [x for x in r if 0.1 < x < 5]
        a = [x ** (mu + 1) * math.exp(-x * x / 2) for x in r]
        exact = [x ** (mu + 1) * math.exp(-x * x / 2) for x in k]
        row("gaussian_pair", [mu, 0.0625, a], exact, scale="1.0")


GROUPS = (gammas, coefficients, transforms)


def main() -> None:
    """Make every group of rows and write the two files."""
    for group in GROUPS:
        group()
    made_with = (
        f"Python {platform.python_version()}, mpmath {mp.__version__}, scipy {scipy.__version__}"
    )
    head = [
        f"# generator: tools/oracle/gen_fixtures.py ({made_with})",
        "function\targs\terror\tvalue\tscale",
    ]
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("\n".join(head + ROWS) + "\n", encoding="utf-8")
    lines = ["# sha256, data rows, file"]
    for path, count in ((OUT, len(ROWS)), (Path(__file__).resolve(), 0)):
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        lines.append(f"{digest} {count} {path.relative_to(ROOT)}")
    (OUT.parent / "MANIFEST").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
