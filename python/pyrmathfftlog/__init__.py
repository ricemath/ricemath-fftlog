"""pyrmathfftlog: fast Hankel transform on a logarithmic grid (FFTLog).

Each function has the name of the Rust function and the same argument names.
An error is a `FftlogError` (also a `ValueError`) or a `FftlogOverflowError`
(also an `OverflowError`), with the fields `kind`, `name` and `reason`.
"""

from __future__ import annotations

import ctypes
import math
import sys
from collections.abc import Callable, Iterable, Sequence
from itertools import starmap
from typing import Any, cast, overload

from . import _native as _n
from ._native import FftlogError, FftlogOverflowError
from ._form_support import Real

__all__ = [
    "FftlogError",
    "FftlogOverflowError",
    "amplitude_phase_std",
    "atan2",
    "coefficients",
    "fht",
    "fht_scratch_len",
    "fht_u_scratch_len",
    "from_f64",
    "hankel_ogata",
    "hypot",
    "ifht",
    "inverse_mellin",
    "is_finite",
    "ispherical_bessel",
    "ln",
    "ln_gamma",
    "ln_gamma_batch",
    "log_grid",
    "low_ringing_offset",
    "low_ringing_offset_batch",
    "mellin",
    "mellin_scratch_len",
    "new",
    "reciprocal_center",
    "reciprocal_center_batch",
    "spherical_bessel",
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


def reciprocal_center(center: Real, offset: fReal -> float:
    """Center of the reciprocal grid. `center` is positive (grid units), `offset` is in ln units.

    Example: `reciprocal_center(1.0, 0.0)` returns `1.0`.
    """
    out = ctypes.c_double()
    _n.call("reciprocal_center", _n.real("center", center), _n.real("offset", offset), ctypes.byref(out))
    return out.value


def low_ringing_offset(mu: Real, bias: fReal dln: flRealinitial: floReal> float:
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


def log_grid(center: Real, dln: fReal n: int) -> list[float]:
    """Grid of `n` points around `center`; `center` > 0, `dln` is the step in ln units.

    Example: `log_grid(1.0, 0.5, 3)` returns a list of 3 floats.
    """
    c = _n.real("center", center)
    d = _n.real("dln", dln)
    k = _n.points("n", n)
    out = (ctypes.c_double * k)()
    _n.call("log_grid", c, d, out, k)
    return list(out)


def coefficients(mu: Real, bias: fReal n: int, dln: flRealoffset: floReal> list[complex]:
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
    name: str, a: Iterable[float], mu: float, dln: float, offset: float, bias: float,
    std_dev: float | Sequence[float] | None = None,
) -> list[float] | tuple[list[float], list[float]]:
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
    scratch_len = (fht_u_scratch_len(n) if std_dev is not None else fht_scratch_len(n)) if n else 0
    src = (ctypes.c_double * n)(*values)
    out = (ctypes.c_double * n)()
    scratch = (_n.Complex * scratch_len)()
    if std_dev is not None:
        sigma = _sigma(std_dev, n)
        deviations = (ctypes.c_double * n)()
        _n.call(name + "_u", src, n, sigma, len(sigma), *p, out, n,
                deviations, n, scratch, scratch_len)
        return list(out), list(deviations)
    _n.call(name, src, n, *p, out, n, scratch, scratch_len)
    return list(out)


@overload
def fht(
    a: Sequence[float], mu: float, dln: float, offset: float, bias: float,
    std_dev: None = None,
) -> list[float]: ...


@overload
def fht(
    a: Sequence[float], mu: float, dln: float, offset: float, bias: float,
    std_dev: float | Sequence[float],
) -> tuple[list[float], list[float]]: ...


def fht(
    a: Sequence[float], mu: float, dln: float, offset: float, bias: float,
    std_dev: float | Sequence[float] | None = None,
) -> list[float] | tuple[list[float], list[float]]:
    """Forward Hankel transform of the samples `a` on a log grid.

    `dln` and `offset` are in ln units; `mu` is the order; `bias` is the power-law bias.
    Example: `fht([1.0, 2.0, 3.0, 4.0], 0.0, 0.25, 0.0, 0.0)` returns 4 floats.
    """
    return _transform("fht", a, mu, dln, offset, bias, std_dev)


@overload
def ifht(
    a: Sequence[float], mu: float, dln: float, offset: float, bias: float,
    std_dev: None = None,
) -> list[float]: ...


@overload
def ifht(
    a: Sequence[float], mu: float, dln: float, offset: float, bias: float,
    std_dev: float | Sequence[float],
) -> tuple[list[float], list[float]]: ...


def ifht(
    a: Sequence[float], mu: float, dln: float, offset: float, bias: float,
    std_dev: float | Sequence[float] | None = None,
) -> list[float] | tuple[list[float], list[float]]:
    """Inverse of `fht` with the same parameters.

    Example: `ifht(fht(a, 0.0, 0.25, 0.0, 0.0), 0.0, 0.25, 0.0, 0.0)` returns `a`.
    """
    return _transform("ifht", a, mu, dln, offset, bias, std_dev)


def _sigma(std_dev: float | Sequence[float], n: int) -> ctypes.Array[ctypes.c_double]:
    if isinstance(std_dev, (int, float)):
        values = [_n.real("std_dev", std_dev)]
    else:
        try:
            values = [_n.real("std_dev", v) for v in std_dev]
        except TypeError:
            raise FftlogError("invalid-input", "std_dev", "must be a number or sequence") from None
    if len(values) not in (1, n):
        raise FftlogError("length", "std_dev", "needs one value or one per sample")
    if any(not math.isfinite(v) or v < 0 for v in values):
        raise FftlogError("invalid-input", "std_dev", "must be finite and not negative")
    return (ctypes.c_double * len(values))(*values)


def _scratch_size(name: str, n: int) -> int:
    out = ctypes.c_size_t()
    _n.call(name, _n.count("n", n), ctypes.byref(out))
    return int(out.value)


def fht_u_scratch_len(n: int) -> int:
    """Complex scratch items for uncertainty transforms. Errors on zero or overflow.

    Example: `fht_u_scratch_len(8)` returns `16`.
    """
    return _scratch_size("fht_u_scratch_len", n)


def mellin_scratch_len(n: int) -> int:
    """Complex scratch items for Mellin transforms. Errors on zero or overflow.

    Example: `mellin_scratch_len(8)` returns `8`.
    """
    return _scratch_size("mellin_scratch_len", n)


@overload
def spherical_bessel(
    a: Sequence[float], l: float, dln: float, offset: float, bias: float,
    std_dev: None = None,
) -> list[float]: ...


@overload
def spherical_bessel(
    a: Sequence[float], l: float, dln: float, offset: float, bias: float,
    std_dev: float | Sequence[float],
) -> tuple[list[float], list[float]]: ...


def spherical_bessel(
    a: Sequence[float], l: float, dln: float, offset: float, bias: float,
    std_dev: float | Sequence[float] | None = None,
) -> list[float] | tuple[list[float], list[float]]:
    """Spherical transform, A(k) = k integral a(r) j_l(kr) dr.

    Grid positions are exp((j-(n-1)/2)*dln); offset is in ln units.
    Optional std_dev gives independent sample uncertainties in sample units.
    Returns values, or (values, standard uncertainties). Input errors name the argument.
    Example: `spherical_bessel([1., 2., 3., 4.], 0., .25, 0., 0., std_dev=.1)`.
    """
    return _transform("spherical_bessel", a, l, dln, offset, bias, std_dev)


@overload
def ispherical_bessel(
    a: Sequence[float], l: float, dln: float, offset: float, bias: float,
    std_dev: None = None,
) -> list[float]: ...


@overload
def ispherical_bessel(
    a: Sequence[float], l: float, dln: float, offset: float, bias: float,
    std_dev: float | Sequence[float],
) -> tuple[list[float], list[float]]: ...


def ispherical_bessel(
    a: Sequence[float], l: float, dln: float, offset: float, bias: float,
    std_dev: float | Sequence[float] | None = None,
) -> list[float] | tuple[list[float], list[float]]:
    """Inverse spherical transform with the same grid, order and bias.

    Returns values, or (values, standard uncertainties) for independent errors.
    Input errors name the argument. Example: `ispherical_bessel([1.]*4, 0., .25, 0., 0.)`.
    """
    return _transform("ispherical_bessel", a, l, dln, offset, bias, std_dev)


@overload
def mellin(
    a: Sequence[float], dln: float, c: float,
    std_dev: None = None,
) -> list[complex]: ...


@overload
def mellin(
    a: Sequence[float], dln: float, c: float,
    std_dev: float | Sequence[float],
) -> tuple[list[complex], list[tuple[float, float, float]]]: ...


def mellin(
    a: Sequence[float], dln: float, c: float, std_dev: float | Sequence[float] | None = None,
) -> list[complex] | tuple[list[complex], list[tuple[float, float, float]]]:
    """Mellin sum dln sum a_j exp((c+i*t)*u_j), u_j=(j-(n-1)/2)*dln.

    Returns complex values; with independent std_dev, also returns triples
    (variance of real part, variance of imaginary part, covariance), in squared output units.
    Input errors name the argument. Example: `mellin([1., 2., 3.], .5, 0., std_dev=.1)`.
    """
    n = _n.points("a", len(a))
    src = (ctypes.c_double * n)(*[_n.real("a", v) for v in a])
    out = (_n.Complex * n)()
    size = mellin_scratch_len(n) if n else 0
    work = (_n.Complex * size)()
    d, center = _n.real("dln", dln), _n.real("c", c)
    if std_dev is None:
        _n.call("mellin", src, n, d, center, out, n, work, size)
        return [complex(v.re, v.im) for v in out]
    sigma = _sigma(std_dev, n)
    var = (ctypes.c_double * (3 * n))()
    _n.call("mellin_u", src, n, sigma, len(sigma), d, center, out, n, var, 3*n, work, size)
    return [complex(v.re, v.im) for v in out], [(var[3*i], var[3*i+1], var[3*i+2]) for i in range(n)]


def inverse_mellin(a: Sequence[complex], dln: float, c: float) -> list[float]:
    """Inverse Mellin sum; returns real samples on the original grid.

    Input errors name the argument. Example: `inverse_mellin([5+0j]*4, .5, 0.)`.
    """
    n = _n.points("a", len(a))
    src = (_n.Complex * n)(*[_n.complex_arg("a", v) for v in a])
    out = (ctypes.c_double * n)()
    size = mellin_scratch_len(n) if n else 0
    work = (_n.Complex * size)()
    _n.call("inverse_mellin", src, n, _n.real("dln", dln), _n.real("c", c), out, n, work, size)
    return list(out)


def amplitude_phase_std(
    re: Real, im: fReal var_re: flRealvar_im: floRealov: floaReal) -> tuple[float, float]:
    """First derivative uncertainty of amplitude (output units) and phase (radians).

    Errors name y when the value is zero within its uncertainty or inputs are invalid.
    Example: `amplitude_phase_std(3., 4., .01, .01, 0.)` returns `(.1, .02)`.
    """
    out = (ctypes.c_double * 2)()
    args = list(starmap(_n.real,
                       zip(("re", "im", "var_re", "var_im", "cov"), (re, im, var_re, var_im, cov), strict=True)))
    _n.call("amplitude_phase_std", *args, out)
    return out[0], out[1]


def hankel_ogata(f: Callable[[float], float], nu: int, k: float, n: int, h: float) -> tuple[float, float]:
    """Integral f(x) J_nu(k*x) x dx; returns (value, truncation error estimate).

    nu is a nonnegative integer, k is positive in inverse x units, h is positive
    and dimensionless, n is the positive term count. f must return finite samples.
    Errors name the invalid argument. The estimate is not a standard uncertainty.
    Example: `hankel_ogata(lambda x: math.exp(-x*x/2), 0, 1., 2000, .005)`.
    """
    if isinstance(nu, bool) or not isinstance(nu, int) or not -(2**31) <= nu < 2**31:
        raise FftlogError("invalid-input", "nu", "must fit in a signed 32-bit integer")
    size = _n.points("n", n)
    nodes = (ctypes.c_double * size)()
    wave, step = _n.real("k", k), _n.real("h", h)
    _n.call("hankel_ogata_nodes", nu, wave, size, step, nodes, size)
    samples = (ctypes.c_double * size)(*[_n.real("f", f(x)) for x in nodes])
    out = (ctypes.c_double * 2)()
    _n.call("hankel_ogata", samples, size, nu, wave, size, step, out, 2)
    return out[0], out[1]


def _batch_view(value: object) -> memoryview[Any]:
    """Validate a native double buffer and flatten contiguous dimensions."""
    view = memoryview(cast(Any, value))
    native = "<d" if sys.byteorder == "little" else ">d"
    if view.format not in ("d", "@d", "=d", native) or view.itemsize != 8:
        raise TypeError("batch arguments must be native double buffers")
    if view.c_contiguous:
        return view.cast("B").cast("d")
    if view.ndim != 1 or view.format != "d":
        raise TypeError("strided batch arguments must be one-dimensional double buffers")
    return view


def _batch(name: str, inputs: tuple[object, ...], outputs: tuple[object, ...]
           ) -> tuple[int, FftlogError] | None:
    views = [_batch_view(value) for value in (*inputs, *outputs)]
    n = len(views[0])
    if any(len(view) != n for view in views):
        raise FftlogError("length", "buffers", "batch lengths must match")
    targets = views[len(inputs):]
    if any(view.readonly for view in targets):
        raise TypeError("batch outputs must be writable")
    buffers = [(ctypes.c_double * n).from_buffer_copy(view.tobytes()) for view in views]
    first = ctypes.c_size_t(n)
    fault = None
    try:
        _n.call(name, *buffers[:len(inputs)], n, *buffers[len(inputs):], ctypes.byref(first))
    except FftlogError as error:
        if first.value == n:
            raise
        fault = (first.value, error)
    for view, result in zip(targets, buffers[len(inputs):]):
        if view.c_contiguous:
            view.cast("B")[:] = memoryview(result).cast("B")
        else:
            for i, value in enumerate(result):
                view[i] = value
    return fault


def ln_gamma_batch(re: object, im: object, out_re: object, out_im: object
                   ) -> tuple[int, FftlogError] | None:
    """Write complex log-gamma rows into double buffers, including strided buffers.

    Return None or (first failed index, scalar error). Failed rows get NaN.
    Length or buffer errors preserve outputs. Inputs may be read-only.
    Example: ln_gamma_batch(array('d', [1]), array('d', [0]), re_out, im_out).
    """
    return _batch("ln_gamma_batch", (re, im), (out_re, out_im))


def reciprocal_center_batch(center: object, offset: object, out: object
                            ) -> tuple[int, FftlogError] | None:
    """Write reciprocal centers into a writable double buffer.

    Return None or (first failed index, scalar error). Failed rows get NaN.
    Length or buffer errors preserve outputs. Inputs may be read-only or strided.
    Example: reciprocal_center_batch(array('d', [2]), array('d', [0]), out).
    """
    return _batch("reciprocal_center_batch", (center, offset), (out,))


def low_ringing_offset_batch(mu: object, bias: object, dln: object, initial: object,
                             out: object) -> tuple[int, FftlogError] | None:
    """Write low-ringing offsets into a writable double buffer.

    Return None or (first failed index, scalar error). Failed rows get NaN.
    Length or buffer errors preserve outputs. Inputs may be read-only or strided.
    Example: low_ringing_offset_batch(mu, bias, dln, initial, out).
    """
    return _batch("low_ringing_offset_batch", (mu, bias, dln, initial), (out,))


from ._number_forms import install as _install_forms

_install_forms(globals())
