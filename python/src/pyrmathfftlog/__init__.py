"""pyrmathfftlog: fast Hankel transform on a logarithmic grid (FFTLog).

Each function has the name of the Rust function and the same argument names.
An error is a `FftlogError` (also a `ValueError`) or a `FftlogOverflowError`
(also an `OverflowError`), with the fields `kind`, `name` and `reason`.
"""

from __future__ import annotations

import ctypes
from collections.abc import Iterable, Sequence

from . import _native as _n
from ._native import FftlogError, FftlogOverflowError

__all__ = [
    "FftlogError",
    "FftlogOverflowError",
    "atan2",
    "coefficients",
    "fht",
    "fht_scratch_len",
    "from_f64",
    "hypot",
    "ifht",
    "is_finite",
    "ln",
    "ln_gamma",
    "log_grid",
    "low_ringing_offset",
    "new",
    "reciprocal_center",
    "to_f64",
]


def new(re: float, im: float) -> complex:
    """Build a complex number from its real and imaginary parts.

    Example: `new(1.0, 2.0)` returns `(1+2j)`.
    """
    out = _n.Complex()
    _n.call("new", _n.real("re", re), _n.real("im", im), ctypes.byref(out))
    return complex(out.re, out.im)


def ln_gamma(z: complex) -> complex:
    """Natural log of the complex gamma function (principal branch, imaginary part in radians).

    Raises an error at the poles (0, -1, -2, ...).
    Example: `ln_gamma(1+0j)` returns `0j`.
    """
    out = _n.Complex()
    _n.call("ln_gamma", _n.complex_arg("z", z), ctypes.byref(out))
    return complex(out.re, out.im)


def reciprocal_center(center: float, offset: float) -> float:
    """Center of the reciprocal grid. `center` is positive (grid units), `offset` is in ln units.

    Example: `reciprocal_center(1.0, 0.0)` returns `1.0`.
    """
    out = ctypes.c_double()
    _n.call("reciprocal_center", _n.real("center", center), _n.real("offset", offset), ctypes.byref(out))
    return out.value


def low_ringing_offset(mu: float, bias: float, dln: float, initial: float) -> float:
    """Low-ringing offset (ln units) near `initial` for the order `mu`, the power-law `bias` and the step `dln`.

    Example: `low_ringing_offset(0.0, 0.0, 0.25, 0.0)` returns `0.0320812482162669`.
    """
    out = ctypes.c_double()
    _n.call(
        "low_ringing_offset",
        _n.real("mu", mu),
        _n.real("bias", bias),
        _n.real("dln", dln),
        _n.real("initial", initial),
        ctypes.byref(out),
    )
    return out.value


def fht_scratch_len(n: int) -> int:
    """Number of complex scratch items that `fht` needs for `n` points. The package manages buffers.

    Example: `fht_scratch_len(8)` returns an `int`.
    """
    out = ctypes.c_size_t()
    _n.call("fht_scratch_len", _n.count("n", n), ctypes.byref(out))
    return int(out.value)


def _convert(name: str, v: float) -> float:
    out = ctypes.c_double()
    _n.call(name, _n.real("v", v), ctypes.byref(out))
    return out.value


def from_f64(v: float) -> float:
    """Convert a float to the float type of the library (identity for f64).

    Example: `from_f64(1.5)` returns `1.5`.
    """
    return _convert("from_f64", v)


def to_f64(v: float) -> float:
    """Convert a library float to a Python float (identity for f64).

    Example: `to_f64(1.5)` returns `1.5`.
    """
    return _convert("to_f64", v)


def is_finite(v: float) -> bool:
    """True when `v` is neither infinite nor NaN.

    Example: `is_finite(1.0)` returns `True`.
    """
    out = ctypes.c_int32()
    _n.call("is_finite", _n.real("v", v), ctypes.byref(out))
    return bool(out.value)


