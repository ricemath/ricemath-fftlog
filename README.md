# ricemath-fftlog

Languages: [Rust](https://github.com/ricemath/ricemath-fftlog) | [C](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/c-api.md) | [Python](https://github.com/ricemath/ricemath-fftlog/tree/main/python) | [JavaScript](https://github.com/ricemath/ricemath-fftlog/tree/main/wasm/js) | [Java](https://github.com/ricemath/ricemath-fftlog/tree/main/java) | [C# and .NET](https://github.com/ricemath/ricemath-fftlog/tree/main/csharp) | [COBOL](https://github.com/ricemath/ricemath-fftlog/tree/main/cobol)

This library turns a list of function values on a logarithmic grid into a new list on a partner grid. The rule it uses is the [Hankel transform](https://en.wikipedia.org/wiki/Hankel_transform), and the fast method is called FFTLog. It works for `f32` and `f64`, needs no allocation (`no_std`), and gives the same bits on every platform through `libm`.

**What you can do with it:**

- Make a logarithmic grid of points, and the center of its partner grid (`log_grid`, `reciprocal_center`).
- Find the best offset between the two grids, so that the transform has little ringing (`low_ringing_offset`).
- Compute the Hankel transform of many samples at once, and undo it (`fht`, `ifht`).
- Compute the transform with a spherical kernel, and undo it (`spherical_bessel`, `ispherical_bessel`).
- Compute the [Mellin transform](https://en.wikipedia.org/wiki/Mellin_transform) of samples, and undo it (`mellin`, `inverse_mellin`).
- Compute the Hankel integral for one value of `k` (`hankel_ogata`).
- Get the standard uncertainty of each output (`fht_u`, `mellin_u`, `amplitude_phase_std`).
- Compute the logarithm of the [gamma function](https://en.wikipedia.org/wiki/Gamma_function) of a complex number (`ln_gamma`).

See [the page of each function](docs/pages/functions.md) for inputs, results, errors, examples and drawings.

## Status

Started. Nothing is published. `PLAN.md` lists the functions that follow.

## Example

```rust
use ricemath_fftlog::{Complex, ln_gamma};
let y = ln_gamma(Complex::new(5.0_f64, 0.0)).unwrap();
assert!((y.re - 24.0_f64.ln()).abs() < 1e-14);
```

## Functions

- `ln_gamma`, type `Complex`
- `coefficients`, `low_ringing_offset`
- `fht_scratch_len`, `fht`, `ifht`
- `log_grid`, `reciprocal_center`

## C library

Build `ricemath-fftlog-capi` for static and shared C libraries.
Ogata supports `double`. Other functions support `double` and `float`. See [the C API](docs/c-api.md).

A pure Go port of every function is in `go/` (package `fftlog`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).

A native Ada 2022 port of every function is in `ada/` (Alire crate `ricemath_fftlog`, generic over the number type); see [docs/ada.md](docs/ada.md).

A Perl binding of the C library is in `perl/` (module `Math::RiceMath::Fftlog`, FFI::Platypus); see [docs/perl.md](docs/perl.md).

- [Excel XLL](docs/excel-xll.md)
- MATLAB and Octave functions (`ricemath.fftlog`, over the C library, with an Octave package): [docs/matlab.md](docs/matlab.md)
- [Excel add-in](docs/excel.md)
## Python package

`python/` holds `pyrmathfftlog`, a ctypes package over the C library. See `python/README.md`.

## Limits

The internal FFT is private. Ogata supports nonnegative integer orders in f64.

Sources and methods: 12 of 22 public functions have a complete source entry; 10 are in the gap list. See [the bibliography](docs/pages/bibliography.md).

## Licence

MIT OR Apache-2.0. See `PROVENANCE.md` for the sources.

## Spectral functions

`spherical_bessel`, `ispherical_bessel`, `mellin`, `inverse_mellin`, `hankel_ogata`, the `_u` functions with uncertainty (`fht_u`, `ifht_u`, `spherical_bessel_u`, `ispherical_bessel_u`, `mellin_u`) and `amplitude_phase_std`. See `docs/spectral-methods.md`.

C, Java, JavaScript and Python expose the spectral functions and uncertainty helpers.
See [Java](java/README.md), [C](docs/c-api.md), [JavaScript](wasm/js/README.md) and [Python](python/README.md).
Python uses optional `std_dev`. JavaScript uses optional `stdDev`.
C has separate `_u` functions and caller-owned buffers.
