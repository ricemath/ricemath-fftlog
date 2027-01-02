# ricemath-fftlog

**Languages:** [Rust](https://github.com/ricemath/ricemath-fftlog/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fftlog/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fftlog/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fftlog/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fftlog/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fftlog/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fftlog/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fftlog/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fftlog/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fftlog/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fftlog/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fftlog/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fftlog/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-fftlog/blob/main/blood/README.md)

## In plain words

This library turns a list of function values on a logarithmic grid into a new list on a partner grid. The rule it uses is the [Hankel transform](https://en.wikipedia.org/wiki/Hankel_transform), and the fast method is called FFTLog.

**What you can do with it:**

- Make a logarithmic grid of points, and the centre of its partner grid ([log_grid](#log_grid), [reciprocal_center](#reciprocal_center)).
- Find the best offset between the two grids, so that the transform has little <abbr title="Ringing is an unwanted wiggle that can appear in the result.">ringing</abbr> ([low_ringing_offset](#low_ringing_offset)).
- Compute the Hankel transform of many samples at once, and undo it ([fht](#fht), [ifht](#ifht)).
- Compute the transform of a function with a spherical kernel, for example in three dimensions ([spherical_bessel](#spherical_bessel), [ispherical_bessel](#ispherical_bessel)).
- Compute the [Mellin transform](https://en.wikipedia.org/wiki/Mellin_transform) of samples, and undo it ([mellin](#mellin), [inverse_mellin](#inverse_mellin)).
- Compute the Hankel integral for one value of `k` only ([hankel_ogata](#hankel_ogata)).
- Get the standard uncertainty of each output from the uncertainty of each input ([fht_u](#fht_u), [mellin_u](#mellin_u), [amplitude_phase_std](#amplitude_phase_std)).
- Compute the logarithm of the [gamma function](https://en.wikipedia.org/wiki/Gamma_function) of a complex number ([ln_gamma](#ln_gamma)).

**Who uses it:**

- Cosmologists. They turn a [power spectrum](https://en.wikipedia.org/wiki/Spectral_density) into a [correlation function](https://en.wikipedia.org/wiki/Correlation_function_(astronomy)) and back. Both span many orders of size, so a logarithmic grid fits.
- Optics engineers. They find the [diffraction](https://en.wikipedia.org/wiki/Diffraction) pattern of a round aperture, because the [Fourier transform](https://en.wikipedia.org/wiki/Fourier_transform) of a round shape is a Hankel transform.
- Physicists who solve [wave](https://en.wikipedia.org/wiki/Wave_equation) problems with round symmetry in two or three dimensions.
- Scientists who must report an error bar on a transformed signal.

**Main topics:**

- [Hankel transform](https://en.wikipedia.org/wiki/Hankel_transform): a Fourier transform for functions with round symmetry. It uses a [Bessel function](https://en.wikipedia.org/wiki/Bessel_function) as its kernel.
- [Logarithmic scale](https://en.wikipedia.org/wiki/Logarithmic_scale): the grid points have a constant ratio, not a constant gap.
- [Fast Fourier transform](https://en.wikipedia.org/wiki/Fast_Fourier_transform): the fast tool inside `fht`. On a log grid, the transform becomes a [convolution](https://en.wikipedia.org/wiki/Convolution).
- [Mellin transform](https://en.wikipedia.org/wiki/Mellin_transform): a transform that fits a log grid, because it turns a change of scale into a shift.
- [Gamma function](https://en.wikipedia.org/wiki/Gamma_function): its logarithm gives the coefficients of the transform.
- [Propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty): the `_u` functions give the exact variance of each output.
- [Numerical integration](https://en.wikipedia.org/wiki/Numerical_integration): `hankel_ogata` is a quadrature rule for one value of `k`.

**A worked example.** The integral of `exp(-x^2/2) J_0(k x) x dx` is `exp(-k^2/2)`. For `k = 1` the exact value is `exp(-1/2)`, about 0.6065.

```rust
use ricemath_fftlog::hankel_ogata;
let (value, error) = hankel_ogata(|x| (-0.5 * x * x).exp(), 0, 1.0, 2000, 0.005)?;
assert!((value - (-0.5_f64).exp()).abs() < 1e-6); // 0.6065 to six places
assert!(error < 1e-5);
```

A smaller example gives the logarithm of the gamma function of 5. It is `ln 24`, and the imaginary part is 0:

```rust
use ricemath_fftlog::{Complex, ln_gamma};
let y = ln_gamma(Complex::new(5.0_f64, 0.0))?;
assert!((y.re - 24.0_f64.ln()).abs() < 1e-14);
assert_eq!(y.im, 0.0);
```

![A log grid seen on a plain axis and on a log axis](../images/log-grid.svg)

## Words to know

- **Order (`mu`, `nu`, `l`):** the number that picks the [Bessel function](https://en.wikipedia.org/wiki/Bessel_function) of the kernel. It is the "order" of the function.
- **Logarithmic grid:** points with a constant ratio `exp(dln)` between neighbours. See [Geometric progression](https://en.wikipedia.org/wiki/Geometric_progression).
- **`dln`:** the step of the grid in the natural [logarithm](https://en.wikipedia.org/wiki/Natural_logarithm). It has no unit.
- **Centre (`center`):** the middle point of a grid.
- **Offset:** the shift in `ln` between the two grids. The centres obey `k_c r_c = exp(offset)`.
- **Low-ringing offset:** the offset that makes the last coefficient real. Then the result has less [ringing](https://en.wikipedia.org/wiki/Ringing_(signal)).
- **Bias:** a power-law weight `exp(-bias x)` on the samples. [fht](#fht) shows where it enters.
- **Coefficients:** the numbers `u_m` that the transform multiplies in the frequency domain.
- **Scratch:** a work buffer that the caller gives. The library never allocates.
- **Nyquist coefficient:** the last frequency of an even-length transform. See [Nyquist frequency](https://en.wikipedia.org/wiki/Nyquist_frequency).
- **Bluestein convolution:** a way to run an FFT for a length that is not a power of two. See [chirp Z-transform](https://en.wikipedia.org/wiki/Chirp_Z-transform).
- **Standard uncertainty (`std_dev`):** the [standard deviation](https://en.wikipedia.org/wiki/Standard_deviation) of the error of one sample. The `_u` functions treat the errors of the samples as independent.
- **Variance and covariance:** the square of the standard uncertainty, and the shared part of two values. See [variance](https://en.wikipedia.org/wiki/Variance) and [covariance](https://en.wikipedia.org/wiki/Covariance).
- **Complex number:** a number `re + i im`. See [complex number](https://en.wikipedia.org/wiki/Complex_number).
- **Amplitude and phase:** the size and the angle of a complex number. See [argument](https://en.wikipedia.org/wiki/Argument_(complex_analysis)).
- **Stirling series:** an [approximation](https://en.wikipedia.org/wiki/Stirling%27s_approximation) of the gamma function for large arguments.
- **`f32` and `f64`:** the [single](https://en.wikipedia.org/wiki/Single-precision_floating-point_format) and [double](https://en.wikipedia.org/wiki/Double-precision_floating-point_format) precision floating-point types.
- **`libm`:** a library of elementary functions. Because the crate uses it, the results have the same bits on every platform.
- <abbr title="The crate does not use the standard library, so it also runs on small devices.">`no_std`</abbr>: the crate needs no operating system.
- **FFTLog:** the name of the method. It does the Hankel transform with one FFT on a log grid.

**Types.**

- `Complex<T>`: a complex number with a real part `re` and an imaginary part `im`. The layout is that of a C struct.
- `Float`: the sealed trait for `f32` and `f64`. Other types do not work.
- `Error`: the error type. Its kinds are `InvalidInput` (names the argument and the rule), `Length` (names the slice, the expected and the found length), `Overflow` (names the function) and `Write`.

## How the parts fit together

![Map of the function groups and the usual order of calls](../images/call-map.svg)

- **Prepare.** [log_grid](#log_grid) makes the grid `r`. [reciprocal_center](#reciprocal_center) gives the centre of the partner grid `k`. [low_ringing_offset](#low_ringing_offset) gives a good `offset`. [fht_scratch_len](#fht_scratch_len) (or [mellin_scratch_len](#mellin_scratch_len), [fht_u_scratch_len](#fht_u_scratch_len)) tells you how big the work buffer must be.
- **Transform.** [fht](#fht) does the Hankel transform. [spherical_bessel](#spherical_bessel) does the same with a spherical kernel. [mellin](#mellin) does the Mellin transform. Each has an inverse: [ifht](#ifht), [ispherical_bessel](#ispherical_bessel), [inverse_mellin](#inverse_mellin).
- **One point.** Use [hankel_ogata](#hankel_ogata) when you need one `k`, or a `k` that is not on the grid.
- **Uncertainty.** [fht_u](#fht_u), [ifht_u](#ifht_u), [spherical_bessel_u](#spherical_bessel_u), [ispherical_bessel_u](#ispherical_bessel_u) and [mellin_u](#mellin_u) give the transform and an uncertainty for each output. [amplitude_phase_std](#amplitude_phase_std) turns the variances of a complex output into an uncertainty of amplitude and phase. The [guide for numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md) shows an example.
- **Inside.** [coefficients](#coefficients) makes the numbers that `fht` multiplies in. It uses [ln_gamma](#ln_gamma).
- **Usual order:** `log_grid`, then `reciprocal_center`, then `low_ringing_offset`, then a scratch length, then `fht`. Check the result with a pair that you know.

The steps inside `fht`:

![The steps inside fht: weight, FFT, multiply by the coefficients, inverse FFT, weight](../images/fht-steps.svg)

Which method to use is in [the spectral methods note](../spectral-methods.md): use `fht` for many `k` on a log grid and a smooth `f`. Use `hankel_ogata` for one `k`.

## Gamma function

### ln_gamma

**In plain words:** Gives the logarithm of the gamma function of a complex number. Use it when the gamma function itself would be too large to hold.

**Inputs:** `z`, a `Complex` number. The real part must be above 0 and at most 1e6. The imaginary part must be between -1e6 and 1e6.

**Result:** A `Complex` number. The imaginary part is the continuous one: it is 0 on the real axis and is not reduced to the range `-pi..=pi`.

**It fails when:** `Error::InvalidInput` when the real part is not above 0, or a part is above 1e6 in size or is not a number.

**Method:** The recurrence `ln gamma(z) = ln gamma(z + 1) - ln z` until the size of `z` is at least 10, then Stirling's series.

**More detail:** The [gamma function](https://en.wikipedia.org/wiki/Gamma_function) extends the factorial: `gamma(5) = 4! = 24`. It grows very fast, so the library works with its logarithm. The recurrence moves `z` to the right until it is large. There the [Stirling series](https://en.wikipedia.org/wiki/Stirling%27s_approximation) is accurate. The example test shows that `ln_gamma(5)` equals `ln 24` within 1e-14 in `f64`.

**How it fits:** [coefficients](#coefficients) and [low_ringing_offset](#low_ringing_offset) call it for every transform.

**Sources:** The algorithm is described in `wiki-stirling` (Wikipedia contributors 2026); not read; incomplete: no read source for the Stirling series coefficients; no derivation. Method: [docs/methods/gamma.md#ln_gamma](../../docs/methods/gamma.md#ln_gamma).

## Coefficients

### coefficients

**In plain words:** Fills a buffer with the numbers that the transform multiplies in. You rarely call it yourself, because [fht](#fht) does it. Call it to inspect the numbers.

**Inputs:** `mu` (order of the Bessel function, finite), `bias` (finite, and `(mu + 1 + bias) / 2` and `(mu + 1 - bias) / 2` must lie in `(0, 1e6]`), `n` (number of grid points, above 0), `dln` (grid step in `ln`, finite and above 0), `offset` (finite) and `out` (a slice of at least `n / 2 + 1` `Complex` items).

**Result:** The first `n / 2 + 1` items of `out`. For `y = 2 pi m / (n dln)`, each item is `2^(bias + i y) gamma((mu + 1 + bias + i y)/2)` divided by `gamma((mu + 1 - bias - i y)/2)`, times `exp(-i y offset)`. Extra items stay unchanged.

**It fails when:** `Error::InvalidInput` names `mu` or `offset` if it is not finite; `bias` if either gamma real part is outside `(0, 1e6]`; `n` if it is zero; or `dln` if it is not finite and positive or a gamma imaginary part exceeds 1e6. `Error::Length` names `out` if it has fewer than `n / 2 + 1` items. `Error::Overflow` means a coefficient does not fit in the type.

**Method:** The gamma ratio uses `ln_gamma` in `f64`, then the result rounds to the output type.

**More detail:** The Hankel transform on a log grid is a [convolution](https://en.wikipedia.org/wiki/Convolution). A convolution becomes a simple product after an [FFT](https://en.wikipedia.org/wiki/Fast_Fourier_transform). These coefficients are that product factor, one for each frequency. The size of each coefficient comes from the gamma functions of the kernel. The phase includes the offset, which shifts the output grid. Only half of the frequencies are stored, because the input is real.

**How it fits:** [fht](#fht) and [ifht](#ifht) call it. [low_ringing_offset](#low_ringing_offset) picks the `offset` for it. It uses [ln_gamma](#ln_gamma).

**Sources:** The formula is published in `talman1978` (Talman 1978); not read; the formula is published in `hamilton2000` (Hamilton 2000); not read; see also `wiki-convolution` (Wikipedia contributors 2026); not read; incomplete: Talman 1978 and Hamilton 2000 not read (read: none); no derivation. Method: [docs/methods/coefficient.md#coefficients](../../docs/methods/coefficient.md#coefficients).

### low_ringing_offset

**In plain words:** Finds the best offset between the two grids. With it the transform has little ringing at the grid ends.

**Inputs:** `mu` (order, finite), `bias` (same rule as in [coefficients](#coefficients)), `dln` (grid step, finite and above 0, and `pi / (2 dln)` at most 1e6) and `initial` (the offset you would like; it and `initial / dln` must be finite).

**Result:** An offset within `dln / 2` of `initial`, apart from rounding. At `y = pi / dln` the phase of the coefficient minus `y offset` is an integer multiple of pi. An exact tie uses an even multiple of `dln`.

**It fails when:** `Error::InvalidInput` names `mu` if it is not finite; `bias` if either gamma real part is outside `(0, 1e6]`; `dln` if it is not finite and positive or `pi / (2 dln)` exceeds 1e6; or `initial` if it or `initial / dln` is not finite. `Error::Overflow` means the result does not fit in the type.

**Method:** It finds the phase at the highest frequency from `ln_gamma` and picks the nearest valid offset.

**More detail:** The valid offsets are spaced by `dln`. At each of them, the last coefficient (the [Nyquist](https://en.wikipedia.org/wiki/Nyquist_frequency) one) is real. This lowers the [ringing](https://en.wikipedia.org/wiki/Ringing_(signal)), the unwanted wiggles in the result. The example test with `mu = 0`, `bias = 0` and `dln = 0.25` gives an offset of size at most 0.125, and the imaginary part of the last coefficient is below 1e-13.

**How it fits:** Pass the result as `offset` to [fht](#fht), [coefficients](#coefficients) and [reciprocal_center](#reciprocal_center). It uses [ln_gamma](#ln_gamma).

**Sources:** The formula is published in `talman1978` (Talman 1978); not read; the formula is published in `hamilton2000` (Hamilton 2000); not read; incomplete: Talman 1978 and Hamilton 2000 not read (read: none); no derivation. Method: [docs/methods/coefficient.md#low_ringing_offset](../../docs/methods/coefficient.md#low_ringing_offset).

## Grids

### log_grid

**In plain words:** Makes a logarithmic grid: points whose neighbours have a constant ratio. Use it for the input points `r` of a transform.

**Inputs:** `center` (the middle point, finite and above 0), `dln` (the step in `ln`, finite and above 0) and `out` (a slice that the function fills; it must not be empty).

**Result:** Point `j` is `center * exp((j - (n - 1) / 2) * dln)` with `n = out.len()`. The neighbours have the ratio `exp(dln)`. For an odd `n`, the middle point is `center`.

**It fails when:** `Error::InvalidInput` names `center` or `dln` if it is not finite and positive. `Error::Length` names `out` if it is empty. `Error::Overflow` reports a point that is not finite and positive in the type. An error leaves `out` unchanged.

**Method:** Each point is computed in `f64` and rounded once to the output type.

**More detail:** On a [logarithmic scale](https://en.wikipedia.org/wiki/Logarithmic_scale) the points are equally spaced in `ln r`. The grid is a [geometric progression](https://en.wikipedia.org/wiki/Geometric_progression). This lets the transform use an FFT. The example test shows that `log_grid(2.0, 0.5, ...)` for three points has the middle point 2 and a ratio `exp(0.5)` between neighbours.

**How it fits:** Use the grid as `r` for [fht](#fht). The partner grid has the centre from [reciprocal_center](#reciprocal_center).

**Sources:** A definition; see the method page. Method: [docs/methods/grid.md#log_grid](../../docs/methods/grid.md#log_grid).

### reciprocal_center

**In plain words:** Gives the centre of the partner grid `k` when you know the centre of the grid `r`. Use it after [log_grid](#log_grid).

**Inputs:** `center` (finite and above 0) and `offset` (finite).

**Result:** The centre `exp(offset) / center`. The product of the two centres is `exp(offset)`.

**It fails when:** `Error::InvalidInput` names `center` if it is not finite and positive, and `offset` if it is not finite. `Error::Overflow` reports a result that is not finite and positive in the type.

**Method:** One evaluation in `f64`, rounded once to the output type.

**More detail:** The transform keeps the relation `k_c r_c = exp(offset)` between the two grids. The step `dln` is the same on both. So you make the second grid with [log_grid](#log_grid), the same `dln` and this centre. The example test gives `0.5` for `center = 2` and `offset = 0`.

**How it fits:** The `offset` can come from [low_ringing_offset](#low_ringing_offset). The result is the `center` of a second call to [log_grid](#log_grid).

**Sources:** A definition; see the method page. Method: [docs/methods/grid.md#reciprocal_center](../../docs/methods/grid.md#reciprocal_center).

## Hankel transform on a log grid

### fht_scratch_len

**In plain words:** Tells you how big the work buffer of [fht](#fht) must be. Call it before you reserve the buffer.

**Inputs:** `n` (the number of samples).

**Result:** The number of `Complex` items. For a power of two it is `n + n / 2 + 1`. Other lengths also need twice the smallest power of two that is at least `2 n - 1`. It returns `None` for zero or if the size calculation overflows.

**It fails when:** It does not fail. `None` means a zero length or an overflow.

**Method:** Integer arithmetic with checked addition and multiplication.

**More detail:** The extra space is for [Bluestein convolution](https://en.wikipedia.org/wiki/Chirp_Z-transform), the method that the private FFT uses for lengths that are not a power of two. The example test shows that `fht_scratch_len(8)` is `Some(13)` and `fht_scratch_len(0)` is `None`. For `n = 3` the value is 21.

**How it fits:** The buffer goes to [fht](#fht), [ifht](#ifht) and [spherical_bessel](#spherical_bessel). The `_u` functions need [fht_u_scratch_len](#fht_u_scratch_len) and the Mellin functions need [mellin_scratch_len](#mellin_scratch_len).

**Sources:** A definition; see the method page. Method: [docs/methods/transform.md#fht_scratch_len](../../docs/methods/transform.md#fht_scratch_len).

### fht

**In plain words:** Computes the Hankel transform of a list of values on a logarithmic grid, for all `k` at once. Use it when you have many samples of a smooth function.

**Inputs:** `a` (the samples `a(r)`; nonempty and finite), `mu` (order, finite), `dln` (grid step, finite and above 0), `offset` (finite), `bias` (finite), `out` (at least `a.len()` items) and `scratch` (at least [fht_scratch_len](#fht_scratch_len) items). The parameters must satisfy the rules of [coefficients](#coefficients).

**Result:** `A(k) = k integral a(r) J_mu(k r) dr`, the convention of `scipy.fft.fht`. The centres obey `k_c r_c = exp(offset)` and both grids have the step `dln`. The bias weights are part of the transform: the input uses `exp(-bias x)` and the output uses `exp(-bias (x + offset))`, with `x = (j - (n - 1) / 2) dln`. For an even `n` only the real part of the Nyquist coefficient is used. Extra items of `out` and `scratch` stay unchanged.

**It fails when:** `Error::InvalidInput` names an invalid argument, including `bias` if a weight is not finite. `Error::Length` names `out` or `scratch` if too short. `Error::Overflow` reports a size, coefficient or arithmetic result that does not fit. An error leaves `out` unchanged.

**Method:** The FFTLog method: weight, FFT, multiply by [coefficients](#coefficients), inverse FFT, weight again.

**More detail:** The kernel is a [Bessel function](https://en.wikipedia.org/wiki/Bessel_function) `J_mu`. On a log grid, the integral is a [convolution](https://en.wikipedia.org/wiki/Convolution), so one [FFT](https://en.wikipedia.org/wiki/Fast_Fourier_transform) does the work in `O(n log n)` time. On the 256-point Gaussian test pairs at offset zero, for `0.1 < k < 5`, the largest absolute errors for orders 0 and 1 are below `1.51e-6` and `3.1e-10` in `f64`, and below `1.50e-6` and `7.4e-8` in `f32`. The example test shows that the transform of a list of ones with `mu = 0`, `dln = 0.25` and `n = 8` gives ones within 1e-14.

**How it fits:** Make the grids with [log_grid](#log_grid) and [reciprocal_center](#reciprocal_center). Pick the offset with [low_ringing_offset](#low_ringing_offset). Undo it with [ifht](#ifht). For one `k`, use [hankel_ogata](#hankel_ogata). For an uncertainty, use [fht_u](#fht_u).

**Sources:** The algorithm is described in `talman1978` (Talman 1978); not read; the algorithm is described in `hamilton2000` (Hamilton 2000); not read; the constants are published in `scipy-fht` (scipy developers 2026); not read; see also `wiki-chirp-z` (Wikipedia contributors 2026); not read; incomplete: Talman 1978 and Hamilton 2000 not read (read: none); no derivation. Method: [docs/methods/transform.md#fht](../../docs/methods/transform.md#fht).

### ifht

**In plain words:** Undoes [fht](#fht): it goes from the transformed values back to the original samples.

**Inputs:** The same as [fht](#fht). `a` now holds the transformed values.

**Result:** The inverse of `fht` with the same grid and bias parameters. Extra items of `out` and `scratch` stay unchanged.

**It fails when:** The rules of [fht](#fht) apply. A zero coefficient gives `Error::InvalidInput` that names `offset`. An error leaves `out` unchanged.

**Method:** It reverses the bias weights, divides by the Fourier coefficients and applies the inverse Fourier normalisation.

**More detail:** The forward step multiplies each frequency by a coefficient. The inverse step divides by it, so a coefficient of zero cannot work. The example test sends `[1, 2, 3]` through `fht` and `ifht` with `mu = 0.5` and `dln = 0.25`. The result matches the input within 1e-12.

**How it fits:** It takes the output of [fht](#fht) and returns its input. [ifht_u](#ifht_u) adds an uncertainty.

**Sources:** The algorithm is described in `talman1978` (Talman 1978); not read; the algorithm is described in `hamilton2000` (Hamilton 2000); not read; incomplete: Talman 1978 and Hamilton 2000 not read (read: none); no derivation. Method: [docs/methods/transform.md#ifht](../../docs/methods/transform.md#ifht).

## Spherical Bessel transform

### spherical_bessel

**In plain words:** Computes a Hankel-type transform with a spherical kernel on a log grid. Use it for problems with spherical symmetry in three dimensions.

**Inputs:** The same as [fht](#fht), but `l` replaces `mu`. `l` is the order of the spherical Bessel function.

**Result:** `A(k) = k integral a(r) j_l(k r) dr`. The grid is `r_j = exp(x_j)` and `k_j = exp(x_j + offset)`, with `x_j = (j - (n - 1) / 2) dln`. For `a(r) = r^(l+2) exp(-r^2 / 2)` the exact result is `sqrt(pi / 2) k^(l+1) exp(-k^2 / 2)`.

**It fails when:** The rules of [fht](#fht) apply, with `l + 1/2` as the order `mu`.

**Method:** The relation `j_l(x) = sqrt(pi / (2 x)) J_(l+1/2)(x)`: the transform [fht](#fht) with the weights `r^(-1/2)` on the input and `sqrt(pi / 2) k^(-1/2)` on the output.

**More detail:** A [spherical Bessel function](https://en.wikipedia.org/wiki/Bessel_function) is an ordinary Bessel function of half-integer order, times a power. So the library reuses the same engine and changes the order and the weights. The example test with a list of ones gives finite output.

**How it fits:** It is the spherical sibling of [fht](#fht). Undo it with [ispherical_bessel](#ispherical_bessel). [spherical_bessel_u](#spherical_bessel_u) adds an uncertainty.

**Sources:** See also `talman1978` (Talman 1978); not read; derived in the method page from stated starting equations. Method: [docs/methods/spherical.md#spherical_bessel](../../docs/methods/spherical.md#spherical_bessel).

### ispherical_bessel

**In plain words:** Undoes [spherical_bessel](#spherical_bessel).

**Inputs:** The same as [spherical_bessel](#spherical_bessel).

**Result:** The inverse transform with the same grid and bias.

**It fails when:** The rules of [ifht](#ifht) apply, with `l + 1/2` as the order `mu`.

**Method:** The inverse of the relation `j_l(x) = sqrt(pi / (2 x)) J_(l+1/2)(x)` with [ifht](#ifht).

**More detail:** It gives back the input of [spherical_bessel](#spherical_bessel). The example test sends `[1, 2, 3]` forward and back with `l = 1` and gets the input within 1e-12.

**How it fits:** It pairs with [spherical_bessel](#spherical_bessel), as [ifht](#ifht) pairs with [fht](#fht). [ispherical_bessel_u](#ispherical_bessel_u) adds an uncertainty.

**Sources:** See also `talman1978` (Talman 1978); not read; derived in the method page from stated starting equations. Method: [docs/methods/spherical.md#ispherical_bessel](../../docs/methods/spherical.md#ispherical_bessel).

## Mellin transform

### mellin_scratch_len

**In plain words:** Tells you how big the work buffer of the Mellin functions must be.

**Inputs:** `n` (the number of samples).

**Result:** `n` plus the work length of the private FFT. It returns `None` for zero or on overflow.

**It fails when:** It does not fail. `None` means a zero length or an overflow.

**Method:** Checked integer addition.

**More detail:** For `n = 8` the value is 8, because a power of two needs no extra work space. The example test also shows that `n = 0` gives `None`.

**How it fits:** The buffer goes to [mellin](#mellin), [inverse_mellin](#inverse_mellin) and [mellin_u](#mellin_u). The Hankel functions use [fht_scratch_len](#fht_scratch_len).

**Sources:** A definition; see the method page. Method: [docs/methods/mellin.md#mellin_scratch_len](../../docs/methods/mellin.md#mellin_scratch_len).

### mellin

**In plain words:** Computes the Mellin transform of samples on a log grid, on a line `c + i t` in the complex plane.

**Inputs:** `a` (samples; nonempty and finite), `dln` (finite and above 0), `c` (finite), `out` (at least `a.len()` `Complex` items) and `scratch` (at least [mellin_scratch_len](#mellin_scratch_len) items).

**Result:** `M(c + i t) = integral a(x) x^(c - 1) dx` for `x = exp(u)`. This is the sum `dln sum_j a_j exp(c u_j) exp(i t_m u_j)` with `u_j = (j - (n - 1) / 2) dln` and `t_m = 2 pi m / (n dln)`. The output is in Fourier order: for `m > n / 2` the index is `m - n`, so `t_m` is negative. For real `a` the value is the conjugate of the value at index `n - m`.

**It fails when:** `a` must be nonempty and finite, `dln` finite and positive, `c` finite. `Error::Length` names `out` or `scratch` if too short. `Error::Overflow` reports a weight `exp(c u)` or a result that does not fit. An error can leave `out` changed.

**Method:** A weighted sum on the log grid, done with one FFT.

**More detail:** The [Mellin transform](https://en.wikipedia.org/wiki/Mellin_transform) is a [Fourier transform](https://en.wikipedia.org/wiki/Fourier_transform) in the variable `ln x`. For a smooth `a` that decays at both ends, the sum is more accurate than the [trapezoidal rule](https://en.wikipedia.org/wiki/Trapezoidal_rule) suggests. The example test with `[1, 2, 3, 4]`, `dln = 0.5` and `c = 0` gives `out[0].re = 5`, which is `dln` times the sum of the samples.

**How it fits:** Undo it with [inverse_mellin](#inverse_mellin). Get the buffer size from [mellin_scratch_len](#mellin_scratch_len). For uncertainties, use [mellin_u](#mellin_u).

**Sources:** Derived in the method page from stated starting equations. Method: [docs/methods/mellin.md#mellin](../../docs/methods/mellin.md#mellin).

### inverse_mellin

**In plain words:** Undoes [mellin](#mellin): it goes from the transform values back to the samples.

**Inputs:** `m` (the values in the order of the output of `mellin`; nonempty and finite), `dln`, `c`, `out` (at least `m.len()` items) and `scratch` (at least [mellin_scratch_len](#mellin_scratch_len) items).

**Result:** The real part of the inverse. For a real function the input is conjugate symmetric, so the imaginary part is rounding error and is dropped.

**It fails when:** The rules of [mellin](#mellin) apply. A non-finite input gives `Error::InvalidInput` that names `m`.

**Method:** Multiply by the phase, run an inverse FFT, scale and remove the weight `exp(c u)`.

**More detail:** It must use the same `dln` and `c` as the forward call. The example test sends `[1, 2, 3]` through both functions with `dln = 0.5` and `c = 0.3` and gets the input within 1e-12.

**How it fits:** It pairs with [mellin](#mellin).

**Sources:** Derived in the method page from stated starting equations. Method: [docs/methods/mellin.md#inverse_mellin](../../docs/methods/mellin.md#inverse_mellin).

## One point: the rule of Ogata

### hankel_ogata

**In plain words:** Computes the Hankel integral for one value of `k`. Use it when `k` is not on a log grid, or when you need one value only.

**Inputs:** `f` (a function of `x` that returns finite values for `x > 0`; it runs in `f64`), `nu` (order, a non-negative integer), `k` (finite and above 0), `n` (the number of terms, at least 1) and `h` (the step, finite and above 0).

**Result:** A pair `(value, error)`. The value approximates `integral_0^inf f(x) J_nu(k x) x dx`. The error is the absolute difference between the sum of `n` terms and the sum of the first `n / 2` terms. It is an estimate, not a bound.

**It fails when:** `Error::InvalidInput` names `nu` (negative or above 1000), `k` (not finite and positive), `n` (zero) or `h` (not finite and positive), or `f` if it returns a value that is not finite. `Error::Overflow` reports a result that does not fit.

**Method:** The double-exponential rule of Ogata (2005), with `psi(t) = t tanh((pi / 2) sinh t)` and the zeros of `J_nu`.

**More detail:** The rule uses the zeros of the Bessel function `J_nu` and a [double-exponential](https://en.wikipedia.org/wiki/Tanh-sinh_quadrature) change of variable `psi`. Together they make the sum of an oscillating integrand converge fast as `h` gets smaller. Typical values are `h = 0.005` and `n` between 1000 and 3000. Halve `h` until the value is stable. In the note on the two methods the measured error for `exp(-x^2/2)` at `h = 0.005` and `n = 2000` is 2.2e-7. In the example test, `f = exp(-x^2 / 2)`, `nu = 0`, `k = 1` gives `exp(-1/2)` within 1e-6.

**How it fits:** It is the single-point alternative to [fht](#fht). See [the spectral methods note](../spectral-methods.md) for the measured errors.

**Sources:** The formula is published in `ogata2005` (Ogata 2005); not read; see also `wiki-tanh-sinh` (Wikipedia contributors 2026); not read; incomplete: Ogata 2005 not read (read: none); no derivation. Method: [docs/methods/ogata.md#hankel_ogata](../../docs/methods/ogata.md#hankel_ogata).

## Uncertainty of the outputs

### fht_u_scratch_len

**In plain words:** Tells you how big the work buffer of the `_u` transforms must be.

**Inputs:** `n` (the number of samples).

**Result:** `2 n` plus the work length of the private FFT. It is never less than [fht_scratch_len](#fht_scratch_len). It returns `None` for zero or on overflow.

**It fails when:** It does not fail. `None` means a zero length or an overflow.

**Method:** Checked integer arithmetic.

**More detail:** The extra space holds the circular convolution of the squared kernel. For `n = 8` the value is 16.

**How it fits:** Use it with [fht_u](#fht_u), [ifht_u](#ifht_u), [spherical_bessel_u](#spherical_bessel_u) and [ispherical_bessel_u](#ispherical_bessel_u). [mellin_u](#mellin_u) takes [mellin_scratch_len](#mellin_scratch_len).

**Sources:** A definition; see the method page. Method: [docs/methods/uncertainty.md#fht_u_scratch_len](../../docs/methods/uncertainty.md#fht_u_scratch_len).

### fht_u

**In plain words:** Computes [fht](#fht) and also the standard uncertainty of each output. Use it when your samples have error bars.

**Inputs:** `a` (samples), `std_dev` (one value for all samples, or one for each; finite and not negative; in the unit of the sample), `parameters` (`[mu, dln, offset, bias]`), `out`, `out_std` (each at least `a.len()` items) and `scratch` (at least [fht_u_scratch_len](#fht_u_scratch_len) items).

**Result:** `out` has the same bits as the output of [fht](#fht). `out_std[k]` is the exact standard uncertainty, from `var(y_k) = sum_j (A_kj std_dev_j)^2`, where `A` is the matrix of the transform. A `std_dev` of zeros gives zeros. The errors of the samples are independent.

**It fails when:** The rules of [fht](#fht) apply. A `std_dev` that is negative or not finite gives `Error::InvalidInput` that names `std_dev`; one of the wrong length gives `Error::Length` that names `std_dev`. `Error::Length` names `out_std` if shorter than `a`. An invalid input leaves `out` and `out_std` unchanged.

**Method:** One circular convolution of the squared kernel with the squared input uncertainty.

**More detail:** The transform is linear, so [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) is exact for independent errors, not only to first order. The kernel depends only on the difference of grid positions, so one [convolution](https://en.wikipedia.org/wiki/Convolution) gives every output. The example test with eight ones and `std_dev = 0.1` gives positive `out_std` values.

**How it fits:** It adds an uncertainty to [fht](#fht). The inverse version is [ifht_u](#ifht_u). The spherical versions are [spherical_bessel_u](#spherical_bessel_u) and [ispherical_bessel_u](#ispherical_bessel_u).

**Sources:** See also `wiki-uncertainty` (Wikipedia contributors 2026); not read; incomplete: squared-kernel step not derived; depends on fht, a gap. Method: [docs/methods/uncertainty.md#fht_u](../../docs/methods/uncertainty.md#fht_u).

### ifht_u

**In plain words:** Computes [ifht](#ifht) and also the standard uncertainty of each output.

**Inputs:** The same as [fht_u](#fht_u).

**Result:** The inverse transform and the uncertainty of each output, with the rules of `fht_u`.

**It fails when:** The rules of [ifht](#ifht) and [fht_u](#fht_u) apply.

**Method:** The same exact variance sum as `fht_u`, for the inverse matrix.

**More detail:** The example test with four ones, `std_dev = 0.1` and parameters `[0.5, 0.25, 0.0, 0.0]` gives positive `out_std` values.

**How it fits:** It pairs with [fht_u](#fht_u), as [ifht](#ifht) pairs with [fht](#fht).

**Sources:** See also `wiki-uncertainty` (Wikipedia contributors 2026); not read; incomplete: squared-kernel step not derived; depends on ifht, a gap. Method: [docs/methods/uncertainty.md#ifht_u](../../docs/methods/uncertainty.md#ifht_u).

### spherical_bessel_u

**In plain words:** Computes [spherical_bessel](#spherical_bessel) and also the standard uncertainty of each output.

**Inputs:** The same as [fht_u](#fht_u), but `parameters` is `[l, dln, offset, bias]`.

**Result:** The transform and the uncertainty of each output.

**It fails when:** The rules of [spherical_bessel](#spherical_bessel) and [fht_u](#fht_u) apply.

**Method:** The exact variance sum of `fht_u` with the spherical weights.

**More detail:** The example test uses `l = 1`, `dln = 0.25` and four ones with `std_dev = 0.1`. The `out_std` values are positive.

**How it fits:** It is the spherical sibling of [fht_u](#fht_u). The inverse version is [ispherical_bessel_u](#ispherical_bessel_u).

**Sources:** See also `wiki-uncertainty` (Wikipedia contributors 2026); not read; incomplete: squared-kernel step not derived; depends on fht, a gap. Method: [docs/methods/uncertainty.md#spherical_bessel_u](../../docs/methods/uncertainty.md#spherical_bessel_u).

### ispherical_bessel_u

**In plain words:** Computes [ispherical_bessel](#ispherical_bessel) and also the standard uncertainty of each output.

**Inputs:** The same as [spherical_bessel_u](#spherical_bessel_u).

**Result:** The inverse transform and the uncertainty of each output.

**It fails when:** The rules of [ispherical_bessel](#ispherical_bessel) and [fht_u](#fht_u) apply.

**Method:** The rules of `spherical_bessel_u`, for the inverse transform.

**More detail:** The example test uses the same inputs as for `spherical_bessel_u` and gets positive `out_std` values.

**How it fits:** It pairs with [spherical_bessel_u](#spherical_bessel_u).

**Sources:** See also `wiki-uncertainty` (Wikipedia contributors 2026); not read; incomplete: squared-kernel step not derived; depends on ifht, a gap. Method: [docs/methods/uncertainty.md#ispherical_bessel_u](../../docs/methods/uncertainty.md#ispherical_bessel_u).

### mellin_u

**In plain words:** Computes [mellin](#mellin) and also the variances of each complex output.

**Inputs:** `a` (samples), `std_dev` (one value for all samples or one for each; finite and not negative), `dln`, `c`, `out` (`Complex` items), `out_var` (at least `a.len()` items of three numbers) and `scratch` (at least [mellin_scratch_len](#mellin_scratch_len) items).

**Result:** `out` has the same bits as the output of [mellin](#mellin). `out_var[m]` is `[var(Re y), var(Im y), cov(Re y, Im y)]` for `out[m]`. The samples are real and independent.

**It fails when:** The rules of [mellin](#mellin) apply. A `std_dev` that is negative or not finite gives `Error::InvalidInput` that names `std_dev`; one of the wrong length gives `Error::Length` that names `std_dev`. `Error::Length` names `out_var` if shorter than `a`.

**Method:** With `phi = t_m u_j`, `var(Re y) = dln^2 sum_j (g_j s_j)^2 cos^2 phi`, and so on. Here `s_j` is the uncertainty of sample `j` and `g_j = exp(c u_j)` is its weight.

**More detail:** The real part and the imaginary part of a complex output share some error, so the result has three numbers: two [variances](https://en.wikipedia.org/wiki/Variance) and one [covariance](https://en.wikipedia.org/wiki/Covariance). The squares form a transform at twice the frequency, so one FFT gives all outputs. The example test with four ones, `dln = 0.5` and `std_dev = 0.1` gives `var(Re y)` of `4 * 0.01 * 0.25` at `m = 0`.

**How it fits:** It adds an uncertainty to [mellin](#mellin). Pass its output to [amplitude_phase_std](#amplitude_phase_std) to get an uncertainty of amplitude and phase.

**Sources:** See also `wiki-uncertainty` (Wikipedia contributors 2026); not read; derived in the method page from stated starting equations. Method: [docs/methods/uncertainty.md#mellin_u](../../docs/methods/uncertainty.md#mellin_u).

### amplitude_phase_std

**In plain words:** Turns the variances of a complex output into the uncertainty of its size (amplitude) and of its angle (phase).

**Inputs:** `re` and `im` (the output `re + i im`), `var_re` and `var_im` (the variances; not negative) and `cov` (the covariance). All must be finite.

**Result:** A pair `(amplitude_std, phase_std)`, to first order. The phase uncertainty is in radians.

**It fails when:** `Error::InvalidInput` names `y` if the output is zero within its uncertainty, that is `re^2 + im^2 <= var_re + var_im`, or if an input is not finite or a variance is negative.

**Method:** First-order propagation of uncertainty from `(re, im)` to amplitude and phase.

**More detail:** The [phase](https://en.wikipedia.org/wiki/Argument_(complex_analysis)) of a number near zero has no meaning, because a small error can turn it by any angle. So the function gives an error there. The example test with `3 + 4i`, both variances 0.01 and covariance 0 gives an amplitude uncertainty of 0.1 and a phase uncertainty of 0.02.

**How it fits:** Feed it the `out` and `out_var[m]` of [mellin_u](#mellin_u).

**Sources:** See also `wiki-uncertainty` (Wikipedia contributors 2026); not read; derived in the method page from stated starting equations. Method: [docs/methods/uncertainty.md#amplitude_phase_std](../../docs/methods/uncertainty.md#amplitude_phase_std).

## Number types

Each function `name` takes `f64` numbers. Other forms take other numbers:

- `name_f32` takes `f32` numbers. It rounds the result one time to `f32`.
- `name_u` takes measured numbers, each with its variance, and gives an uncertainty for the result.
- `name_ratio` takes integers and exact ratios. The ratio result is exact when the input ratios are exact: `(3, 2)` is `3/2`, with no rounding before the function runs. An integer of 64 bits that `f64` cannot hold is an error; it is refused, not rounded. `docs/number-forms.tsv` has the list of which forms each function has.

Examples, with their output:

```rust
// f64: the centre of the partner grid for centre 2.0
let k = reciprocal_center(2.0_f64, 0.0)?; // 0.5

// f32: the same function with f32 numbers, rounded once to f32
let k = reciprocal_center(2.0_f32, 0.0_f32)?; // 0.5

// ratio: the centre 3/2 as an exact ratio, the result is rounded once to f64
let k = reciprocal_center_ratio((3_i64, 2_i64), 0_i64)?; // 0.6666666666666666

// uncertainty: real and imaginary parts 3.0 and 4.0 with variances 0.01
let (amplitude, phase) = amplitude_phase_std(3.0_f64, 4.0, 0.01, 0.01, 0.0)?; // amplitude 5, phase about 0.927
```

## Language coverage

Each language folder has each function of the C header, except the ones in this table. `tools/check_language_functions.py` checks it in the gate. The same table is in `docs/language-coverage.md`.

| Language | Function | Other name or reason |
|---|---|---|
| wasm | `from_f64` | A JavaScript number is a double, so the conversion is the identity. |
| wasm | `to_f64` | A JavaScript number is a double, so the conversion is the identity. |
| wasm | `atan2` | JavaScript has Math.atan2 built in; the wrapper adds no copy. |
| wasm | `hypot` | JavaScript has Math.hypot built in; the wrapper adds no copy. |
| wasm | `hankel_ogata_nodes` | hankelOgata takes a callback and computes the nodes inside the call. |
| perl | `from_f64` | A Perl number is a double, so the conversion is the identity. |
| perl | `to_f64` | A Perl number is a double, so the conversion is the identity. |
| perl | `is_finite` | Perl has no single call here; a user tests a number with the core operators. |
| perl | `atan2` | Perl has atan2 built in; the dist adds no copy. |
| perl | `hypot` | POSIX::hypot is in the Perl core; the dist adds no copy. |
| ada | `hankel_ogata_nodes` | The generic procedure Hankel_Ogata takes the function as a generic parameter and computes the nodes inside. |
| excel | `from_f64` | A worksheet number is a double, so the conversion is the identity. |
| excel | `to_f64` | A worksheet number is a double, so the conversion is the identity. |
| excel | `atan2` | The worksheet has ATAN2 built in; the add-in adds no copy. |
| excel | `hypot` | The worksheet has SQRT and SUMSQ built in; the add-in adds no copy. |
| excel | `hankel_ogata_nodes` | The Ogata functions have no Excel form (a callback cannot be a cell); see docs/excel.md. |
| excel | `hankel_ogata` | The function takes a callback and has no Excel form; see docs/excel.md. |
| excel-xll | `from_f64` | A worksheet number is a double, so the conversion is the identity. |
| excel-xll | `to_f64` | A worksheet number is a double, so the conversion is the identity. |
| excel-xll | `is_finite` | A worksheet cell holds no infinity or NaN; Excel gives an error value instead. |
| excel-xll | `atan2` | The worksheet has ATAN2 built in; the XLL adds no copy. |
| excel-xll | `hypot` | The worksheet has SQRT and SUMSQ built in; the XLL adds no copy. |
| excel-xll | `hankel_ogata_nodes` | The Ogata functions have no XLL form (a callback cannot be a cell); see docs/excel-xll.md. |
| excel-xll | `hankel_ogata` | The function takes a callback and has no XLL form; see docs/excel-xll.md. |
| cobol | `ln_gamma` | It takes a complex number by value as a C struct; COBOL cannot pass a struct by value. |
| wasm | `ln` | JavaScript has Math.log built in; the wrapper adds no copy. |
| perl | `ln` | Perl has log built in; the dist adds no copy. |
| excel | `ln` | The worksheet has LN built in; the add-in adds no copy. |
| excel-xll | `ln` | The worksheet has LN built in; the XLL adds no copy. |

## Release notes

Version 0.1.0: first version. See the [changelog](https://github.com/ricemath/ricemath-fftlog/blob/main/CHANGELOG.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fftlog/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fftlog/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
