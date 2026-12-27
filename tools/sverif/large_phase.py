"""Generate the original F2 case and its decimal grid-spacing variant with mpmath."""

from pathlib import Path

import mpmath as mp

OUT = Path(__file__).resolve().parents[2] / "tests/sverif/generated/large_phase.tsv"
rows = []
with mp.workdps(60):
    mu, bias, offset = (mp.mpf(x) for x in (3.5, -0.25, 0.9225136637687683))
    for dln in (0.009999999776482582, 0.01):
        y = 2 * mp.pi * 8 / (33 * mp.mpf(dln))
        z = mp.mpc(bias, y)
        value = (
            mp.power(2, z)
            * mp.gamma((mu + 1 + z) / 2)
            / mp.gamma((mu + 1 - z) / 2)
            * mp.exp(-mp.j * y * offset)
        )
        rows.append(f"{dln!r}\t{float(value.real)!r}\t{float(value.imag)!r}")
OUT.write_text(
    "# generator: tools/sverif/large_phase.py mpmath 60 digits\ndln\tre\tim\n"
    + "\n".join(rows)
    + "\n",
    encoding="utf-8",
)
