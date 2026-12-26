# ricemath-fftlog for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-fftlog/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fftlog/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fftlog/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fftlog/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fftlog/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fftlog/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fftlog/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fftlog/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fftlog/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/pages/under-construction.md#vb)

This package computes the fast Hankel transform on a logarithmic grid (FFTLog).
It also gives the spherical Bessel transform, the Mellin transform, the low-ringing offset and the complex log-gamma function.
It calls the C library of ricemath-fftlog through `iso_c_binding`. Results are the same on every platform.
Samples are `real(c_double)` arrays. Functions with the suffix `_f32` use `real(c_float)`.

## Install

Build the C library first. Then build the package with fpm from the `fortran` folder.

```
cargo build --release --manifest-path capi/Cargo.toml
cd fortran
fpm build --link-flag "$PWD/../target/release/libricemath_fftlog_capi.a -ldl -lpthread -lm"
```

The package needs `gfortran` and `fpm`. It needs no other library.
In your own `fpm.toml` add the folder as a path dependency and use `use ricemath_fftlog`.

## Example

```fortran
program demo
  use, intrinsic :: iso_c_binding, only: c_double
  use ricemath_fftlog
  implicit none
  integer, parameter :: dp = c_double
  complex(dp) :: lg
  real(dp) :: grid(3), x(4), y(4), bad(2)
  integer :: st

  st = ln_gamma((5.0_dp, 0.0_dp), lg)
  print '(a,f9.6)', 'ln_gamma(5) = ', real(lg)
  st = log_grid(1.0_dp, 0.5_dp, grid)
  print '(a,3f10.6)', 'log_grid    = ', grid
  x = [1.0_dp, 2.0_dp, 3.0_dp, 4.0_dp]
  st = fht(x, 0.0_dp, 0.25_dp, 0.0_dp, 0.0_dp, y)
  print '(a,4f10.6)', 'fht         = ', y
  st = log_grid(-1.0_dp, 0.5_dp, bad)
  if (st /= RM_OK) print '(2a)', 'error: ', last_error_message()
end program demo
```

Output:

```
ln_gamma(5) =  3.178054
log_grid    =  0.606531  1.000000  1.648721
fht         =  4.344066  1.750034  1.575766  2.330134
error: center: must be finite and positive
```

## How to read an error

Each function returns an integer status. `RM_OK` (0) means success.
The other values are `RM_INVALID`, `RM_LENGTH`, `RM_OVERFLOW`, `RM_NULL` and `RM_INTERNAL`.
A function never stops your program. The output argument is not valid when the status is not `RM_OK`.
After a failure call `last_error_kind()`, `last_error_argument()` and `last_error_message()`.
The message has the form `<argument>: <reason>`. The argument names the input that is wrong.
The error text is kept in the module. Do not call the library from several threads and read it at the same time.

## Functions

Each function takes plain arrays and returns a status. The result comes last in the argument list, in `out`.
A `std_dev` argument is optional. Give it with `out_std`. It has one value for all samples, or one value for each sample.
It must be finite and not negative, in the unit of the samples.
Grid steps and offsets are in `ln` units.
Each name below also exists with the suffix `_f32` for single precision, except the two Ogata functions.

