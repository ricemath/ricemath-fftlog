# ricemath-fftlog for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-fftlog/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fftlog/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fftlog/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fftlog/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fftlog/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fftlog/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fftlog/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fftlog/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fftlog/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fftlog/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fftlog/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fftlog/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fftlog/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-fftlog/blob/main/blood/README.md)

Fast Hankel transforms on a logarithmic grid, in single or double precision.
Use a spherical kernel, a Mellin transform, or an Ogata integral for one point.
The uncertainty calls give output error bars from independent sample errors.
This package is for Swift 6 on Linux. It calls the C library of this project.
The parts for iPhone and Mac are not in this release.
If the registry does not have this version, build it from the source.

## Install

You need Swift 6, Rust with Cargo, and a C compiler. Build the C library with Cargo:

```sh
cargo build --release -p ricemath-fftlog-capi
```

This makes `target/release/libricemath_fftlog_capi.so`. Add the `swift/` folder as a path dependency in your `Package.swift`:

```swift
dependencies: [
    .package(path: "../ricemath-fftlog/swift"),
],
targets: [
    .executableTarget(name: "MyProgram", dependencies: [
        .product(name: "RiceMathFftlog", package: "swift"),
    ]),
],
```

The package has no other dependency. When you build your program, tell the linker where the C library is, and where the program finds it when it runs:

```sh
swift build -Xlinker -L -Xlinker /path/to/ricemath-fftlog/target/release \
  -Xlinker -rpath -Xlinker /path/to/ricemath-fftlog/target/release
```

## Example

This complete program is `swift/Sources/RiceMathFftlogExample/main.swift`. The gate runs it and compares its output with the text below.

```swift
import RiceMathFftlog

print(try Fftlog.hypot(3.0, 4.0))
print(try Fftlog.logGrid(center: 1.0, dln: 0.5, n: 3))
do {
    _ = try Fftlog.logGrid(center: -1.0, dln: 0.5, n: 4)
} catch let error as FftlogError {
    print(error.kind, error.argument, error.reason)
}
```

Output:

```text
5.0
[0.6065306597126334, 1.0, 1.6487212707001282]
invalid center must be finite and positive
```

## How to read an error

Each function can throw an `FftlogError`. It has three fields:

- `kind` is `invalid`, `length`, `overflow`, `null`, `internalFault` or `unknown(status)`.
- `argument` is the name of the argument that the library rejected. It can be empty.
- `reason` is the text that the library gave.

The example above shows an invalid grid center. Catch the error and correct the named argument.
A negative count gives the kind `invalid`.

## How to read a result with a standard deviation

A call with a name that ends in `U` takes one standard uncertainty for each sample in `stdDev`. Each one is finite and not negative.

- `RealUncertainty` and `RealUncertaintyF32` have `values` and `stdDev`. Both are in output units.
  The `values` are the same as the result of the call with no `U`.
- `MellinUncertainty` and `MellinUncertaintyF32` have `values` and `covariance`.
  The `covariance` is a flat array of triples `(varRe, varIm, covReIm)`, in squared output units.
- `amplitudePhaseStd` takes a complex value and its variances. It returns the amplitude standard
  uncertainty and the phase standard uncertainty in radians. It throws an error when the value is zero
  within its uncertainty.
- `hankelOgata` returns the integral and a truncation estimate. The estimate is a note about the
  quadrature. It is not a bound and not a standard uncertainty.

## Values and units

Use `[Double]` for double precision and `[Float]` for single precision. `Complex` and `ComplexF32`
have `re` and `im`. All result types are `Sendable`, and calls can run from several threads.
`dln`, `offset`, `initial`, `bias`, `mu` and `c` have no unit. `dln` is a positive step in the
natural logarithm. The partner centers obey `kCenter * rCenter = exp(offset)`.
The Hankel convention is `A(k) = k integral a(r) J_mu(k r) dr`. Transform results have sample units.
The imaginary part of `lnGamma` is continuous and is not reduced to a principal phase.
`hankelOgata` also takes a function in place of the samples. The function runs at each node
before the solve, and its error stops the call and reaches you. Ogata has double precision only.

## Functions

