# Blood package ricemath_fftlog

**Languages:** [Rust](https://github.com/ricemath/ricemath-fftlog/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fftlog/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fftlog/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fftlog/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fftlog/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fftlog/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fftlog/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fftlog/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fftlog/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fftlog/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fftlog/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fftlog/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fftlog/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-fftlog/blob/main/blood/README.md)

**Blood itself is pre-alpha. It changes often and is not for production use. This package is tested with Blood 0.0.25 only.**

This package turns function values on a logarithmic grid into values on a partner grid with the FFTLog method. The Rust library of this repository gives the expected values of its tests. It is written in Blood only. It calls no C library and no Rust library.

It has the logarithm of the gamma function of a complex number, the coefficients of the transform, the offset with little ringing, the logarithmic grids, the Mellin transform, the standard uncertainty of the Mellin output and the batch forms. Each function has a `f32` form with the ending `_f32`. Some functions of the Rust library are not in this package: see the section Not in this language.

## Install

Blood has no package registry. Add the package with `blood pkg add` and the Git address of this repository. Use a tag or a full commit, and the flag `--path blood/fftlog` for the folder of the package. Run `blood guide packages` for the rules. A flag `--tag`, `--branch` or `--rev` names the tag, the branch or the commit.

```text
blood pkg add https://github.com/ricemath/ricemath-fftlog --rev FULL_COMMIT --path blood/fftlog
```

Replace `FULL_COMMIT` with the full commit of the release that you want. This repository has no Blood tag yet. Then run `blood pkg lock`.

## Example

The example finds the logarithm of the gamma function of `0.25 + 0.125i`. It is one program in `blood/example/`. The gate builds it, runs it and compares the code and the output with this page.

```blood
namespace example

priv fn say(text: str) -> bool needs { std.sys.Stdio } {
    let result = try std.sys.Stdio.write_out(std.bytes.of_str("$text\n"))
    result.is_ok()
}

priv fn run() -> u8 needs { std.sys.Stdio } {
    let z = ricemath_fftlog.Complex.new(0.25, 0.125)
    let r = ricemath_fftlog.ln_gamma(z) catch {
        ricemath_fftlog.Error.InvalidInput { name, reason } => {
            say("error: $name: $reason")
            return 1
        }
        ricemath_fftlog.Error.Length { name, expected, found } => {
            say("error: length of $name")
            return 1
        }
        ricemath_fftlog.Error.Overflow { function } => {
            say("error: overflow in $function")
            return 1
        }
        ricemath_fftlog.Error.Write => {
            say("error: write")
            return 1
        }
    }
    say("ln gamma = ${r.re} ${r.im}i")
    0
}

pub fn main() -> u8 {
    provide { std.sys.Host } { run() }
}
```

Output:

```text
ln gamma = 1.167124745441713 -0.49164920920370747i
```

## Errors

A function that can refuse its input has the type `fails { Error }`. Handle the error with `catch`, as the example does. `Error` has four cases:

- `InvalidInput { name, reason }`: the input `name` is not allowed. The `reason` says why.
- `Length { name, expected, found }`: the buffer `name` has `found` items but needs `expected`.
- `Overflow { function }`: a result does not fit in the number type.
- `Write`: a result cannot be written.

`Error.message` gives the text of an error. An error leaves the output as the function page says.

## Functions

The words below come from the [function page](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/pages/functions.md). A Blood function takes the lengths of its output buffers as numbers and returns a new vector.

- `ln_gamma(z: Complex) -> Complex`: the logarithm of the gamma function of a complex number. Input: the real part must be above 0 and at most 1e6; the imaginary part must be between -1e6 and 1e6. Result: a `Complex`. The imaginary part is the continuous one: it is 0 on the real axis.
- `coefficients(mu, bias, n, dln, offset, out_len) -> Vec<Complex>`: the numbers that the transform multiplies in. Inputs: `mu` (order of the Bessel function, finite), `bias` (finite), `n` (number of grid points, above 0), `dln` (grid step in `ln`, finite and above 0), `offset` (finite), `out_len` (at least `n / 2 + 1`). Result: the first `n / 2 + 1` coefficients.
- `low_ringing_offset(mu, bias, dln, initial) -> f64`: the best offset between the two grids. Inputs: `mu`, `bias`, `dln` (finite and above 0) and `initial` (the offset you would like). Result: an offset within `dln / 2` of `initial`, apart from rounding.
- `log_grid(center, dln, src) -> Vec<f64>`: a logarithmic grid. Inputs: `center` (finite and above 0), `dln` (the step in `ln`, finite and above 0) and `src` (a nonempty vector of the length of the grid). Result: point `j` is `center * exp((j - (n - 1) / 2) * dln)`.
- `reciprocal_center(center, offset) -> f64`: the centre of the partner grid. Inputs: `center` (finite and above 0) and `offset` (finite). Result: `exp(offset) / center`.
- `fht_scratch_len(n) -> Option<u64>` and `fht_u_scratch_len(n) -> Option<u64>`: the size of the work buffer of a Hankel transform of `n` samples. `None` for zero or on overflow.
- `mellin_scratch_len(n) -> Option<u64>`: the size of the work buffer of the Mellin functions. `None` for zero or on overflow.
- `mellin(a, dln, c, out_len, scratch_len) -> Vec<Complex>`: the Mellin transform of samples `a` on a log grid, on the line `c + i t`. Inputs: `a` (nonempty and finite), `dln` (finite and above 0), `c` (finite). Result: the values in Fourier order.
- `inverse_mellin(m, dln, c, out_len, scratch_len) -> Vec<f64>`: the inverse of `mellin`. Use the same `dln` and `c`. Result: the real samples.
- `mellin_u(a, std_dev, dln, c, out_len, out_var_len, scratch_len) -> MellinU`: `mellin` with the standard uncertainty of the samples. Result: the values `out` and the variances `var`.
- `amplitude_phase_std(re, im, var_re, var_im, cov) -> Vec<f64>`: the standard uncertainty of the amplitude and of the phase (radians) of a complex number.
- `ln_gamma_batch`, `reciprocal_center_batch` and `low_ringing_offset_batch`: the same functions for many rows. A fault names the index of the row.
- The types `Complex` (`re`, `im`; `Complex.new`, `Complex.add`, `Complex.sub`, `Complex.mul`) and `Error`.

## Not in this language

Not in this language: fht, ifht, fht_u, ifht_u, spherical_bessel, ispherical_bessel, spherical_bessel_u, ispherical_bessel_u (they need the coefficients in a transform that this package does not have yet); hankel_ogata, hankel_ogata_f32 (they need the Bessel function of the second kind, which Blood 0.0.25 gives a different NaN sign for); `low_ringing_offset_ratio`, `ln_gamma_ratio`, `reciprocal_center_ratio` and every number form with the endings `_ratio`, `_i64`, `_u` and `_propagate`, except `mellin_u` (they need the shared number types as a Blood package); `ln_gamma_u`, `reciprocal_center_u` (forms with uncertainty); `y0`, `y1`, `yn` (different NaN sign in Blood 0.0.25).

The faults of the compiler that the package works around are in [blood/COMPILER-BUGS.md](https://github.com/ricemath/ricemath-fftlog/blob/main/blood/COMPILER-BUGS.md).

## Release notes

No release yet.

## Source

The source is in the folder [blood/](https://github.com/ricemath/ricemath-fftlog/tree/main/blood). The package is `blood/fftlog`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fftlog/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fftlog/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
