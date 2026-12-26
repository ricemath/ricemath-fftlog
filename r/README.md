# ricemathfftlog for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-fftlog/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fftlog/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fftlog/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fftlog/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fftlog/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fftlog/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fftlog/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fftlog/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fftlog/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/pages/under-construction.md#vb)

This package computes the fast Hankel transform on a logarithmic grid (FFTLog).
It also gives the spherical Bessel transform, the Mellin transform, the low-ringing offset and the complex log-gamma function.
It calls the C library of ricemath-fftlog. Results are the same on every platform.
Samples are R numeric vectors (double precision).

## Install

Build the C library first. Then install the package from the source folder.

```
cargo build --release --manifest-path capi/Cargo.toml
R CMD INSTALL r
```

The package needs a C compiler. It needs no other R package. The `testthat` package runs the tests.

## Example

```r
library(ricemathfftlog)

print(ln_gamma(5+0i))
print(log_grid(1, 0.5, 3))
print(fht(c(1, 2, 3, 4), 0, 0.25, 0, 0))
r <- tryCatch(log_grid(-1, 0.5, 4), error = function(e) conditionMessage(e))
print(r)
```

Output:

```
[1] 3.178054+0i
[1] 0.6065307 1.0000000 1.6487213
[1] 4.344066 1.750034 1.575766 2.330134
[1] "ricemathfftlog: invalid-input: center: must be finite and positive"
```

## How to read an error

A function that gets input it cannot use stops with an R error.
Use `tryCatch` to keep your program running.
The message has the form `ricemathfftlog: <kind>: <argument>: <reason>`.
The kind is `invalid-input`, `length`, `overflow`, `null` or `internal`.
The argument names the input that is wrong. The reason says which rule it broke.

## Functions

Each function takes plain R vectors. A `std_dev` argument is optional.
Give one value for all samples, or one value for each sample.
It must be finite and not negative, in the unit of the samples.
The function then returns a list with `values` and `std_dev`.
Grid steps and offsets are in `ln` units.

| Function | In plain words | Inputs | Result |
|---|---|---|---|
| `ln_gamma(z)` | Gives the logarithm of the gamma function of a complex number. | `z`, one complex number. The real part must be above 0 and at most 1e6. | One complex number. |
| `new_complex(re, im)` | Builds a complex number. | `re`, `im`, finite numbers. | One complex number. |
| `coefficients(mu, bias, n, dln, offset)` | Gives the numbers that the transform multiplies in. | Order `mu`, `bias`, point count `n` above 0, step `dln` above 0, `offset`. | A complex vector of `n %/% 2 + 1` items. |
| `low_ringing_offset(mu, bias, dln, initial)` | Finds the best offset between the two grids. With it the transform has little ringing at the grid ends. | `mu`, `bias`, `dln` above 0, the offset `initial` you would like. | The offset, in `ln` units. |
| `log_grid(center, dln, n)` | Makes a logarithmic grid: points whose neighbours have a constant ratio. | `center` above 0, `dln` above 0, `n` above 0. | A numeric vector of `n` points. |
| `reciprocal_center(center, offset)` | Gives the centre of the partner grid `k` when you know the centre of the grid `r`. | `center` above 0, `offset`. | One number. |
| `fht_scratch_len(n)` | Tells you how big the work buffer of `fht` must be. The package keeps the buffers for you. | `n`, the number of samples. | The number of complex items. |
| `fht(a, mu, dln, offset, bias, std_dev = NULL)` | Computes the Hankel transform of a list of values on a logarithmic grid, for all `k` at once. | Samples `a` (not empty, finite), order `mu`, `dln` above 0, `offset`, `bias`. | A numeric vector. |
| `ifht(a, mu, dln, offset, bias, std_dev = NULL)` | Undoes `fht`. | The same as `fht`. `a` holds the transformed values. | A numeric vector. |
| `spherical_bessel(a, l, dln, offset, bias, std_dev = NULL)` | Computes a Hankel-type transform with a spherical kernel. Use it for problems with spherical symmetry in three dimensions. | The same as `fht`, but `l` is the order of the spherical Bessel function. | A numeric vector. |
| `ispherical_bessel(a, l, dln, offset, bias, std_dev = NULL)` | Undoes `spherical_bessel`. | The same as `spherical_bessel`. | A numeric vector. |
| `mellin_scratch_len(n)` | Tells you how big the work buffer of the Mellin functions must be. | `n`, the number of samples. | The number of complex items. |
| `mellin(a, dln, c, std_dev = NULL)` | Computes the Mellin transform of samples on a log grid, on a line `c + i t` in the complex plane. | Samples `a`, `dln` above 0, `c`. | A complex vector. With `std_dev`, a list with `values` and `variance`, a matrix with columns `var_re`, `var_im` and `cov`. |
| `inverse_mellin(a, dln, c)` | Undoes `mellin`. | Complex values `a`, `dln`, `c`. | A numeric vector. |
| `hankel_ogata(f, nu, k, n, h)` | Computes the Hankel integral for one value of `k`. Use it when `k` is not on a log grid. | `f`, a function of `x` that returns finite numbers for `x > 0`; order `nu`, a whole number; `k` above 0; term count `n`; step `h` above 0. | A list with `value` and `error`. The error is an estimate of the cut-off error. It is not a standard uncertainty. |
| `fht_u_scratch_len(n)` | Tells you how big the work buffer of the transforms with uncertainty must be. | `n`, the number of samples. | The number of complex items. |
| `amplitude_phase_std(re, im, var_re, var_im, cov)` | Turns the variances of a complex output into the uncertainty of its size (amplitude) and of its angle (phase). | The output `re + i im`, the variances `var_re` and `var_im` (not negative), the covariance `cov`. | `c(amplitude_std, phase_std)`. The phase is in radians. |
| `from_f64(v)`, `to_f64(v)` | Convert a number to the float type of the library, and back. | One number. | One number. |
| `ln_f(v)`, `atan2_f(v, x)`, `hypot_f(v, y)`, `is_finite_f(v)` | Natural logarithm, angle of the point (`x`, `v`), length of the vector (`v`, `y`), and a check for a finite number. | Numbers. | A number, or `TRUE` or `FALSE`. |

The functions with uncertainty are `fht`, `ifht`, `spherical_bessel`, `ispherical_bessel` and `mellin` with the `std_dev` argument.
They give the same values with and without `std_dev`.
The errors of different samples are independent.
A zero input uncertainty gives a zero output uncertainty.
The name `coefficients` is also the name of a function of the `stats` package.
Call `ricemathfftlog::coefficients` to use this one.

## Release notes

Version 0.1.0: first version. It has the Hankel, spherical Bessel and Mellin transforms, the Ogata rule, the uncertainty of the outputs, the low-ringing offset, the grid functions and the complex log-gamma function.

## Source

The source folder is at https://github.com/ricemath/ricemath-fftlog/tree/main/r

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fftlog/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fftlog/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