All the functions are static functions of `Fftlog`. A `Float` call uses the `_f32` symbol; a
`Double` call uses the other symbol. In the table, `T` is `Double` or `Float`. Where inputs
cannot select a precision, the name has the suffix `F32`. There are no `bulk` or `batch` calls in
the C library at this time. Table batch calls are exposed in Rust, C and Python.

| C symbols | Swift call | Result | Description |
|---|---|---|---|
| `rm_fftlog_ln_gamma` and `rm_fftlog_ln_gamma_f32` | `lnGamma(_ z: Complex)` | Complex (ComplexF32 for a Float call) | Natural log of the complex gamma function. Its phase is in radians. |
| `rm_fftlog_reciprocal_center` and `rm_fftlog_reciprocal_center_f32` | `reciprocalCenter(_ center: T, _ offset: T)` | T | Center of the partner grid, in reciprocal center units. |
| `rm_fftlog_low_ringing_offset` and `rm_fftlog_low_ringing_offset_f32` | `lowRingingOffset(mu: T, bias: T, dln: T, initial: T)` | T | Low-ringing offset in natural log units. |
| `rm_fftlog_fht_scratch_len` and `rm_fftlog_fht_scratch_len_f32` | `fhtScratchLen(_ n: Int)` and `fhtScratchLenF32(_ n: Int) | Int | Complex scratch item count. |
| `rm_fftlog_new` and `rm_fftlog_new_f32` | `newComplex(_ re: T, _ im: T)` | Complex or ComplexF32 | Complex value from its real and imaginary parts. |
| `rm_fftlog_from_f64` and `rm_fftlog_from_f64_f32` | `fromF64(_ v: Double)` and `fromF64F32(_ v: Double) | Double or Float | Convert a double to the chosen precision. |
| `rm_fftlog_to_f64` and `rm_fftlog_to_f64_f32` | `toF64(_ v: T)` | Double | Convert the chosen precision to double. |
| `rm_fftlog_is_finite` and `rm_fftlog_is_finite_f32` | `isFinite(_ v: T)` | Bool | True if the value is finite. |
| `rm_fftlog_ln` and `rm_fftlog_ln_f32` | `ln(_ v: T)` | T | Natural logarithm of the value. |
| `rm_fftlog_atan2` and `rm_fftlog_atan2_f32` | `atan2(_ v: T, _ x: T)` | T | Angle of (x, v), in radians. |
| `rm_fftlog_hypot` and `rm_fftlog_hypot_f32` | `hypot(_ v: T, _ y: T)` | T | Length of (v, y), in input units. |
| `rm_fftlog_log_grid` and `rm_fftlog_log_grid_f32` | `logGrid(center: T, dln: T, n: Int)` | [T] | Logarithmic grid around center, in center units. |
| `rm_fftlog_coefficients` and `rm_fftlog_coefficients_f32` | `coefficients(mu: T, bias: T, n: Int, dln: T, offset: T)` | [Complex] or [ComplexF32] | FFTLog coefficients, with n / 2 + 1 complex items. |
| `rm_fftlog_fht` and `rm_fftlog_fht_f32` | `fht(_ a: [T], mu: T, dln: T, offset: T, bias: T)` | [T] | Forward Hankel transform of real log-grid samples, in sample units. |
| `rm_fftlog_ifht` and `rm_fftlog_ifht_f32` | `ifht(_ a: [T], mu: T, dln: T, offset: T, bias: T)` | [T] | Inverse Hankel transform, with the same grid parameters, in sample units. |
| `rm_fftlog_spherical_bessel` and `rm_fftlog_spherical_bessel_f32` | `sphericalBessel(_ a: [T], mu: T, dln: T, offset: T, bias: T)` | [T] | Spherical transform of real log-grid samples, in sample units. |
| `rm_fftlog_ispherical_bessel` and `rm_fftlog_ispherical_bessel_f32` | `isphericalBessel(_ a: [T], mu: T, dln: T, offset: T, bias: T)` | [T] | Inverse spherical transform, in sample units. |
| `rm_fftlog_mellin_scratch_len` and `rm_fftlog_mellin_scratch_len_f32` | `mellinScratchLen(_ n: Int)` and `mellinScratchLenF32(_ n: Int) | Int | Complex scratch item count. |
| `rm_fftlog_fht_u_scratch_len` and `rm_fftlog_fht_u_scratch_len_f32` | `fhtUScratchLen(_ n: Int)` and `fhtUScratchLenF32(_ n: Int) | Int | Complex scratch item count. |
| `rm_fftlog_fht_u` and `rm_fftlog_fht_u_f32` | `fhtU(_ a: [T], stdDev: [T], mu: T, dln: T, offset: T, bias: T)` | RealUncertainty or RealUncertaintyF32 | Values in sample units and standard uncertainties in sample units, one for each value. |
| `rm_fftlog_ifht_u` and `rm_fftlog_ifht_u_f32` | `ifhtU(_ a: [T], stdDev: [T], mu: T, dln: T, offset: T, bias: T)` | RealUncertainty or RealUncertaintyF32 | Values in sample units and standard uncertainties in sample units, one for each value. |
| `rm_fftlog_spherical_bessel_u` and `rm_fftlog_spherical_bessel_u_f32` | `sphericalBesselU(_ a: [T], stdDev: [T], mu: T, dln: T, offset: T, bias: T)` | RealUncertainty or RealUncertaintyF32 | Values in sample units and standard uncertainties in sample units, one for each value. |
| `rm_fftlog_ispherical_bessel_u` and `rm_fftlog_ispherical_bessel_u_f32` | `isphericalBesselU(_ a: [T], stdDev: [T], mu: T, dln: T, offset: T, bias: T)` | RealUncertainty or RealUncertaintyF32 | Values in sample units and standard uncertainties in sample units, one for each value. |
| `rm_fftlog_mellin` and `rm_fftlog_mellin_f32` | `mellin(_ a: [T], dln: T, c: T)` | [Complex] or [ComplexF32] | Mellin sum of real log-grid samples, in sample units. |
| `rm_fftlog_mellin_u` and `rm_fftlog_mellin_u_f32` | `mellinU(_ a: [T], stdDev: [T], dln: T, c: T)` | MellinUncertainty or MellinUncertaintyF32 | Mellin values in sample units and covariance triples in squared sample units. |
| `rm_fftlog_inverse_mellin` and `rm_fftlog_inverse_mellin_f32` | `inverseMellin(_ a: [Complex], dln: T, c: T)` | [T] | Inverse Mellin sum, returning real samples in sample units. |
| `rm_fftlog_amplitude_phase_std` and `rm_fftlog_amplitude_phase_std_f32` | `amplitudePhaseStd(re: T, im: T, varRe: T, varIm: T, cov: T)` | [T] | Two items: amplitude standard uncertainty in sample units, phase standard uncertainty in radians. |
| `rm_fftlog_hankel_ogata_nodes` | `hankelOgataNodes(nu: Int32, k: Double, n: Int, h: Double)` | [Double] | Ogata sample positions, in reciprocal k units. |
| `rm_fftlog_hankel_ogata` | `hankelOgata(_ a: [Double], nu: Int32, k: Double, n: Int, h: Double)` | [Double] | Two items: the integral, in sample times squared coordinate units, and a truncation estimate. |

