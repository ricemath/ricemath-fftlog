# ricemath-fftlog

**Languages:** [Rust](https://github.com/ricemath/ricemath-fftlog/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fftlog/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fftlog/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fftlog/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fftlog/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fftlog/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fftlog/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fftlog/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fftlog/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fftlog/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fftlog/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fftlog/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fftlog/blob/main/vb/README.md)

This library turns a list of function values on a logarithmic grid into a new list on a partner grid. The rule it uses is the [Hankel transform](https://en.wikipedia.org/wiki/Hankel_transform), and the fast method is called FFTLog. It works for `f32` and `f64`, needs no allocation (`no_std`), and gives the same bits on every platform through `libm`.

**What you can do with it:**

- Make a logarithmic grid of points, and the center of its partner grid (`log_grid`, `reciprocal_center`).
- Get the coefficients of the transform kernel (`coefficients`).
- Find the best offset between the two grids, so that the transform has little ringing (`low_ringing_offset`).
- Compute the Hankel transform of many samples at once, and undo it (`fht`, `ifht`). Find the size of the work buffer (`fht_scratch_len`).
- Compute the transform with a spherical kernel, and undo it (`spherical_bessel`, `ispherical_bessel`).
- Compute the [Mellin transform](https://en.wikipedia.org/wiki/Mellin_transform) of samples, and undo it (`mellin`, `inverse_mellin`). Find the size of its work buffer (`mellin_scratch_len`).
- Compute the Hankel integral for one value of `k` (`hankel_ogata`).
- Get the standard uncertainty of each output (`fht_u`, `ifht_u`, `spherical_bessel_u`, `ispherical_bessel_u`, `mellin_u`, `amplitude_phase_std`). Find the size of the work buffer (`fht_u_scratch_len`). See the [guide for numbers with an uncertainty](docs/guide/numbers-with-an-uncertainty.md).
- Compute the logarithm of the [gamma function](https://en.wikipedia.org/wiki/Gamma_function) of a complex number (`ln_gamma`).

## Install

```sh
cargo add ricemath-fftlog
```

For a system without the standard library, add this to `Cargo.toml`:

```toml
[dependencies]
ricemath-fftlog = { version = "0.1.0", default-features = false }
```

The `std` feature is empty; the crate remains `no_std` with or without it.

## Quick start

```rust
use ricemath_fftlog::{Complex, ln_gamma};

fn main() {
    let y = ln_gamma(Complex::new(5.0_f64, 0.0)).unwrap();
    println!("ln_gamma(5) = {:.6}", y.re);
}
```

It prints:

```text
ln_gamma(5) = 3.178054
```

## Functions

See [the page of each function](docs/pages/functions.md) for inputs, results, errors, examples and drawings. The spectral functions are described in `docs/spectral-methods.md`.

## Other languages

Each language has its own page. The language line at the top of this page links to them.
Ogata supports `double`. Other functions support `double` and `float`. See [the C API](docs/c-api.md).
`python/` holds `pyrmathfftlog`, a ctypes package over the C library. See `python/README.md`.
A pure Go port is in `go/`, a native Ada 2022 port is in `ada/`, and a Perl binding is in `perl/`. See [Go](docs/go.md), [Ada](docs/ada.md), [Perl](docs/perl.md), [MATLAB and Octave](docs/matlab.md), [Excel add-in](docs/excel.md) and [Excel XLL](docs/excel-xll.md).

## Limits

The internal FFT is private. Ogata supports nonnegative integer orders in f64.

The [bibliography](docs/pages/bibliography.md) names the source of each function.

## Release notes

Version 0.1.0 is the first version. See the [changelog](CHANGELOG.md) for each change.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fftlog/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fftlog/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
