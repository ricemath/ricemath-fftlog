"""The example of python/README.md. Run: python3 python/tests/example.py"""

from __future__ import annotations

import importlib
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "src"))

fl = importlib.import_module("pyrmathfftlog")

print(fl.ln_gamma(5 + 0j))
print(fl.log_grid(1.0, 0.5, 3))
try:
    fl.log_grid(-1.0, 0.5, 4)
except fl.FftlogError as err:
    print(err.kind, err.name, err.reason)
