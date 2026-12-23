# PLAN: ricemath-fftlog

Status: seeded. The seed holds the error type, `ln_gamma`, type `Complex`, the fixtures of every planned function and
the gate. The other functions come row by row. Nothing is published (`publish = false`).

Fast Hankel transform on a logarithmic grid (FFTLog) for f32 and f64, with the low-ringing offset, a power-law bias and the complex log-gamma function. no_std, no allocation, bit-identical on every platform through libm.

## Functions

- `complex`: Complex (seed)
- `gamma`: ln_gamma(z) (seed)
- `coefficient`: coefficients(mu, bias, n, dln, offset, out: &mut [Complex<T>]) (n / 2 + 1 items: u_m = U(bias + 2 pi i m / (n dln)) e^(-2 pi i m offset / (n dln)), U(x) = 2^x gamma((mu + 1 + x) / 2) / gamma((mu + 1 - x) / 2)), low_ringing_offset(mu, bias, dln, initial) -> T
- `transform`: fht_scratch_len(n) -> Option<usize>, fht(a, mu, dln, offset, bias, out, scratch), ifht(a, mu, dln, offset, bias, out, scratch)
- `grid`: log_grid(center, dln, out: &mut [T]), reciprocal_center(center, offset) -> T

Signatures are the short form: a function that can fail gives `Result<_, Error>`, `out` and `work` or
`scratch` are slices of the caller, and a float function is generic over the sealed trait `Float`.

## Limits of the scope

No general FFT library: the internal FFT is private. Release 0.1 leaves out quadrature (Ogata) and the spherical shortcut; `hankel_ogata`, `spherical_bessel`, `mellin` and the `_u` functions now add them.

## Design

- `no_std` with no allocation: the caller gives each buffer. No `unsafe`. Dependency: `libm` for each elementary function, so results have the same bits on every platform.
- An error names the argument and the rule. A function that returns an error leaves `out` unchanged where
  that costs nothing, and its doc comment says so.
- No function panics for any input. Integer results that do not fit give `Error::Overflow`.

## Fixtures

`tests/fixtures/values.tsv` has the columns function, args, error, value, scale. Arguments have a semicolon
between them, list items a comma, and lists of lists a vertical bar. The generator uses mpmath at 50 digits for the gamma function and the coefficients, and scipy.fft.fht for the transforms.

## Rows

1. `FFTLOG-COEFFICIENTS`: the coefficients of the transform and the low-ringing offset
2. `FFTLOG-TRANSFORM`: the forward and inverse Hankel transform on a logarithmic grid
3. `FFTLOG-GRID`: the logarithmic grid and its partner
4. The C library in `capi/`, then the wasm package in `wasm/`, then the Python package in `python/`.
