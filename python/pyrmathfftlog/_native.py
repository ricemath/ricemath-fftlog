"""Load the C library and call it. Buffers stay inside this package."""

from __future__ import annotations

import ctypes
import os
import sys
from pathlib import Path
from typing import Any

_KINDS = {1: "invalid-input", 2: "length", 3: "overflow", 4: "null", 5: "internal"}


class FftlogError(ValueError):
    """An error of a function. Fields: `kind`, `name` (argument) and `reason`."""

    def __init__(self, kind: str, name: str, reason: str) -> None:
        super().__init__(f"{name}: {reason}")
        self.kind = kind
        self.name = name
        self.reason = reason


class FftlogOverflowError(FftlogError, OverflowError):
    """An error of kind `overflow`. It is also an `OverflowError`."""


class Complex(ctypes.Structure):
    """C complex number."""

    _fields_ = [("re", ctypes.c_double), ("im", ctypes.c_double)]


class Complex32(ctypes.Structure):
    """C complex number with f32 fields."""

    _fields_ = [("re", ctypes.c_float), ("im", ctypes.c_float)]


class Ratio(ctypes.Structure):
    """C exact ratio with signed 64-bit fields."""

    _fields_ = [("num", ctypes.c_int64), ("den", ctypes.c_int64)]


class _Detail(ctypes.Structure):
    _fields_ = [
        ("kind", ctypes.c_int32),
        ("argument", ctypes.c_uint8 * 32),
        ("reason", ctypes.c_uint8 * 80),
    ]


def _find() -> Path:
    names = {"win32": "ricemath_fftlog_capi.dll", "darwin": "libricemath_fftlog_capi.dylib"}
    name = names.get(sys.platform, "libricemath_fftlog_capi.so")
    here = Path(__file__).resolve().parent
    bundled = here / "_lib" / name
    if bundled.is_file():
        return bundled
    env = os.environ.get("RICEMATH_FFTLOG_LIB")
    if env:
        return Path(env)
    for path in (p / "target" / "release" / name for p in here.parents):
        if path.is_file():
            return path
    raise ImportError(f"the library {name} was not found; set RICEMATH_FFTLOG_LIB")


_lib: Any = ctypes.CDLL(str(_find()))
_SIZE = ctypes.c_size_t
_D = ctypes.c_double
_I = ctypes.c_int32
_P: Any = ctypes.POINTER
_SIGNATURES: dict[str, list[Any]] = {
    "ln_gamma": [Complex, _P(Complex)],
    "reciprocal_center": [_D, _D, _P(_D)],
    "low_ringing_offset": [_D, _D, _D, _D, _P(_D)],
    "fht_scratch_len": [_SIZE, _P(_SIZE)],
    "new": [_D, _D, _P(Complex)],
    "from_f64": [_D, _P(_D)],
    "to_f64": [_D, _P(_D)],
    "is_finite": [_D, _P(ctypes.c_int32)],
    "ln": [_D, _P(_D)],
    "atan2": [_D, _D, _P(_D)],
    "hypot": [_D, _D, _P(_D)],
    "log_grid": [_D, _D, _P(_D), _SIZE],
    "coefficients": [_D, _D, _SIZE, _D, _D, _P(Complex), _SIZE, _P(Complex), _SIZE],
    "fht": [_P(_D), _SIZE, _D, _D, _D, _D, _P(_D), _SIZE, _P(Complex), _SIZE],
    "ifht": [_P(_D), _SIZE, _D, _D, _D, _D, _P(_D), _SIZE, _P(Complex), _SIZE],
}
for _name in ("mellin_scratch_len", "fht_u_scratch_len"):
    _SIGNATURES[_name] = [_SIZE, _P(_SIZE)]
for _name in ("spherical_bessel", "ispherical_bessel"):
    _SIGNATURES[_name] = _SIGNATURES["fht"]
for _name in ("fht_u", "ifht_u", "spherical_bessel_u", "ispherical_bessel_u"):
    _SIGNATURES[_name] = [_P(_D), _SIZE, _P(_D), _SIZE, _D, _D, _D, _D,
                          _P(_D), _SIZE, _P(_D), _SIZE, _P(Complex), _SIZE]
