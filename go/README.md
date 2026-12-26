# Go package fftlog

**Languages:** [Rust](https://github.com/ricemath/ricemath-fftlog/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fftlog/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fftlog/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fftlog/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fftlog/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fftlog/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fftlog/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fftlog/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fftlog/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/pages/under-construction.md#vb)

This package turns function values on a logarithmic grid into values on a partner grid. It uses the Hankel transform and the FFTLog method. It also gives the Mellin transform, the Hankel integral for one value of `k`, the standard uncertainty of each output, and the logarithm of the gamma function of a complex number.

It is a pure Go port of every function of the Rust crate. It uses the Go standard library only. It works with `float32` and `float64`.

## Install

The crate is public as version 0.1.0. Get this package from a tag of the repository.

- Module path: `ricemath.com/fftlog`. Package name: `fftlog`.
- Use Go 1.24 or newer.
- In your `go.mod`, add a `replace` line that points to the `go` folder of your clone:

```text
require ricemath.com/fftlog v0.1.0
replace ricemath.com/fftlog => ../ricemath-fftlog/go
```

## Quick start

The example below finds ln gamma of a complex number. Its output is in the section Example at the end of this page.

```go
z := fftlog.NewComplex(0.25, 0.125)
r, err := fftlog.LnGamma(z)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("ln gamma = %.10g %+.10gi\n", r.Re, r.Im)
```

An input that the Rust code refuses gives an error. See the section Errors.

## Functions

A Go name does not start with the package name. The doc comment of each Go function names the Rust function.

| Go name | Rust name | Use |
| --- | --- | --- |
| `LnGamma` | `ln_gamma` | Logarithm of the gamma function |
| `Coefficients` | `coefficients` | Coefficients of the transform |
| `LowRingingOffset` | `low_ringing_offset` | Offset with little ringing |
| `LogGrid` | `log_grid` | Logarithmic grid |
| `ReciprocalCenter` | `reciprocal_center` | Centre of the partner grid |
| `FhtScratchLen` | `fht_scratch_len` | Work length for `Fht` |
| `Fht`, `Ifht` | `fht`, `ifht` | Hankel transform and its inverse |
| `MellinScratchLen` | `mellin_scratch_len` | Work length for `Mellin` |
| `Mellin`, `InverseMellin` | `mellin`, `inverse_mellin` | Mellin transform and its inverse |
| `HankelOgata` | `hankel_ogata` | Hankel integral for one `k` |
| `SphericalBessel`, `IsphericalBessel` | `spherical_bessel`, `ispherical_bessel` | Spherical Bessel transform and its inverse |
| `FhtUScratchLen` | `fht_u_scratch_len` | Work length for the `U` functions |
| `FhtU`, `IfhtU` | `fht_u`, `ifht_u` | Hankel transform with uncertainty |
| `SphericalBesselU`, `IsphericalBesselU` | `spherical_bessel_u`, `ispherical_bessel_u` | Spherical transform with uncertainty |
| `MellinU` | `mellin_u` | Mellin transform with uncertainty |
| `AmplitudePhaseStd` | `amplitude_phase_std` | Uncertainty of amplitude and phase |

The type `Complex[T]` has the fields `Re` and `Im`. `NewComplex` makes one. The type set `Float` is `float32 | float64`. The error types and sentinels are in the section Errors.

### `LnGamma`

**In plain words:** It gives the logarithm of the gamma function of a complex number.

**Call:** `func LnGamma[T Float](z Complex[T]) (Complex[T], error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `z` | `Complex[T]` | none | The argument | Real part above 0; parts of at most 1e6 in size |

**Result:** ln gamma(z). The imaginary part is the continuous branch.

**Errors:** `*InvalidInputError` named `z`. Cause: `z` is outside the limits. Fix: give a `z` inside the limits.

**Example:** See the section Example.

**Method:** The recurrence ln gamma(z) = ln gamma(z + 1) - ln z until |z| is at least 10, then an asymptotic series.

### `Coefficients`

**In plain words:** It fills the complex coefficients of the transform.

**Call:** `func Coefficients[T Float](mu, bias T, n int, dln, offset T, out []Complex[T]) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | `T` | none | Order of the Bessel kernel | Finite |
| `bias` | `T` | none | Power-law bias | Finite |
| `n` | `int` | points | Number of points | At least 1 |
| `dln` | `T` | natural log | Grid step | Above 0 |
| `offset` | `T` | natural log | Offset between the grids | Finite |
| `out` | `[]Complex[T]` | none | Result | Length `n` |

**Result:** `out` holds the coefficients.

**Errors:** `*InvalidInputError` or `*LengthError`. Fix: obey the limits.

**Example:** Call it with `n = 8` and a slice of 8 values.

**Method:** Gamma-function ratios from `LnGamma`, then a phase for the offset.

### `LowRingingOffset`

**In plain words:** It finds the offset that gives little ringing.

**Call:** `func LowRingingOffset[T Float](mu, bias, dln, initial T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu`, `bias` | `T` | none | Kernel order and bias | Finite |
| `dln` | `T` | natural log | Grid step | Above 0 |
| `initial` | `T` | natural log | Start offset | Finite |

**Result:** The offset.

**Errors:** `*InvalidInputError`. Fix: obey the limits.

**Example:** `off, err := fftlog.LowRingingOffset(0.5, 0.0, 0.1, 0.0)`.

**Method:** A root search for the condition of the low-ringing rule.

### `LogGrid`

**In plain words:** It fills a logarithmic grid.

**Call:** `func LogGrid[T Float](center, dln T, out []T) error`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `center` | `T` | same as grid | Centre point | Above 0 |
| `dln` | `T` | natural log | Step | Above 0 |
| `out` | `[]T` | same as grid | Result | Not empty |

**Result:** `out[i]` is `center * exp((i - (n-1)/2) * dln)`.

**Errors:** `*InvalidInputError`, `*LengthError`.

**Example:** `grid := make([]float64, 8); err := fftlog.LogGrid(1.0, 0.1, grid)`.

**Method:** Direct evaluation of the exponential.

### `ReciprocalCenter`

**In plain words:** It gives the centre of the partner grid.

**Call:** `func ReciprocalCenter[T Float](center, offset T) (T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `center` | `T` | same as grid | Centre of the grid | Above 0 |
| `offset` | `T` | natural log | Offset | Finite |

**Result:** The centre of the partner grid.

**Errors:** `*InvalidInputError`, `*OverflowError`.

**Example:** `c, err := fftlog.ReciprocalCenter(1.0, 0.0)`.

**Method:** `exp(offset) / center`.

### `FhtScratchLen`, `MellinScratchLen`, `FhtUScratchLen`

**In plain words:** They give the length of the `scratch` slice for n points.

**Call:** `func FhtScratchLen(n int) (length int, ok bool)`. The other two have the same form.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `int` | points | Number of points | At least 1 |

**Result:** The length in `Complex` values. `ok` is false when `n` is 0 or the size does not fit in `int`.

**Errors:** None. Read `ok`.

**Example:** `MellinScratchLen(8)` gives `8, true`. See the section Example.

**Method:** The length of the private FFT work area plus the data.

### `Fht` and `Ifht`

**In plain words:** They do the Hankel transform and its inverse on a log grid.

**Call:** `func Fht[T Float](a []T, mu, dln, offset, bias T, out []T, scratch []Complex[T]) error`. `Ifht` has the same form.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `[]T` | any | Samples on the grid | Not empty |
| `mu` | `T` | none | Kernel order | Finite |
| `dln` | `T` | natural log | Step | Above 0 |
| `offset` | `T` | natural log | Offset | Finite |
| `bias` | `T` | none | Bias | Finite |
| `out` | `[]T` | any | Result | Same length as `a` |
| `scratch` | `[]Complex[T]` | none | Work | At least `FhtScratchLen(len(a))` |

**Result:** `out` holds the transform.

**Errors:** `*InvalidInputError`, `*LengthError`, `*OverflowError`.

**Example:** Make a grid with `LogGrid`, fill `a`, and call `Fht`.

**Method:** FFTLog: a convolution on the log grid with the coefficients of `Coefficients`.

### `Mellin` and `InverseMellin`

**In plain words:** They do the Mellin transform and its inverse.

**Call:** `func Mellin[T Float](a []T, dln T, c T, out []Complex[T], scratch []Complex[T]) error`. `InverseMellin(m []Complex[T], dln, c T, out []T, scratch)` is the inverse.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` / `m` | `[]T` / `[]Complex[T]` | any | Input | Not empty |
| `dln` | `T` | natural log | Step | Above 0 |
| `c` | `T` | none | Real part of the Mellin variable | Finite |
| `out` | slice | any | Result | Same length as the input |
| `scratch` | `[]Complex[T]` | none | Work | At least `MellinScratchLen(n)` |

**Result:** `out` holds the transform.

**Errors:** `*InvalidInputError`, `*LengthError`, `*OverflowError`.

**Example:** Call `Mellin` on samples from `LogGrid`.

**Method:** A discrete Fourier transform with the log-grid weights.

### `HankelOgata`

**In plain words:** It computes the Hankel integral for one value of `k`.

**Call:** `func HankelOgata(f func(float64) float64, nu int32, k float64, n int, h float64) (float64, float64, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `f` | function | any | The integrand factor | Finite on the nodes |
| `nu` | `int32` | none | Order | Not negative |
| `k` | `float64` | inverse of the unit of `x` | The wave number | Above 0 |
| `n` | `int` | nodes | Number of nodes | At least 1 |
| `h` | `float64` | none | Node spacing | Above 0 |

**Result:** The integral and a second value that the Rust function also gives. This function uses `float64` only.

**Errors:** `*InvalidInputError`, `*OverflowError`.

**Example:** `v, _, err := fftlog.HankelOgata(f, 0, 1.0, 100, 0.05)`.

**Method:** The quadrature rule of Ogata with zeros of the Bessel function.

### `SphericalBessel` and `IsphericalBessel`

**In plain words:** They do the spherical Bessel transform and its inverse.

**Call:** `func SphericalBessel[T Float](a []T, l T, dln T, offset T, bias T, out []T, scratch []Complex[T]) error`. `IsphericalBessel` has the same form.

**Inputs:** Like `Fht`, with `l` (order, finite) in place of `mu`.

**Result:** `out` holds the transform.

**Errors:** `*InvalidInputError`, `*LengthError`, `*OverflowError`.

**Example:** Call it as `Fht`, with `l = 0`.

**Method:** `Fht` with order `l + 1/2` and a power-law factor.

### `FhtU`, `IfhtU`, `SphericalBesselU`, `IsphericalBesselU`

**In plain words:** They do the transforms of the other functions and also give the standard uncertainty of each output.

**Call:** `func FhtU[T Float](a []T, stdDev []T, parameters [4]T, out []T, outStd []T, scratch []Complex[T]) error`. The others have the same form.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `[]T` | any | Samples | Not empty |
| `stdDev` | `[]T` | as `a` | Standard uncertainty of each sample | Same length as `a`; not negative |
| `parameters` | `[4]T` | mixed | Order, step, offset, bias | As for `Fht` |
| `out`, `outStd` | `[]T` | as `a` | Results | Same length as `a` |
| `scratch` | `[]Complex[T]` | none | Work | At least `FhtUScratchLen(len(a))` |

**Result:** `out` holds the transform. `outStd` holds its standard uncertainty.

**Errors:** `*InvalidInputError`, `*LengthError`, `*OverflowError`.

**Example:** Call `FhtU` with the same data as `Fht` and a `stdDev` slice.

**Method:** The transform is linear, so the variance of each output is exact.

### `MellinU`

**In plain words:** It does the Mellin transform and gives the uncertainty of each output.

**Call:** `func MellinU[T Float](a []T, stdDev []T, dln T, c T, out []Complex[T], outVar [][3]T, scratch []Complex[T]) error`

**Inputs:** Like `Mellin`, with `stdDev` as in `FhtU`. `outVar[i]` holds the variance of the real part, the variance of the imaginary part and their covariance.

**Result:** `out` holds the transform. `outVar` holds the variances.

**Errors:** `*InvalidInputError`, `*LengthError`, `*OverflowError`.

**Example:** Call `MellinU` after `Mellin` with the same `a`.

**Method:** Linear propagation of the variance.

### `AmplitudePhaseStd`

**In plain words:** It gives the uncertainty of the amplitude and the phase of a complex value.

**Call:** `func AmplitudePhaseStd[T Float](re T, im T, varRe T, varIm T, cov T) (T, T, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re`, `im` | `T` | any | The value | Not both 0 |
| `varRe`, `varIm` | `T` | unit squared | Variances | Not negative |
| `cov` | `T` | unit squared | Covariance | The matrix is valid |

**Result:** The standard uncertainty of the amplitude, then of the phase.

**Errors:** `*InvalidInputError`.

**Example:** `a, p, err := fftlog.AmplitudePhaseStd(1.0, 1.0, 0.01, 0.01, 0.0)`.

**Method:** First-order propagation through `hypot` and `atan2`.

## Errors

Each function returns an `error`. There are four error types. Each type matches one sentinel with `errors.Is`. Read the fields with `errors.As`.

| Sentinel | Type | Text (Rust `Display`) |
| --- | --- | --- |
| `ErrInvalidInput` | `*InvalidInputError` (`Name`, `Reason`) | `<name>: <reason>` |
| `ErrLength` | `*LengthError` (`Name`, `Expected`, `Found`) | `<name>: length <found>, expected <expected>` |
| `ErrOverflow` | `*OverflowError` (`Function`) | `<function>: the value does not fit` |
| `ErrWrite` | `*WriteError` | `the writer reported an error` |

## Number types

Each generic function takes `float32` or `float64` through the type set `Float`. Units are in the tables above. Ogata uses `float64` only.

## Accuracy

The Go functions take the steps of the Rust code. But the transcendental functions of Go's `math` are not the libm algorithms. Go also computes the `float32` ones in `float64`. So a Go result can differ from the Rust result in the last bits. It is not bit-identical to the Rust result.

The Go tests hold every result within the tolerance of each fixture row. These are the same bounds as the Rust tests. A product that feeds a sum is written `T(x*y) + z`. So no architecture fuses it into an FMA.

## cgo package

Import path: `ricemath.com/fftlog/cgo` (package `fftlogcgo`).

The package calls the Rust code itself through the C library of `capi/`. Use it when you need the exact Rust results. It needs cgo, a C compiler, and the static library. Build the library first:

```text
cargo build --release -p ricemath-fftlog-capi
```

The package links `target/release/libricemath_fftlog_capi.a`. With `CGO_ENABLED=0` only the package comment is built, so a pure Go build is not broken. Each function has the name and the signature of the function of package `fftlog` for `float64`. The `float32` form has the suffix `F32` (`FhtF32`). An error of the C library is the error type of package `fftlog` with the name of the argument (`errors.As` works as before). `Coefficients` and `HankelOgata` allocate their own work space.

The tests of the package give each function the rows of `tests/fixtures/values.tsv`. The cgo and the pure Go function both pass the row check and differ by at most twice its tolerance. Many rows are equal bit for bit. The bits can differ because Go's `math` is not libm.

Benchmark of one run (`go test -bench . -benchtime 200000x ./cgo/`, CPU 11th Gen Intel Core i7-11850H):

| Benchmark | ns/op |
| --- | --- |
| `BenchmarkMellinScratchLenGo` | 6.4 |
| `BenchmarkMellinScratchLenCgo` | 409.4 |
| `BenchmarkLnGammaGo` | 586.6 |
| `BenchmarkLnGammaCgo` | 819.6 |

Which package to choose: use the pure Go package `fftlog` by default. It needs no C compiler, it builds for every target, and in these benchmarks its small calls are faster. Each cgo call has a fixed cost of about 400 ns (the `MellinScratchLen` pair). Choose the cgo package only when you need the exact Rust results.

## Release notes

Parts 1 to 5 of the Go port are done: every Rust function has a Go port, this page and its example are checked by a test, and the optional cgo package `go/cgo` gives the Rust results through the C library.

## Help

Open an issue in the repository.

## Technical notes

The tests replay the fixture files of `tests/fixtures/`. The Go steps of `tools/gate.sh` run these commands: `gofumpt`, `goimports`, `go vet`, `staticcheck`, `golangci-lint` with `go/.golangci.yml`, `go test -race`, and cross builds for linux/arm64, darwin/arm64, windows/amd64, js/wasm and big-endian linux/s390x.

## Example

The code below is part of `go/example_test.go`. A test keeps it equal to this page.

```go
z := fftlog.NewComplex(0.25, 0.125)
r, err := fftlog.LnGamma(z)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("ln gamma = %.10g %+.10gi\n", r.Re, r.Im)
```

```go
_, err := fftlog.LnGamma(fftlog.NewComplex(-1.0, 0.0))
var bad *fftlog.InvalidInputError
fmt.Println("is invalid input:", errors.Is(err, fftlog.ErrInvalidInput))
if errors.As(err, &bad) {
	fmt.Printf("name = %s, reason = %s\n", bad.Name, bad.Reason)
}
```

<!-- expected output of go/example_test.go -->
```text
ln gamma = 1.167124745 -0.4916492092i
is invalid input: true
name = z, reason = must have a real part above 0 and parts of at most 1e6 in size
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fftlog/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fftlog/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
