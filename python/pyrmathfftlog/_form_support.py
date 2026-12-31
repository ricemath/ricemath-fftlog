"""Shared checked conversions for generated Python number forms."""

from __future__ import annotations

import ctypes
import math
import sys
from collections.abc import Callable
from fractions import Fraction
from typing import Any, Protocol

from . import _native as _n


class Float32(Protocol):
    """A scalar that can provide a float, including an optional numpy.float32."""

    def __float__(self) -> float:
        """Return the scalar as a Python float."""
        ...


Real = float | int | Fraction | Float32


def real32(name: str, value: Real) -> float:
    """Convert once to f32; refuse a finite input outside its range."""
    value64 = float(value)
    rounded = ctypes.c_float(value64).value
    if math.isfinite(value64) and not math.isfinite(rounded):
        raise _n.FftlogOverflowError('overflow', name, 'does not fit in f32')
    return rounded


def ratio(name: str, value: Any) -> _n.Ratio:
    """Build a C ratio with checked signed 64-bit fields and denominator."""
    if isinstance(value, _n.Ratio):
        numerator, denominator = value.num, value.den
    else:
        exact = Fraction(value)
        numerator, denominator = exact.numerator, exact.denominator
    if denominator == 0:
        raise _n.FftlogError('invalid-input', name, 'denominator must not be zero')
    if not -(2**63) <= numerator < 2**63 or not -(2**63) <= denominator < 2**63:
        raise _n.FftlogOverflowError('overflow', name, 'ratio must fit signed 64-bit fields')
    if denominator == 1 and int(float(numerator)) != numerator:
        raise _n.FftlogError('invalid-input', name, 'integer must be exact in f64')
    return _n.Ratio(numerator, denominator)


def dispatch(name: str, plain: Callable[..., Any], real_names: tuple[str, ...],
             forms: tuple[str, ...], args: tuple[Any, ...]) -> Any:
    """Choose the existing float path, the C ratio path or the native f32 path."""
    import inspect

    parameters = inspect.signature(plain).parameters
    values = dict(zip(parameters, args, strict=True))
    real_values = [values[n] for n in real_names]
    for key, value in zip(real_names, real_values, strict=True):
        if isinstance(value, bool):
            raise _n.FftlogError('invalid-input', key, 'bool is not a real number')
        if isinstance(value, int):
            try:
                valid = int(float(value)) == value
            except OverflowError:
                valid = False
            if not valid:
                raise _n.FftlogError('invalid-input', key, 'integer must be exact in f64')
    numpy = sys.modules.get('numpy')
    single = getattr(numpy, 'float32', None)
    if single is not None and all(isinstance(v, single) for v in real_values):
        if 'f32' not in forms:
            raise _n.FftlogError('invalid-input', name, 'no f32 form')
        return single_call(name, values, real_names, single)
    if 'ratio' in forms and any(isinstance(v, (int, Fraction)) for v in real_values):
        if any(isinstance(v, float) for v in real_values):
            return plain(*(float(values[n]) if n in real_names else values[n] for n in values))
        inputs = [ratio(n, values[n]) for n in real_names]
        size = 2 if name == 'amplitude_phase_std' else 1
        out = (ctypes.c_double * size)()
        _n.call(name + '_ratio', *inputs, out)
        return (out[0], out[1]) if size == 2 else out[0]
    return plain(*args)


def single_call(name: str, values: dict[str, Any], real_names: tuple[str, ...],
                single: Any) -> Any:
    """Call scalar, grid or coefficient C f32 forms with caller-owned buffers."""
    inputs = {n: real32(n, v) if n in real_names else _n.points(n, v)
              for n, v in values.items()}
    if name == 'coefficients':
        size = int(inputs['n']) // 2 + 1
        complex_out = (_n.Complex32 * size)()
        work = (_n.Complex32 * size)()
        _n.call(name + '_f32', *inputs.values(), complex_out, size, work, size)
        return [complex(v.re, v.im) for v in complex_out]
    size = int(inputs['n']) if name == 'log_grid' else 2 if name == 'amplitude_phase_std' else 1
    out = (ctypes.c_float * size)()
    if name == 'log_grid':
        _n.call(name + '_f32', inputs['center'], inputs['dln'], out, size)
    else:
        _n.call(name + '_f32', *inputs.values(), out)
    result = [single(v) for v in out]
    if name == 'log_grid':
        return result
    return tuple(result) if size == 2 else result[0]
