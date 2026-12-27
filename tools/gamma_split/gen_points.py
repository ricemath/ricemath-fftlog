"""Write tests/sverif/generated/gamma_split.tsv: 40 mpmath points (60 digits) for the two-part
imaginary part of ln gamma. Run: python3 -I tools/gamma_split/gen_points.py"""
from pathlib import Path

import mpmath

mpmath.mp.dps = 60
OUT = Path(__file__).resolve().parents[2] / "tests" / "sverif" / "generated" / "gamma_split.tsv"
XS = [0.05, 0.3, 0.5, 1.0, 1.7, 2.125, 3.5, 7.25, 12.5, 40.0]
rows = []
for i in range(40):
    x = XS[i % len(XS)]
    y = 10.0 ** (-1.0 + 7.0 * i / 39.0)  # 0.1 to 1e6
    y = float(f"{y:.15g}")
    value = mpmath.loggamma(mpmath.mpc(x, y)).imag
    hi = float(value)
    lo = float(value - mpmath.mpf(hi))
    rows.append(f"{x!r}\t{y!r}\t{hi!r}\t{lo!r}")
OUT.write_text(
    "# generator: tools/gamma_split/gen_points.py mpmath 60 digits\nx\ty\tim_hi\tim_lo\n"
    + "\n".join(rows)
    + "\n"
)
