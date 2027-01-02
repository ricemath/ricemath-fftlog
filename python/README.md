# pyrmathfftlog

**Languages:** [Rust](https://github.com/ricemath/ricemath-fftlog/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fftlog/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fftlog/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fftlog/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fftlog/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fftlog/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fftlog/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fftlog/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fftlog/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fftlog/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fftlog/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fftlog/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fftlog/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-fftlog/blob/main/blood/README.md)

Fast Hankel transform on a logarithmic grid (FFTLog) for Python.
It also gives the low-ringing offset and the complex log-gamma function.
It calls the C library of `ricemath-fftlog` through `ctypes`.
It has no dependency. It needs Python 3.10 or later. Results are the same on every platform.

## Install

Install the release from PyPI:

```
pip install pyrmathfftlog
```

The release on PyPI can have fewer functions than this page.

## Build from the source

Use these steps in a clone of the repository. Run them in this order, from the root of the clone.
First build the C library, then copy it into the package, then install the package.
The wheel holds the library in `pyrmathfftlog/_lib/`.

```
cargo build --release --manifest-path capi/Cargo.toml
mkdir -p python/pyrmathfftlog/_lib
# On Linux. Use the .dylib file on macOS or the .dll file on Windows.
cp target/release/libricemath_fftlog_capi.so python/pyrmathfftlog/_lib/
pip install ./python
```

The loader first uses `_lib/` beside the module. If no bundled library is present,
it uses `RICEMATH_FFTLOG_LIB`, then looks for `target/release` in parent folders.
From a source tree, the package finds `target/release`. Set `RICEMATH_FFTLOG_LIB` to use another library file.

## Example

```python
import pyrmathfftlog as fl

print(fl.ln_gamma(5 + 0j))
print(fl.log_grid(1.0, 0.5, 3))
try:
    fl.log_grid(-1.0, 0.5, 4)
except fl.FftlogError as err:
    print(err.kind, err.name, err.reason)
```

Output:

```
(3.178053830347947+0j)
[0.6065306597126334, 1.0, 1.6487212707001282]
invalid-input center must be finite and positive
```

## Number types

The same function name selects the number form from its real arguments.
Python `float` uses f64. This path keeps the same result bits.
Integers and `fractions.Fraction` use the ratio form where the registry lists it.
A float beside an integer or Fraction uses f64. Each integer must be exact in f64.
An integer such as `2**53 + 1` raises `FftlogError`. Ratio fields must fit signed
64-bit integers. A zero denominator is an error. `Fraction(1, 0)` raises
`ZeroDivisionError` before the function is called. Bool is refused.

If all real arguments are `numpy.float32`, the function uses native f32 arithmetic.
The package does not import NumPy. Scalar and grid results use `numpy.float32`.
Coefficient results use Python complex values with f32 components.
Mixed f32 and other real types have no f32 form. Finite values outside the f32
range are refused at conversion. An infinity produced by NumPy conversion is
subject to the function's usual finite-input check.

```python
from fractions import Fraction
import pyrmathfftlog as fl

print(fl.reciprocal_center(2.0, 0.0))  # float: 0.5
print(fl.reciprocal_center(2, 0))  # integer: 0.5
print(fl.reciprocal_center(Fraction(2), Fraction(0)))  # ratio: 0.5

# Optional; NumPy must already be imported.
import numpy as np
print(float(fl.reciprocal_center(np.float32(2), np.float32(0))))  # f32: 0.5
```

The ratio results in this registry are rounded, so they return floats.
There is no exact-result formula in the current registry. An exact result uses
`fractions.Fraction` when such a formula is added.

The registry does not list ratio or integer forms for array and complex functions.
Their existing float bindings stay in use. Functions absent from the registry,
including the float helpers and Ogata, keep their current number types.
The following f32 forms are omitted because of the present input binding:

- `ln_gamma`: the present binding carries f64 arrays or complex values. It has no f32 input buffer or complex scalar type.
- `mellin`: the present binding carries f64 arrays or complex values. It has no f32 input buffer or complex scalar type.
- `inverse_mellin`: the present binding carries f64 arrays or complex values. It has no f32 input buffer or complex scalar type.
- `spherical_bessel`: the present binding carries f64 arrays or complex values. It has no f32 input buffer or complex scalar type.
- `ispherical_bessel`: the present binding carries f64 arrays or complex values. It has no f32 input buffer or complex scalar type.
- `fht`: the present binding carries f64 arrays or complex values. It has no f32 input buffer or complex scalar type.
- `ifht`: the present binding carries f64 arrays or complex values. It has no f32 input buffer or complex scalar type.
- `hankel_ogata`: its Python callback path uses f64 samples. The C ABI has no f32 or ratio callback form.

These calls would need a new buffer or scalar binding. The library does not
allocate a conversion buffer. Scratch-size and batch functions have no new
number form in the registry.

## How to read an error

An error is `FftlogError`. It is also a `ValueError`.
An error of kind `overflow` is `FftlogOverflowError`. It is also an `OverflowError`.
Each error has three fields:

- `kind`: `invalid-input`, `length`, `overflow`, `null` or `internal`.
- `name`: the name of the argument that failed.
- `reason`: the rule that the argument broke.

## Functions

Each function has the Rust name and the Rust argument names. Use keyword arguments if you like.
Each function has type hints and a docstring with units and an example.
A function returns Python values and lists. With uncertainty it returns a tuple
of values and uncertainties. Buffers are not visible.
The Rust crate has no `next_...` function, so the package has no iterator function.

- `new(re, im)`: a complex number.
- `ln_gamma(z)`: log of the complex gamma function.
- `coefficients(mu, bias, n, dln, offset)`: list of `n // 2 + 1` complex coefficients.
- `low_ringing_offset(mu, bias, dln, initial)`: the offset in ln units.
- `fht_scratch_len(n)`: the scratch size in complex items.
- `fht(a, mu, dln, offset, bias)`: the forward transform, a list of floats.
- `ifht(a, mu, dln, offset, bias)`: the inverse transform.
- `log_grid(center, dln, n)`: the grid points.
- `reciprocal_center(center, offset)`: the center of the partner grid.
- `from_f64(v)`, `to_f64(v)`, `is_finite(v)`, `ln(v)`, `atan2(v, x)`, `hypot(v, y)`: float helpers.

The plain form uses `float` (f64). It is thread-safe: you can call it from many threads.

## Spectral transforms and uncertainty

| Function | Inputs | Result |
|---|---|---|
| `spherical_bessel(a, l, dln, offset, bias, std_dev=None)` | Real samples and spherical grid parameters | Real values; with `std_dev`, `(values, standard_uncertainties)`. |
| `ispherical_bessel(a, l, dln, offset, bias, std_dev=None)` | Same parameters | Inverse spherical values, with the same optional result tuple. |
| `fht(a, mu, dln, offset, bias, std_dev=None)` | Real samples and Hankel grid parameters | Real values; with `std_dev`, `(values, standard_uncertainties)`. |
| `ifht(a, mu, dln, offset, bias, std_dev=None)` | Same parameters | Inverse Hankel values, with the same optional result tuple. |
| `mellin(a, dln, c, std_dev=None)` | Real samples | Complex values; with `std_dev`, `(values, variance_triples)`. |
| `inverse_mellin(a, dln, c)` | Complex samples | Real inverse samples. |
| `mellin_scratch_len(n)` | Positive sample count | Complex scratch item count. The package manages storage. |
| `fht_u_scratch_len(n)` | Positive sample count | Complex scratch item count for real uncertainty transforms. |
| `amplitude_phase_std(re, im, var_re, var_im, cov)` | Complex value and covariance triple | `(amplitude_std, phase_std)`. |
| `hankel_ogata(f, nu, k, n, h)` | Callable `f(x)` and quadrature parameters | `(integral, truncation_error_estimate)`. |

The errors of different samples are independent. A standard uncertainty has
sample units. Supply one finite, nonnegative value for all samples, or one per
sample. An input error names `std_dev`. These transforms are linear. Their
variances are exact sums of squared kernel weights, not derivative estimates.
The value has the same bits with and without uncertainty. Zero input uncertainty
gives zero output uncertainty. Real outputs give a standard uncertainty in output
units. Complex outputs give triples `(var_re, var_im, cov_re_im)` in squared output
units. The amplitude and phase helper uses the first derivative. It gives an error
if the value is zero within its uncertainty. Phase uncertainty is in radians.

The spherical grid is `r_j = exp((j - (n - 1)/2) dln)` and
`k_j = exp((j - (n - 1)/2) dln + offset)`. Coordinates are normalized;
physical input and output grid units must be reciprocal. The spherical output
has sample units. `l`, `bias`, `dln` and `offset` are dimensionless.
For Mellin, `u_j = (j - (n - 1)/2) dln` and
`t_m = 2 pi m / (n dln)`, with signed frequency indices after `n/2`.
The sum is `dln sum_j a_j exp((c + i t_m) u_j)`.
`c` and `dln` are dimensionless. Mellin output has sample units.
The inverse returns real samples in the original sample units.

Ogata computes `integral_0^inf f(x) J_nu(k x) x dx`.
`nu` is a nonnegative integer. `k` is positive in inverse `x` units.
`n` is a positive term count. `h` is positive and dimensionless.
The result has units of `f` times squared `x` units. The second result is a
truncation error estimate in those units. It is not a standard uncertainty or a
bound. All samples must be finite. An input error names the invalid argument.
Ogata runs in f64.

This example uses a scalar standard uncertainty for all samples.

```python
import pyrmathfftlog as fl

values, std = fl.spherical_bessel([1., 2., 3., 4.], 0., .25, 0., 0., std_dev=.1)
print(values[0], "+/-", std[0])
values, cov = fl.mellin([1., 2., 3., 4.], .25, .3, std_dev=[.1]*4)
amplitude_std, phase_std = fl.amplitude_phase_std(values[0].real, values[0].imag, *cov[0])
print(abs(values[0]), "+/-", amplitude_std)
```

`python/tests/test_uncertainty.py` checks the direct variance sums, value bits,
input errors, analytic Ogata pairs and a fixed-seed Monte Carlo check of the helper.

## Release notes

Version 0.1.0: first version. See the [changelog](https://github.com/ricemath/ricemath-fftlog/blob/main/CHANGELOG.md).

## Technical notes

### Tests

`python3 python/tests/run.py` runs the tests. They replay the fixtures and call from 4 threads.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fftlog/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fftlog/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Batch calls

`ln_gamma_batch(re, im, out_re, out_im)`,
`reciprocal_center_batch(center, offset, out)` and
`low_ringing_offset_batch(mu, bias, dln, initial, out)` accept one-dimensional
native double buffers. This includes `array.array('d')`, double memoryviews,
and strided views. Inputs may be read-only. Outputs must be writable.

The functions write every row and return `None` on success. A failed row gets
NaN. The return value is `(first_failed_index, FftlogError)` on a scalar error.
Length and buffer errors raise before writing any output.

```python
from array import array
from pyrmathfftlog import reciprocal_center_batch

out = array('d', [0.0, 0.0])
fault = reciprocal_center_batch(array('d', [2.0, 4.0]), array('d', [0.0, 0.0]), out)
assert fault is None
assert out == array('d', [0.5, 0.25])
```