def ln(v: float) -> float:
    """Natural logarithm of `v`, computed through libm (same bits on every platform).

    Example: `ln(1.0)` returns `0.0`.
    """
    out = ctypes.c_double()
    _n.call("ln", _n.real("v", v), ctypes.byref(out))
    return out.value


def atan2(v: float, x: float) -> float:
    """Angle in radians of the point (`x`, `v`).

    Example: `atan2(0.0, 1.0)` returns `0.0`.
    """
    out = ctypes.c_double()
    _n.call("atan2", _n.real("v", v), _n.real("x", x), ctypes.byref(out))
    return out.value


def hypot(v: float, y: float) -> float:
    """Length of the vector (`v`, `y`).

    Example: `hypot(3.0, 4.0)` returns `5.0`.
    """
    out = ctypes.c_double()
    _n.call("hypot", _n.real("v", v), _n.real("y", y), ctypes.byref(out))
    return out.value


def log_grid(center: float, dln: float, n: int) -> list[float]:
    """Grid of `n` points around `center`; `center` > 0, `dln` is the step in ln units.

    Example: `log_grid(1.0, 0.5, 3)` returns a list of 3 floats.
    """
    c = _n.real("center", center)
    d = _n.real("dln", dln)
    k = _n.points("n", n)
    out = (ctypes.c_double * k)()
    _n.call("log_grid", c, d, out, k)
    return list(out)


def coefficients(mu: float, bias: float, n: int, dln: float, offset: float) -> list[complex]:
    """The `n // 2 + 1` coefficients u_m of the transform, as complex numbers.

    `dln` and `offset` are in ln units.
    Example: `coefficients(0.0, 0.0, 8, 0.25, 0.0)[0]` returns `(1+0j)`.
    """
    p = (_n.real("mu", mu), _n.real("bias", bias))
    k = _n.points("n", n)
    q = (_n.real("dln", dln), _n.real("offset", offset))
    items = k // 2 + 1
    out = (_n.Complex * items)()
    work = (_n.Complex * items)()
    _n.call("coefficients", p[0], p[1], k, q[0], q[1], out, items, work, items)
    return [complex(c.re, c.im) for c in out]


def _transform(
    name: str, a: Iterable[float], mu: float, dln: float, offset: float, bias: float
) -> list[float]:
    if isinstance(a, (str, bytes)):
        raise FftlogError("invalid-input", "a", "must be a sequence of numbers")
    try:
        values = [_n.real("a", x) for x in a]
    except TypeError:
        raise FftlogError("invalid-input", "a", "must be a sequence of numbers") from None
    p = (_n.real("mu", mu), _n.real("dln", dln), _n.real("offset", offset), _n.real("bias", bias))
    n = len(values)
    if n > _n.MAX_POINTS:
        raise FftlogOverflowError("overflow", "a", "too many points for one call")
    scratch_len = fht_scratch_len(n) if n else 0
    src = (ctypes.c_double * n)(*values)
    out = (ctypes.c_double * n)()
    scratch = (_n.Complex * scratch_len)()
    _n.call(name, src, n, p[0], p[1], p[2], p[3], out, n, scratch, scratch_len)
    return list(out)


def fht(a: Sequence[float], mu: float, dln: float, offset: float, bias: float) -> list[float]:
    """Forward Hankel transform of the samples `a` on a log grid.

    `dln` and `offset` are in ln units; `mu` is the order; `bias` is the power-law bias.
    Example: `fht([1.0, 2.0, 3.0, 4.0], 0.0, 0.25, 0.0, 0.0)` returns 4 floats.
    """
    return _transform("fht", a, mu, dln, offset, bias)


def ifht(a: Sequence[float], mu: float, dln: float, offset: float, bias: float) -> list[float]:
    """Inverse of `fht` with the same parameters.

    Example: `ifht(fht(a, 0.0, 0.25, 0.0, 0.0), 0.0, 0.25, 0.0, 0.0)` returns `a`.
    """
    return _transform("ifht", a, mu, dln, offset, bias)