## Release notes

First release of the Swift package: Swift 6 on Linux, both precisions, calls with a standard
deviation, Ogata integrals, error details, fixture replay and tests with four threads.
The parts for iPhone and Mac are not in this release.

## Technical notes

Run `swift/gate.sh` from the source tree. It builds the C library, replays the fixtures of the
Java tests and the C output, checks every function of the C headers, and runs the example.

---

## Exact number forms

The C library has the exact forms `_ratio` and `_i64`. This package does not bind them.

- Unavailable: `rm_fftlog_low_ringing_offset_ratio`
- Unavailable: `rm_fftlog_low_ringing_offset_i64`
- Unavailable: `rm_fftlog_reciprocal_center_ratio`
- Unavailable: `rm_fftlog_reciprocal_center_i64`
- Unavailable: `rm_fftlog_amplitude_phase_std_ratio`
- Unavailable: `rm_fftlog_amplitude_phase_std_i64`

**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fftlog/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fftlog/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

Unavailable: `rm_fftlog_ln_gamma_batch`. Table batches with caller-owned results are exposed in Rust, C and Python.
Unavailable: `rm_fftlog_low_ringing_offset_batch`. Table batches with caller-owned results are exposed in Rust, C and Python.
Unavailable: `rm_fftlog_reciprocal_center_batch`. Table batches with caller-owned results are exposed in Rust, C and Python.
