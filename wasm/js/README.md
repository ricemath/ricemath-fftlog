# @ricemath/fftlog

**Languages:** [Rust](https://github.com/ricemath/ricemath-fftlog/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fftlog/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fftlog/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fftlog/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fftlog/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fftlog/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fftlog/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fftlog/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fftlog/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fftlog/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fftlog/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fftlog/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fftlog/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-fftlog/blob/main/blood/README.md)

Fast Hankel transform on a logarithmic grid (FFTLog) for JavaScript and TypeScript.
The code is Rust, built to WebAssembly. It runs in web pages and in Node.
Plain functions use `f64`. Results have the same bits on every platform.

If the registry does not have this version, build the package from the repository.

## Install

Build the `.wasm` file and put it next to `index.js`:

```sh
cargo build --release --target wasm32-unknown-unknown -p ricemath-fftlog-wasm
cp target/wasm32-unknown-unknown/release/ricemath_fftlog_wasm.wasm wasm/js/ricemath_fftlog.wasm
```

Then use `wasm/js/` as the package folder (`npm install ./wasm/js`).
It is an ES module with types in `index.d.ts`.

## Example

```js
import { init, lnGamma, logGrid, fht, FftlogError } from '@ricemath/fftlog';

await init(); // once, before any other call
console.log(lnGamma(5, 0));
console.log(logGrid(1, 0.25, 4));
console.log(fht(new Float64Array(8).fill(1), 0, 0.25, 0, 0));
try {
  logGrid(-1, 0.25, 4);
} catch (e) {
  if (e instanceof FftlogError) console.log(e.kind, e.argument, e.reason);
}
```

Output:

```text
[ 3.178053830347947, 0 ]
Float64Array(4) [
  0.6872892787909721,
  0.8824969025845955,
  1.1331484530668263,
  1.4549914146182013
]
Float64Array(8) [
  1, 1, 1, 1,
  1, 1, 1, 1
]
invalid-input center must be finite and positive
```

In a web page, `init()` loads `ricemath_fftlog.wasm` with `fetch`, from the folder of `index.js`.
You can pass bytes, a `WebAssembly.Module`, a `Response` or a URL instead.

## Errors

A function that rejects its input throws `FftlogError`. It has three fields:

- `kind`: `invalid-input`, `length`, `overflow`, `null` or `internal`.
- `argument`: the name of the argument, as in this page.
- `reason`: the rule that the argument breaks.

`message` is `argument: reason`. The module frees its memory after each call, also after an error.
Call `init()` first: any other call before it throws kind `internal`.

## Values

Numbers are JavaScript `number`. Lists are `number[]` or typed arrays on input, and `Float64Array` on output.
A count that can be above 2^53 is a `bigint` (`fhtScratchLen` returns one). A count argument takes `number` or `bigint` and must fit in 32 bits.

## Number types

Use the plain name for `number` inputs and f64 results.
Add `F32` to round each real input with `Math.fround` and round the result to
single precision. Lists give a `Float32Array`. Complex pairs stay pairs of
numbers. The wrapper uses the existing f64 binding and its buffers. It adds no
allocation to the Rust library. Counts keep their usual type. The caller's
input lists stay unchanged. A finite input or result outside the f32 range
throws `FftlogError`.

Add `Ratio` for integer and ratio inputs. Each real argument takes a `bigint`
or `{num, den}` with bigint parts. You can mix these types. Each part must fit
in a signed 64-bit integer. A zero denominator is an error. A bigint which f64
cannot hold exactly is an error, including `9007199254740993n` (`2^53 + 1`).
Fractions are rounded once to f64. The shared table currently has only rounded
ratio results, so these functions return numbers or pairs of numbers.
No function in this package currently returns an exact ratio.

```js
import {init, reciprocalCenter, reciprocalCenterF32,
  reciprocalCenterRatio} from '@ricemath/fftlog';
await init();
console.log(reciprocalCenter(2, 0));                // 0.5
console.log(reciprocalCenterF32(3, 0));             // 0.3333333432674408
console.log(reciprocalCenterRatio(2n, 0n));         // 0.5
console.log(reciprocalCenterRatio({num: 3n, den: 2n}, 0n)); // 0.6666666666666666
```

The shared [number-form table](../../docs/number-forms.tsv) controls the forms.
A `-` means that the form is absent. Ratio and integer forms are absent for
`lnGamma` (complex input), and for `coefficients`, `logGrid`, `fht`, `ifht`,
`sphericalBessel`, `isphericalBessel`, `mellin` and `inverseMellin` (the shared
table has no ratio form for their output buffers).
The batch functions in the table have no JavaScript binding.
Scratch-size functions have no real input and have no number forms.
`complexNew`, `hankelOgata`, the uncertainty overloads and `U` helpers have no
separate forms in the shared table. They keep their present types.
All F32 forms enabled by the table are available, including list inputs.

## Functions

- `init(source?)`: load the module. Returns a promise.
- `complexNew(re, im)`: returns `[re, im]`.
- `lnGamma(re, im)`: natural log of the complex gamma function, `[re, im]`.
- `reciprocalCenter(center, offset)`: the center of the partner grid, a number.
- `lowRingingOffset(mu, bias, dln, initial)`: the low-ringing offset, a number.
- `fhtScratchLen(n)`: scratch size for `n` points, a `bigint`. The package keeps its own scratch space.
- `logGrid(center, dln, n)`: `n` points of the logarithmic grid.
- `coefficients(mu, bias, n, dln, offset)`: `n / 2 + 1` complex coefficients as `re, im, re, im, ...`.
- `fht(a, mu, dln, offset, bias)`: forward transform of the values `a`.
- `ifht(a, mu, dln, offset, bias)`: inverse transform, with the same parameters.
- `memoryBytes()`: size of the module memory in bytes.

## Spectral transforms and uncertainty

| Function | Inputs | Result |
|---|---|---|
| `sphericalBessel(a, l, dln, offset, bias, stdDev?)` | Real samples and spherical grid parameters | Real values; with `stdDev`, `{values, stdDev}`. |
| `isphericalBessel(a, l, dln, offset, bias, stdDev?)` | Same parameters | Inverse spherical values, with the same optional result object. |
| `fht(a, mu, dln, offset, bias, stdDev?)` | Real samples and Hankel grid parameters | Real values; with `stdDev`, `{values, stdDev}`. |
| `ifht(a, mu, dln, offset, bias, stdDev?)` | Same parameters | Inverse Hankel values, with the same optional result object. |
| `mellin(a, dln, c, stdDev?)` | Real samples | Interleaved complex values; with `stdDev`, `{values, covariance}`. |
| `inverseMellin(a, dln, c)` | Interleaved complex samples | Real inverse samples. |
| `mellinScratchLen(n)` | Positive sample count | Complex scratch item count as a bigint. |
| `fhtUScratchLen(n)` | Positive sample count | Complex scratch item count for real uncertainty transforms, as a bigint. |
| `amplitudePhaseStd(re, im, varRe, varIm, cov)` | Complex value and covariance triple | `[amplitudeStd, phaseStd]`. |
| `hankelOgata(f, nu, k, n, h)` | Callable `f(x)` and quadrature parameters | `[integral, truncationErrorEstimate]`. |

The package manages all buffers. Complex values use `re, im` pairs.
`covariance` uses `var_re, var_im, cov_re_im` triples in a flat `Float64Array`.
Use `stdDev` in JavaScript. Error argument names use `std_dev` in all languages.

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

This example prints a value with its standard uncertainty.

```js
import {init, sphericalBessel, mellin, amplitudePhaseStd} from '@ricemath/fftlog';
await init();
const result = sphericalBessel([1, 2, 3, 4], 0, .25, 0, 0, .1);
console.log(result.values[0], '+/-', result.stdDev[0]);
const spectrum = mellin([1, 2, 3, 4], .25, .3, [.1, .1, .1, .1]);
const [amplitudeStd] = amplitudePhaseStd(
  spectrum.values[0], spectrum.values[1], ...spectrum.covariance.slice(0, 3));
console.log(Math.hypot(spectrum.values[0], spectrum.values[1]), '+/-', amplitudeStd);
```

The Node replay checks these transforms, exact variance sums, zero uncertainty,
value bits, input errors and analytic Ogata pairs. Rust tests also compare the
wasm exports with the Rust core for each existing transform fixture input.

## Release notes

Version 0.1.0: first version. See the [changelog](https://github.com/ricemath/ricemath-fftlog/blob/main/CHANGELOG.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fftlog/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fftlog/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
