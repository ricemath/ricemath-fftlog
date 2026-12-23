# ricemath-fftlog

Fast Hankel transform on a logarithmic grid (FFTLog) for f32 and f64, with the low-ringing offset, a power-law bias and the complex log-gamma function. no_std, no allocation, bit-identical on every platform through libm.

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

## Python package

`python/` holds `pyrmathfftlog`, a ctypes package over the C library. See `python/README.md`.

## Limits

The internal FFT is private. Ogata supports nonnegative integer orders in f64.

## Licence

MIT OR Apache-2.0. See `PROVENANCE.md` for the sources.

## Spectral functions

`spherical_bessel`, `ispherical_bessel`, `mellin`, `inverse_mellin`, `hankel_ogata`, the `_u` functions with uncertainty (`fht_u`, `ifht_u`, `spherical_bessel_u`, `ispherical_bessel_u`, `mellin_u`) and `amplitude_phase_std`. See `docs/spectral-methods.md`.

C, JavaScript and Python expose the spectral functions and uncertainty helpers.
See [C](docs/c-api.md), [JavaScript](wasm/js/README.md) and [Python](python/README.md).
Python uses optional `std_dev`. JavaScript uses optional `stdDev`.
C has separate `_u` functions and caller-owned buffers.