| Function | In plain words | Inputs | Result |
|---|---|---|---|
| `ln_gamma(z, out)` | Gives the logarithm of the gamma function of a complex number. | `z`, one complex number. The real part must be above 0 and at most 1e6. | `out`, one complex number. |
| `new_complex(re, im, out)` | Builds a complex number. | `re`, `im`, finite numbers. | `out`, one complex number. |
| `coefficients(mu, bias, n, dln, offset, out)` | Gives the numbers that the transform multiplies in. | Order `mu`, `bias`, point count `n` above 0, step `dln` above 0, `offset`. | `out`, a complex array of `n/2 + 1` items. |
| `low_ringing_offset(mu, bias, dln, initial, out)` | Finds the best offset between the two grids. With it the transform has little ringing at the grid ends. | `mu`, `bias`, `dln` above 0, the offset `initial` you would like. | `out`, the offset in `ln` units. |
| `log_grid(center, dln, out)` | Makes a logarithmic grid: points whose neighbours have a constant ratio. | `center` above 0, `dln` above 0. The size of `out` is the point count. | `out`, the points. |
| `reciprocal_center(center, offset, out)` | Gives the centre of the partner grid `k` when you know the centre of the grid `r`. | `center` above 0, `offset`. | `out`, one number. |
| `fht_scratch_len(n, out)` | Tells you how big the work buffer of `fht` is. The package keeps the buffers for you. | `n`, the number of samples. | `out`, the number of complex items. |
| `fht(a, mu, dln, offset, bias, out, std_dev, out_std)` | Computes the Hankel transform of a list of values on a logarithmic grid, for all `k` at once. | Samples `a` (not empty, finite), order `mu`, `dln` above 0, `offset`, `bias`. `out` has the size of `a`. | `out`, and `out_std` when you give `std_dev`. |
| `ifht(a, mu, dln, offset, bias, out, std_dev, out_std)` | Undoes `fht`. | The same as `fht`. `a` holds the transformed values. | The same as `fht`. |
| `spherical_bessel(a, l, dln, offset, bias, out, std_dev, out_std)` | Computes a Hankel-type transform with a spherical kernel. Use it for problems with spherical symmetry in three dimensions. | The same as `fht`, but `l` is the order of the spherical Bessel function. | The same as `fht`. |
| `ispherical_bessel(a, l, dln, offset, bias, out, std_dev, out_std)` | Undoes `spherical_bessel`. | The same as `spherical_bessel`. | The same as `fht`. |
| `mellin_scratch_len(n, out)` | Tells you how big the work buffer of the Mellin functions is. | `n`, the number of samples. | `out`, the number of complex items. |
| `mellin(a, dln, c, out, std_dev, out_std)` | Computes the Mellin transform of samples on a log grid, on a line `c + i t` in the complex plane. | Samples `a`, `dln` above 0, `c`. `out` is complex and has the size of `a`. | `out`. With `std_dev`, `out_std(3, n)` holds the variances `var_re`, `var_im` and the covariance `cov` for each sample. |
| `inverse_mellin(a, dln, c, out)` | Undoes `mellin`. | Complex values `a`, `dln`, `c`. | `out`, a real array. |
| `hankel_ogata(a, nu, k, n, h, value, error)` | Computes the Hankel integral for one value of `k`. Use it when `k` is not on a log grid. | `a`, the function values at the nodes of `hankel_ogata_nodes`; order `nu`, a whole number; `k` above 0; term count `n`; step `h` above 0. | `value` and `error`. The error is an estimate of the cut-off error. It is not a standard uncertainty. |
| `hankel_ogata_nodes(nu, k, n, h, out)` | Gives the points where you must compute your function for `hankel_ogata`. | `nu`, `k`, `n`, `h` as above. | `out`, the nodes. |
| `fht_u_scratch_len(n, out)` | Tells you how big the work buffer of the transforms with uncertainty is. | `n`, the number of samples. | `out`, the number of complex items. |
| `amplitude_phase_std(re, im, var_re, var_im, cov, out)` | Turns the variances of a complex output into the uncertainty of its size (amplitude) and of its angle (phase). | The output `re + i im`, the variances `var_re` and `var_im` (not negative), the covariance `cov`. | `out`, the amplitude uncertainty. |
| `from_f64(v, out)`, `to_f64(v, out)` | Convert a number to the float type of the library, and back. | One number. | One number. |
| `ln_f(v, out)`, `atan2_f(v, x, out)`, `hypot_f(v, y, out)`, `is_finite_f(v, out)` | Natural logarithm, angle of the point (`x`, `v`), length of the vector (`v`, `y`), and a check for a finite number. | Numbers. | A number, or a logical for `is_finite_f`. |

The functions with uncertainty are `fht`, `ifht`, `spherical_bessel`, `ispherical_bessel` and `mellin` with the `std_dev` argument.
They give the same values with and without `std_dev`.
The errors of different samples are independent.
A zero input uncertainty gives a zero output uncertainty.

## Release notes

Version 0.1.0: first version. It has the Hankel, spherical Bessel and Mellin transforms, the Ogata rule, the uncertainty of the outputs, the low-ringing offset, the grid functions and the complex log-gamma function.

## Source

The source folder is at https://github.com/ricemath/ricemath-fftlog/tree/main/fortran

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fftlog/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fftlog/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