_SIGNATURES["mellin"] = [_P(_D), _SIZE, _D, _D, _P(Complex), _SIZE, _P(Complex), _SIZE]
_SIGNATURES["mellin_u"] = [_P(_D), _SIZE, _P(_D), _SIZE, _D, _D,
                           _P(Complex), _SIZE, _P(_D), _SIZE, _P(Complex), _SIZE]
_SIGNATURES["inverse_mellin"] = [_P(Complex), _SIZE, _D, _D, _P(_D), _SIZE, _P(Complex), _SIZE]
_SIGNATURES["amplitude_phase_std"] = [_D, _D, _D, _D, _D, _P(_D)]
_SIGNATURES["hankel_ogata_nodes"] = [_I, _D, _SIZE, _D, _P(_D), _SIZE]
_SIGNATURES["hankel_ogata"] = [_P(_D), _SIZE, _I, _D, _SIZE, _D, _P(_D), _SIZE]
for _name, _inputs, _outputs in (
    ("ln_gamma_batch", 2, 2),
    ("reciprocal_center_batch", 2, 1),
    ("low_ringing_offset_batch", 4, 1),
):
    _SIGNATURES[_name] = [_P(_D)] * _inputs + [_SIZE] + [_P(_D)] * _outputs + [_P(_SIZE)]
for _name in ("reciprocal_center", "low_ringing_offset", "amplitude_phase_std"):
    _SIGNATURES[_name + "_ratio"] = [Ratio] * (len(_SIGNATURES[_name]) - 1) + [_P(_D)]
for _name in ("reciprocal_center", "low_ringing_offset", "amplitude_phase_std", "log_grid", "coefficients"):
    _mapping = {_D: ctypes.c_float, _P(_D): _P(ctypes.c_float),
                _P(Complex): _P(Complex32)}
    _SIGNATURES[_name + "_f32"] = [_mapping.get(t, t) for t in _SIGNATURES[_name]]
for _name, _args in _SIGNATURES.items():
    _fn = getattr(_lib, f"rm_fftlog_{_name}")
    _fn.argtypes = [*_args, _P(_Detail)]
    _fn.restype = ctypes.c_int32

MAX_LEN = 2**63 - 1
MAX_POINTS = 1 << 28


def call(name: str, *args: Any) -> None:
    """Call a C function; raise the matching error when the status is not 0."""
    detail = _Detail()
    status = getattr(_lib, f"rm_fftlog_{name}")(*args, ctypes.byref(detail))
    if status == 0:
        return
    kind = _KINDS.get(detail.kind, "internal")
    argument = bytes(detail.argument).split(b"\0", 1)[0].decode("utf-8", "replace")
    reason = bytes(detail.reason).split(b"\0", 1)[0].decode("utf-8", "replace")
    cls = FftlogOverflowError if kind == "overflow" else FftlogError
    raise cls(kind, argument, reason)


def real(name: str, value: object) -> float:
    """Convert a real argument or raise an invalid-input error."""
    if isinstance(value, bool) or not isinstance(value, (int, float)):
        raise FftlogError("invalid-input", name, "must be a real number")
    try:
        return float(value)
    except OverflowError:
        raise FftlogOverflowError("overflow", name, "does not fit in a float") from None


def count(name: str, value: object) -> int:
    """Convert a count argument or raise an error."""
    if isinstance(value, bool) or not isinstance(value, int):
        raise FftlogError("invalid-input", name, "must be an integer")
    if value < 0:
        raise FftlogError("invalid-input", name, "must not be negative")
    if value > MAX_LEN:
        raise FftlogOverflowError("overflow", name, "does not fit in a size")
    return value


def points(name: str, value: object) -> int:
    """Convert a point count that also fits in memory."""
    k = count(name, value)
    if k > MAX_POINTS:
        raise FftlogOverflowError("overflow", name, "too many points for one call")
    return k


def complex_arg(name: str, value: object) -> Complex:
    """Convert a complex argument."""
    if isinstance(value, bool) or not isinstance(value, (int, float, complex)):
        raise FftlogError("invalid-input", name, "must be a complex number")
    z = complex(value)
    return Complex(z.real, z.imag)
