# MATLAB and Octave: ricemath.fftlog

**Languages:** [Rust](https://github.com/ricemath/ricemath-fftlog/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fftlog/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fftlog/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fftlog/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fftlog/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fftlog/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fftlog/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fftlog/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fftlog/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/pages/under-construction.md#vb)

The package `ricemath.fftlog` gives fast Hankel and Mellin transforms on a logarithmic grid (FFTLog).
It also gives small helper functions: logarithm, hypotenuse, arc tangent, and the logarithm of the gamma function.
Each function calls the C library `ricemath-fftlog-capi`. MATLAB code does no math of its own.
The package is not published.

## Install

### Octave

1. Build the C library: `cargo build --release -p ricemath-fftlog-capi`
2. Build the MEX file:
   `mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_fftlog_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_fftlog_mex.mex`
3. Add the folders to the path: `addpath('matlab/src', 'matlab/generated', 'target/matlab')`

To make an Octave package, call `build_pkg` from `matlab/pkg`, then install the file:

```text
addpath('matlab/pkg');
tarball = build_pkg('target/pkg', 'target/matlab/ricemath_fftlog_mex.mex');
pkg install -local target/pkg/ricemath-fftlog-0.0.0.tar.gz
pkg load ricemath-fftlog
```

`build_pkg` writes only in the folder that you give.

### MATLAB

Build the MEX file with the same sources and the C library:
`mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_fftlog_capi.a -output ricemath_fftlog_mex`
You can run `checkcode` by hand.
Then add `matlab/src`, `matlab/generated` and the MEX folder to the path.

## Quick start

```matlab
addpath('matlab/src', 'matlab/generated', 'target/matlab');
disp(ricemath.fftlog.hypot(3, 4))
[value, err] = ricemath.fftlog.reciprocal_center(0, 0);
disp(err.kind_name)
```

The first call prints `5`. The second call does not throw. It gives `value = []` and `err.kind_name` is `invalid`.
See the full script in [Example](#example).

## Functions

Each function is in the package `ricemath.fftlog`. A call has this form: `out = ricemath.fftlog.<name>(args)`.

| Function | C export | Call | Result |
| --- | --- | --- | --- |
| `amplitude_phase_std` | `rm_fftlog_amplitude_phase_std` | `(re, im, var_re, var_im, cov)` | amplitude and phase std (see note) |
| `atan2` | `rm_fftlog_atan2` | `(v, x)` | angle |
| `coefficients` | `rm_fftlog_coefficients` | `(mu, bias, n, dln, offset)` | complex column |
| `fht` | `rm_fftlog_fht` | `(a, mu, dln, offset, bias)` | real column |
| `fht_scratch_len` | `rm_fftlog_fht_scratch_len` | `(n)` | count |
| `fht_u` | `rm_fftlog_fht_u` | `(a, std_dev, mu, dln, offset, bias)` | `[out, out_std]` |
| `fht_u_scratch_len` | `rm_fftlog_fht_u_scratch_len` | `(n)` | count |
| `from_f64` | `rm_fftlog_from_f64` | `(v)` | real |
| `hankel_ogata` | `rm_fftlog_hankel_ogata` | `(f, nu, k, n, h)` | real column |
| `hankel_ogata_nodes` | `rm_fftlog_hankel_ogata_nodes` | `(nu, k, n, h)` | real column |
| `hypot` | `rm_fftlog_hypot` | `(v, y)` | real |
| `ifht` | `rm_fftlog_ifht` | `(a, mu, dln, offset, bias)` | real column |
| `ifht_u` | `rm_fftlog_ifht_u` | `(a, std_dev, mu, dln, offset, bias)` | `[out, out_std]` |
| `inverse_mellin` | `rm_fftlog_inverse_mellin` | `(a, dln, c)` | column |
| `is_finite` | `rm_fftlog_is_finite` | `(v)` | integer 0 or 1 |
| `ispherical_bessel` | `rm_fftlog_ispherical_bessel` | `(a, mu, dln, offset, bias)` | real column |
| `ispherical_bessel_u` | `rm_fftlog_ispherical_bessel_u` | `(a, std_dev, mu, dln, offset, bias)` | `[out, out_std]` |
| `ln` | `rm_fftlog_ln` | `(v)` | real |
| `ln_gamma` | `rm_fftlog_ln_gamma` | `(z)` | complex |
| `log_grid` | `rm_fftlog_log_grid` | `(center, dln, n)` | real column |
| `low_ringing_offset` | `rm_fftlog_low_ringing_offset` | `(mu, bias, dln, initial)` | real |
| `mellin` | `rm_fftlog_mellin` | `(a, dln, c)` | complex column |
| `mellin_scratch_len` | `rm_fftlog_mellin_scratch_len` | `(n)` | count |
| `mellin_u` | `rm_fftlog_mellin_u` | `(a, std_dev, dln, c)` | `[out, out_std]` |
| `new` | `rm_fftlog_new` | `(re, im)` | complex |
| `reciprocal_center` | `rm_fftlog_reciprocal_center` | `(center, offset)` | real |
| `spherical_bessel` | `rm_fftlog_spherical_bessel` | `(a, mu, dln, offset, bias)` | real column |
| `spherical_bessel_u` | `rm_fftlog_spherical_bessel_u` | `(a, std_dev, mu, dln, offset, bias)` | `[out, out_std]` |
| `to_f64` | `rm_fftlog_to_f64` | `(v)` | real |

The function `version()` gives the version text of the library. A scalar input is broadcast; array inputs of one shape keep that shape.
Slice functions (`fht`, `mellin`, `log_grid` and others) return column vectors.

Common facts for all functions:

- **Number types:** a `double` input calls the `double` export. A `single` input calls the `_f32` export and gives `single`. `hankel_ogata` and `hankel_ogata_nodes` support `double` only.
- **Errors:** a C status throws the identifier `ricemath:fftlog:<kind>`, with `<kind>` one of `invalid`, `length`, `overflow`, `null`, `internal`. The message holds the argument name and the reason.
- **Two-output form:** ask for one more output than the function has results. A C status then does not throw. The results are `[]` and the last output `err` is a struct with `status`, `kind_name`, `message`, `argument` and `reason`. On success `err` is `[]`.

### `ln`

**In plain words:** the natural logarithm of a number.
**Call:** `out = ricemath.fftlog.ln(v)`
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | real | none | the number | positive |

**Result:** `out`, same shape as `v`.
**Errors:** `ricemath:fftlog:invalid` when `v` is not positive. Fix: give a positive number.
**Example:** `ricemath.fftlog.ln(2)` gives `0.693147180559945`.
**Method:** the C library function `rm_fftlog_ln`.

### `hypot`

**In plain words:** the length of the hypotenuse, `sqrt(v^2 + y^2)`, without overflow.
**Call:** `out = ricemath.fftlog.hypot(v, y)`
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | real | none | first side | finite |
| `y` | real | none | second side | finite |

**Result:** `out`, same shape as the inputs.
**Errors:** `ricemath:fftlog:length` when the inputs have different shapes. Fix: give equal shapes or a scalar.
**Example:** `ricemath.fftlog.hypot(3, 4)` gives `5`.
**Method:** the C library function `rm_fftlog_hypot`.

### `atan2`

**In plain words:** the angle of the point `(x, v)`, in radians.
**Call:** `out = ricemath.fftlog.atan2(v, x)`
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | real | none | the y value | finite |
| `x` | real | none | the x value | finite |

**Result:** `out`, in radians.
**Errors:** `ricemath:fftlog:length` for different shapes. Fix: give equal shapes.
**Example:** `ricemath.fftlog.atan2(1, 1)` gives `0.785398163397448`.
**Method:** the C library function `rm_fftlog_atan2`.

### `is_finite`

**In plain words:** tells if a number is finite.
**Call:** `out = ricemath.fftlog.is_finite(v)`
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | real | none | the number | any |

**Result:** `1` for a finite number, `0` for `Inf` or `NaN`.
**Errors:** none for normal input.
**Example:** `ricemath.fftlog.is_finite(Inf)` gives `0`. `ricemath.fftlog.is_finite(1)` gives `1`.
**Method:** the C library function `rm_fftlog_is_finite`.

### `from_f64`

**In plain words:** converts a `double` to the number type of the library.
**Call:** `out = ricemath.fftlog.from_f64(v)`
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | real | none | the number | finite |

**Result:** `out`, the same value.
**Errors:** `ricemath:fftlog:overflow` when the value is out of range. Fix: scale the value.
**Example:** `ricemath.fftlog.from_f64(1.5)` gives `1.5`.
**Method:** the C library function `rm_fftlog_from_f64`.

### `to_f64`

**In plain words:** converts a library number to `double`.
**Call:** `out = ricemath.fftlog.to_f64(v)`
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `v` | real | none | the number | finite |

**Result:** `out`, a `double`.
**Errors:** same as `from_f64`.
**Example:** `ricemath.fftlog.to_f64(single(1.5))` gives `1.5`.
**Method:** the C library function `rm_fftlog_to_f64`.

### `new`

**In plain words:** makes a complex number from a real and an imaginary part.
**Call:** `out = ricemath.fftlog.new(re, im)`
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re` | real | none | real part | finite |
| `im` | real | none | imaginary part | finite |

**Result:** `out`, complex.
**Errors:** `ricemath:fftlog:length` for different shapes.
**Example:** `ricemath.fftlog.new(1, 2)` gives `1 + 2i`.
**Method:** the C library function `rm_fftlog_new`.

### `ln_gamma`

**In plain words:** the natural logarithm of the gamma function of a complex number.
**Call:** `out = ricemath.fftlog.ln_gamma(z)`
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `z` | complex | none | the argument | not a pole of gamma |

**Result:** `out`, complex.
**Errors:** `ricemath:fftlog:invalid` at a pole. Fix: move the argument.
**Example:** `ricemath.fftlog.ln_gamma(complex(5, 0))` gives `3.17805383035 + 0i` (that is `log(24)`).
**Method:** the C library function `rm_fftlog_ln_gamma`.

### `amplitude_phase_std`

**In plain words:** the standard uncertainty of the amplitude and of the phase of a complex value.
**Call:** `out = ricemath.fftlog.amplitude_phase_std(re, im, var_re, var_im, cov)`
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re`, `im` | real | sample unit | the value | finite |
| `var_re`, `var_im` | real | unit squared | variances | not negative |
| `cov` | real | unit squared | covariance | finite |

**Result:** the C function gives two values: amplitude, then phase.
**Errors:** `ricemath:fftlog:invalid` for a negative variance.
**Example:** none. This function is not safe in this release: the C export writes two values, and the gateway reserves room for one. Do not call it until the gateway is fixed (see Technical notes).
**Method:** the C library function `rm_fftlog_amplitude_phase_std`.

### `reciprocal_center`

**In plain words:** the centre of the reciprocal grid.
**Call:** `out = ricemath.fftlog.reciprocal_center(center, offset)`
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `center` | real | grid unit | grid centre | finite, positive |
| `offset` | real | none | grid offset | finite |

**Result:** `out`, the reciprocal centre.
**Errors:** `ricemath:fftlog:invalid` when `center` is not positive. Fix: give a positive centre.
**Example:** `ricemath.fftlog.reciprocal_center(2, 0)` gives `0.5`.
**Method:** the C library function `rm_fftlog_reciprocal_center`.

### `low_ringing_offset`

**In plain words:** the grid offset that makes the ringing of the transform small.
**Call:** `out = ricemath.fftlog.low_ringing_offset(mu, bias, dln, initial)`
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | real | none | order | finite |
| `bias` | real | none | power-law bias | finite |
| `dln` | real | none | grid step | positive |
| `initial` | real | none | start value | finite |

**Result:** `out`, the offset.
**Errors:** `ricemath:fftlog:invalid` for a bad `dln`.
**Example:** `ricemath.fftlog.low_ringing_offset(0, 0, 0.1, 0)` gives `0.0474838874575`.
**Method:** the C library function `rm_fftlog_low_ringing_offset`.

### `log_grid`

**In plain words:** `n` points on a logarithmic grid around a centre.
**Call:** `out = ricemath.fftlog.log_grid(center, dln, n)`
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `center` | real | grid unit | centre | positive |
| `dln` | real | none | step in `ln` | positive |
| `n` | integer | count | number of points | not negative |

**Result:** a column vector of `n` points.
**Errors:** `ricemath:fftlog:invalid` for a bad `center` or `dln`.
**Example:** `ricemath.fftlog.log_grid(1, 0.5, 3)` gives `0.606530659713 1 1.6487212707`.
**Method:** the C library function `rm_fftlog_log_grid`.

### `fht_scratch_len`

**In plain words:** the work space length for `fht` and `ifht` with `n` points.
**Call:** `out = ricemath.fftlog.fht_scratch_len(n)`
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | integer | count | number of points | not negative |

**Result:** a count.
**Errors:** `ricemath:fftlog:invalid` for a negative `n`.
**Example:** `ricemath.fftlog.fht_scratch_len(8)` gives `13`.
**Method:** the C library function `rm_fftlog_fht_scratch_len`.

### `fht_u_scratch_len`

**In plain words:** the work space length for `fht_u` and the other `_u` Bessel transforms.
**Call:** `out = ricemath.fftlog.fht_u_scratch_len(n)`
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | integer | count | number of points | not negative |

**Result:** a count.
**Errors:** `ricemath:fftlog:invalid` for a negative `n`.
**Example:** `ricemath.fftlog.fht_u_scratch_len(8)` gives `16`.
**Method:** the C library function `rm_fftlog_fht_u_scratch_len`.

### `mellin_scratch_len`

**In plain words:** the work space length for the Mellin transforms.
**Call:** `out = ricemath.fftlog.mellin_scratch_len(n)`
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | integer | count | number of points | not negative |

**Result:** a count.
**Errors:** `ricemath:fftlog:invalid` for a negative `n`.
**Example:** `ricemath.fftlog.mellin_scratch_len(8)` gives `8`.
**Method:** the C library function `rm_fftlog_mellin_scratch_len`.

### `coefficients`

**In plain words:** the complex coefficients of the FFTLog transform.
**Call:** `out = ricemath.fftlog.coefficients(mu, bias, n, dln, offset)`
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | real | none | order | finite |
| `bias` | real | none | power-law bias | finite |
| `n` | integer | count | points | not negative |
| `dln` | real | none | grid step | positive |
| `offset` | real | none | grid offset | finite |

**Result:** a complex column vector (3 values for `n = 4`).
**Errors:** `ricemath:fftlog:invalid` for a bad argument.
**Example:** `size(ricemath.fftlog.coefficients(0, 0, 4, 0.1, 0))` gives `3 1`.
**Method:** the C library function `rm_fftlog_coefficients`.

### `fht`

**In plain words:** the fast Hankel transform of samples on a logarithmic grid.
**Call:** `out = ricemath.fftlog.fht(a, mu, dln, offset, bias)`
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | real vector | sample unit | samples | finite |
| `mu` | real | none | order | finite |
| `dln` | real | none | grid step | positive |
| `offset` | real | none | grid offset | finite |
| `bias` | real | none | power-law bias | finite |

**Result:** a real column vector with the length of `a`.
**Errors:** `ricemath:fftlog:invalid` for a bad argument; `ricemath:fftlog:length` for a bad length.
**Example:** `ricemath.fftlog.fht([1 2 3 4], 0, 0.1, 0, 0)` gives `1.12936003742 2.35301720472 3.94960367828 2.56801907958`.
**Method:** the C library function `rm_fftlog_fht` (FFTLog).

### `ifht`

**In plain words:** the inverse fast Hankel transform.
**Call:** `out = ricemath.fftlog.ifht(a, mu, dln, offset, bias)`
**Inputs:** the same as `fht`.

**Result:** a real column vector with the length of `a`.
**Errors:** the same as `fht`.
**Example:** `ricemath.fftlog.ifht([1 2 3 4], 0, 0.1, 0, 0)` gives `7.42190037006 -3.93952312792 10.2421440109 -3.72452125306`.
**Method:** the C library function `rm_fftlog_ifht`.

### `fht_u`

**In plain words:** `fht` with the propagated standard uncertainty.
**Call:** `[out, out_std] = ricemath.fftlog.fht_u(a, std_dev, mu, dln, offset, bias)`
**Inputs:** the same as `fht`, plus `std_dev` (real vector, sample unit, not negative, same length as `a`).

**Result:** `out` and `out_std`, real column vectors.
**Errors:** `ricemath:fftlog:length` when `std_dev` and `a` differ in length. With three outputs the third is `err`.
**Example:** `[x, y] = ricemath.fftlog.fht_u([1 2 3 4], [0.1 0.1 0.1 0.1], 0, 0.1, 0, 0)` gives `y = 0.0866924920105` four times.
**Method:** the C library function `rm_fftlog_fht_u`.

### `ifht_u`

**In plain words:** `ifht` with the propagated standard uncertainty.
**Call:** `[out, out_std] = ricemath.fftlog.ifht_u(a, std_dev, mu, dln, offset, bias)`
**Inputs:** the same as `fht_u`.

**Result:** `out` and `out_std`, real column vectors.
**Errors:** the same as `fht_u`.
**Example:** the same call with `[1 2 3 4]` gives `out_std = 0.63909705852` four times.
**Method:** the C library function `rm_fftlog_ifht_u`.

### `spherical_bessel`

**In plain words:** the spherical Bessel transform of samples.
**Call:** `out = ricemath.fftlog.spherical_bessel(a, mu, dln, offset, bias)`
**Inputs:** the same as `fht`.

**Result:** a real column vector.
**Errors:** the same as `fht`.
**Example:** `ricemath.fftlog.spherical_bessel([1 2 3 4], 0, 0.1, 0, 0)` gives `1.88063724112 2.24479215096 3.57275195666 4.30642099652`.
**Method:** the C library function `rm_fftlog_spherical_bessel`.

### `ispherical_bessel`

**In plain words:** the inverse spherical Bessel transform.
**Call:** `out = ricemath.fftlog.ispherical_bessel(a, mu, dln, offset, bias)`
**Inputs:** the same as `fht`.

**Result:** a real column vector.
**Errors:** the same as `fht`.
**Example:** `ricemath.fftlog.ispherical_bessel([1 2 3 4], 0, 0.1, 0, 0)` gives `0.435163055025 1.78085946975 2.28825256815 3.94959015077`.
**Method:** the C library function `rm_fftlog_ispherical_bessel`.

### `spherical_bessel_u`

**In plain words:** `spherical_bessel` with the propagated standard uncertainty.
**Call:** `[out, out_std] = ricemath.fftlog.spherical_bessel_u(a, std_dev, mu, dln, offset, bias)`
**Inputs:** the same as `fht_u`.

**Result:** `out` and `out_std`, real column vectors.
**Errors:** the same as `fht_u`.
**Example:** with `a = [1 2 3 4]` and `std_dev = 0.1` four times, `out_std` is `0.125421685719 0.121386022779 0.112038571576 0.106848194379`.
**Method:** the C library function `rm_fftlog_spherical_bessel_u`.

### `ispherical_bessel_u`

**In plain words:** `ispherical_bessel` with the propagated standard uncertainty.
**Call:** `[out, out_std] = ricemath.fftlog.ispherical_bessel_u(a, std_dev, mu, dln, offset, bias)`
**Inputs:** the same as `fht_u`.

**Result:** `out` and `out_std`, real column vectors.
**Errors:** the same as `fht_u`.
**Example:** with the same data, `out_std` is `0.0869731905782 0.0916928974896 0.0935054029344 0.100094378643`.
**Method:** the C library function `rm_fftlog_ispherical_bessel_u`.

### `mellin`

**In plain words:** the Mellin transform of real samples on a logarithmic grid.
**Call:** `out = ricemath.fftlog.mellin(a, dln, c)`
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | real vector | sample unit | samples | finite |
| `dln` | real | none | grid step | positive |
| `c` | real | none | real part of the exponent | finite |

**Result:** a complex column vector with the length of `a`.
**Errors:** `ricemath:fftlog:invalid` for a bad argument.
**Example:** `abs(ricemath.fftlog.mellin([1 2 3 4], 0.1, 0)(1))` gives `1`.
**Method:** the C library function `rm_fftlog_mellin`.

### `mellin_u`

**In plain words:** `mellin` with the propagated standard uncertainty.
**Call:** `[out, out_std] = ricemath.fftlog.mellin_u(a, std_dev, dln, c)`
**Inputs:** the same as `mellin`, plus `std_dev` (real vector, same length as `a`).

**Result:** `out` complex, `out_std` real; column vectors.
**Errors:** the same as `fht_u`.
**Example:** with `a = [1 2 3 4]`, `out_std(1)` is `0.0004` for `std_dev = 0.1` four times.
**Method:** the C library function `rm_fftlog_mellin_u`.

### `inverse_mellin`

**In plain words:** the inverse Mellin transform.
**Call:** `out = ricemath.fftlog.inverse_mellin(a, dln, c)`
**Inputs:** the same as `mellin`, with `a` a complex vector.

**Result:** a column vector with the length of `a`.
**Errors:** the same as `mellin`.
**Example:** `size(ricemath.fftlog.inverse_mellin(complex([1 2 3 4], 0), 0.1, 0))` gives `4 1`.
**Method:** the C library function `rm_fftlog_inverse_mellin`.

### `hankel_ogata`

**In plain words:** the Hankel transform of a function handle, by the method of Ogata.
**Call:** `out = ricemath.fftlog.hankel_ogata(f, nu, k, n, h)`
**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `f` | function handle | none | `f(x)` gives a real scalar | finite on the nodes |
| `nu` | integer | none | order | not negative |
| `k` | real | none | wave number | positive |
| `n` | integer | count | number of nodes | not negative |
| `h` | real | none | step | positive |

**Result:** a real column vector.
**Errors:** `ricemath:fftlog:invalid` for a bad argument. Only `double` is supported.
**Example:** `ricemath.fftlog.hankel_ogata(@(x) exp(-x), 0, 1, 20, 0.05)` gives about `0.353553381451`.
**Method:** the C library function `rm_fftlog_hankel_ogata`.

### `hankel_ogata_nodes`

**In plain words:** the nodes that `hankel_ogata` uses.
**Call:** `out = ricemath.fftlog.hankel_ogata_nodes(nu, k, n, h)`
**Inputs:** the same as `hankel_ogata`, without `f`.

**Result:** a real column vector of `n` nodes.
**Errors:** the same as `hankel_ogata`.
**Example:** `ricemath.fftlog.hankel_ogata_nodes(0, 1, 3, 0.05)` gives `0.144440880937 0.757944072502 1.84915801312`.
**Method:** the C library function `rm_fftlog_hankel_ogata_nodes`.

## Errors

| Identifier | Status | Cause | Fix |
| --- | --- | --- | --- |
| `ricemath:fftlog:invalid` | 1 | an argument has a bad value | read `err.argument` and `err.reason` |
| `ricemath:fftlog:length` | 2 | lengths or shapes do not match | give equal lengths |
| `ricemath:fftlog:overflow` | 3 | a result is out of range | scale the input |
| `ricemath:fftlog:null` | 4 | a null pointer (internal) | report the fault |
| `ricemath:fftlog:internal` | 5 | internal fault | report the fault |

## Number types

A `double` input calls the `double` function and gives `double`. A `single` input calls the `_f32` function and gives `single`.

## Accuracy

Each result is the result of the C library. The Octave tests compare every fixture row bit for bit with the Rust core.

## Release notes

Version 0.0.0. Not published. No File Exchange upload.

## Help

Type `help ricemath.fftlog.<name>` in Octave. See also [the C API](c-api.md).

## Example

The script `matlab/examples/example.m`:

```matlab
% EXAMPLE  Typical calls of the ricemath.fftlog functions and one error.
%
% Usage:
%   addpath('matlab/src', 'matlab/generated', 'target/matlab');
%   source('matlab/examples/example.m')
%
% The printed text is kept equal to docs/matlab.md by matlab/tests/test_docs.m.
%
% Copyright (c) 2026 Kevin J. Rice

fprintf('ln(2) = %.12g\n', ricemath.fftlog.ln(2));
fprintf('hypot(3, 4) = %.12g\n', ricemath.fftlog.hypot(3, 4));
fprintf('atan2(1, 1) = %.12g\n', ricemath.fftlog.atan2(1, 1));
grid_points = ricemath.fftlog.log_grid(1, 0.5, 3);
fprintf('log_grid = %.12g %.12g %.12g\n', grid_points);
fprintf('fht_scratch_len(8) = %.12g\n', ricemath.fftlog.fht_scratch_len(8));
[value, err] = ricemath.fftlog.reciprocal_center(0, 0);
fprintf('empty result: %d\n', isempty(value));
fprintf('status %d, kind %s\n', err.status, err.kind_name);
fprintf('message: %s\n', err.message);
```

<!-- expected output of matlab/examples/example.m -->

```text
ln(2) = 0.69314718056
hypot(3, 4) = 5
atan2(1, 1) = 0.785398163397
log_grid = 0.606530659713 1 1.6487212707
fht_scratch_len(8) = 13
empty result: 1
status 1, kind invalid
message: ricemath_fftlog_mex: center: must be finite and positive
```

<https://justanyone.com>

## Technical notes

The tool `tools/gate.sh` builds the package in a temporary folder and installs it there. The gate does not run the MATLAB build step: it has no MATLAB licence.

- **Bits:** the MEX gateway reads and writes `double` and `single` values. It converts nothing else.
- **Lint and tests:** `tools/gate.sh` runs `mh_style`, `mh_lint` and `mh_metric --ci` on `matlab/`, the C lint of the gateway, `gen_mex.py --check` (generated files equal the C header), and every `matlab/tests/test_*.m` file. The fixture replay compares each result row with the Rust core. A lint exception is written as `mh:ignore_style -- <reason>` or `pragma Justify(mh_metric, "<metric>", "<reason>")`.
- **Known fault:** `amplitude_phase_std` returns two values, and the gateway reserves room for one. Do not call it.
- **Tests of this page:** `matlab/tests/test_docs.m` runs the example and compares its output with the text below. `matlab/tests/test_pkg.m` builds the package and installs it in a temporary folder.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fftlog/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fftlog/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
