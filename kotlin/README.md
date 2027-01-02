# ricemath-fftlog for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-fftlog/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fftlog/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fftlog/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fftlog/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fftlog/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fftlog/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fftlog/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fftlog/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fftlog/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fftlog/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fftlog/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fftlog/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fftlog/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-fftlog/blob/main/blood/README.md)

Fast Hankel transforms on a logarithmic grid, in single or double precision.
Use a spherical kernel, a Mellin transform, or an Ogata integral for one point.
The uncertainty calls give output error bars from independent sample errors.
The Kotlin package is a thin layer over the [Java package](https://github.com/ricemath/ricemath-fftlog/blob/main/java/README.md).
It adds named arguments, default arguments and results with field names. It does no calculation.
It is for the desktop and server JVM, Java 22 or later. It is not for Android.
If the registry does not have this version, build the package from the source folder.

## Install

Build from the source folder. A JDK (Java 22 or later), `kotlinc`, Rust and Cargo are required.
Run these commands from the root of the source folder:

```sh
cargo build --release --manifest-path capi/Cargo.toml
mkdir -p target/kotlin/java target/kotlin/classes
javac --release 22 -d target/kotlin/java java/src/main/java/com/ricemath/fftlog/*.java
kotlinc -jvm-target 22 -cp target/kotlin/java -d target/kotlin/classes kotlin/src/main/kotlin/com/ricemath/fftlog/kotlin/*.kt
```

On Linux the C library is `target/release/libricemath_fftlog_capi.so`.
On macOS use `libricemath_fftlog_capi.dylib`. On Windows use `ricemath_fftlog_capi.dll`.
Put `target/kotlin/java`, `target/kotlin/classes` and `kotlin-stdlib.jar` on the class path.
`kotlin-stdlib.jar` is in the `lib` folder of your Kotlin install.
Run your program with `--enable-native-access=ALL-UNNAMED` and `-Dricemath.fftlog.lib=/absolute/path/to/library`.

## Example

Save this complete program as `Example.kt`:

```kotlin
import com.ricemath.fftlog.kotlin.Fftlog
import com.ricemath.fftlog.kotlin.FftlogException

fun main() {
    println(Fftlog.hypot(3.0, 4.0))
    println(Fftlog.logGrid(center = 1.0, dln = 0.5, n = 3).toList())
    try {
        Fftlog.logGrid(center = -1.0, dln = 0.5, n = 4)
    } catch (error: FftlogException) {
        println("${error.kind} ${error.argument} ${error.reason}")
    }
}
```

Compile and run on Linux:

```sh
KOTLIN_LIB="$(dirname "$(readlink -f "$(command -v kotlinc)")")/../lib/kotlin-stdlib.jar"
CP="target/kotlin/java:target/kotlin/classes:$KOTLIN_LIB"
kotlinc -jvm-target 22 -cp "$CP" -d target/kotlin/example Example.kt
java --enable-native-access=ALL-UNNAMED -Dricemath.fftlog.lib="$PWD/target/release/libricemath_fftlog_capi.so" -cp "target/kotlin/example:$CP" ExampleKt
```

Output:

```text
5.0
[0.6065306597126334, 1.0, 1.6487212707001282]
INVALID center must be finite and positive
```

## How to read an error

A failed call throws `FftlogException`. It is unchecked. Its `kind` is `INVALID`, `LENGTH`,
`OVERFLOW`, `NULL` or `INTERNAL`. Its `argument` is the name of the input that failed.
Its `reason` is the rule that the input broke.
The example above shows an invalid grid center: `kind` is `INVALID`, `argument` is `center`.
Catch the error and correct the named input. The program can go on after an error.

## How to read a result with a standard deviation

A call with a name that ends in `U` takes one `stdDev` value for each sample.
Each value must be finite and not negative. The result has field names:

- `RealUncertainty` and `RealUncertaintyF32` have `values` and `stdDev`.
  `stdDev` is the standard uncertainty of each output value, in output units.
  The `values` are the same as the values of the call without `U`.
- `MellinUncertainty` and `MellinUncertaintyF32` have `values` and `covariance`.
  `covariance` is a flat array of triples `(varRe, varIm, covReIm)`, in squared output units.
- `amplitudePhaseStd` gives `[amplitudeStd, phaseStd]`. The phase is in radians.
  It fails when the value is zero within its uncertainty.

Note: the standard uncertainty is not a bound. Ogata calls give a truncation estimate.
That estimate is not a bound and not a standard uncertainty.

## Values and units

Use `DoubleArray` for double precision and `FloatArray` for single precision.
A complex value is `Complex` or `ComplexF32`. It has the fields `re` and `im`.
A call that has a `Double` form and a `Float` form uses the same name. The input types choose the form.
Where the inputs cannot choose, the single precision name ends in `F32`.
`offset`, `bias` and `c` have the default 0. Use named arguments for the other inputs.
`dln` is a positive step in the natural logarithm. The partner centers obey
`kCenter * rCenter = exp(offset)`. Their units are reciprocal.
Transform results have sample units. Mellin results have sample units.

## Functions

The table has one line for each C function. The `Float` and `Double` forms have separate lines.
A scratch call returns a count of complex items. `hankelOgata` has a form that takes a Kotlin function.

| C function | Kotlin function and inputs | Units of the inputs | Result and unit |
|---|---|---|---|
| `rm_fftlog_ln_gamma` | `lnGamma(z: Complex)` | `z`: none | `Complex`: Natural log of the complex gamma function. Its phase is in radians. |
| `rm_fftlog_reciprocal_center` | `reciprocalCenter(center: Double, offset: Double = 0.0)` | `center`: center units; `offset`: none | `Double`: Center of the partner grid, in reciprocal center units. |
| `rm_fftlog_low_ringing_offset` | `lowRingingOffset(mu: Double, bias: Double = 0.0, dln: Double, initial: Double)` | `mu`: none; `bias`: none; `dln`: none; `initial`: none | `Double`: Low-ringing offset in natural log units. |
| `rm_fftlog_fht_scratch_len` | `fhtScratchLen(n: Long)` | `n`: count | `Long`: Complex scratch item count. |
| `rm_fftlog_new` | `newComplex(re: Double, im: Double)` | `re`: sample units; `im`: sample units | `Complex`: Complex value from its real and imaginary parts. |
| `rm_fftlog_from_f64` | `fromF64(v: Double)` | `v`: input units | `Double`: Convert a double to the chosen precision. |
| `rm_fftlog_to_f64` | `toF64(v: Double)` | `v`: input units | `Double`: Convert the chosen precision to double. |
| `rm_fftlog_is_finite` | `isFinite(v: Double)` | `v`: input units | `Boolean`: True if the value is finite. |
| `rm_fftlog_ln` | `ln(v: Double)` | `v`: input units | `Double`: Natural logarithm of the value. |
| `rm_fftlog_atan2` | `atan2(v: Double, x: Double)` | `v`: input units; `x`: input units | `Double`: Angle of (x, v), in radians. |
| `rm_fftlog_hypot` | `hypot(v: Double, y: Double)` | `v`: input units; `y`: input units | `Double`: Length of (v, y), in input units. |
| `rm_fftlog_log_grid` | `logGrid(center: Double, dln: Double, n: Int)` | `center`: center units; `dln`: none; `n`: count | `DoubleArray`: Logarithmic grid around center, in center units. |
| `rm_fftlog_coefficients` | `coefficients(mu: Double, bias: Double = 0.0, n: Long, dln: Double, offset: Double = 0.0)` | `mu`: none; `bias`: none; `n`: count; `dln`: none; `offset`: none | `Array<Complex>`: FFTLog coefficients, with n / 2 + 1 complex items. |
| `rm_fftlog_fht` | `fht(a: DoubleArray, mu: Double, dln: Double, offset: Double = 0.0, bias: Double = 0.0)` | `a`: sample units; `mu`: none; `dln`: none; `offset`: none; `bias`: none | `DoubleArray`: Forward Hankel transform of real log-grid samples. |
| `rm_fftlog_ifht` | `ifht(a: DoubleArray, mu: Double, dln: Double, offset: Double = 0.0, bias: Double = 0.0)` | `a`: sample units; `mu`: none; `dln`: none; `offset`: none; `bias`: none | `DoubleArray`: Inverse Hankel transform, with the same grid parameters. |
| `rm_fftlog_ln_gamma_f32` | `lnGamma(z: ComplexF32)` | `z`: none | `ComplexF32`: Natural log of the complex gamma function. Its phase is in radians. |
| `rm_fftlog_reciprocal_center_f32` | `reciprocalCenter(center: Float, offset: Float = 0.0f)` | `center`: center units; `offset`: none | `Float`: Center of the partner grid, in reciprocal center units. |
| `rm_fftlog_low_ringing_offset_f32` | `lowRingingOffset(mu: Float, bias: Float = 0.0f, dln: Float, initial: Float)` | `mu`: none; `bias`: none; `dln`: none; `initial`: none | `Float`: Low-ringing offset in natural log units. |
| `rm_fftlog_fht_scratch_len_f32` | `fhtScratchLenF32(n: Long)` | `n`: count | `Long`: Complex scratch item count. |
| `rm_fftlog_new_f32` | `newComplex(re: Float, im: Float)` | `re`: sample units; `im`: sample units | `ComplexF32`: Complex value from its real and imaginary parts. |
| `rm_fftlog_from_f64_f32` | `fromF64F32(v: Double)` | `v`: input units | `Float`: Convert a double to the chosen precision. |
| `rm_fftlog_to_f64_f32` | `toF64(v: Float)` | `v`: input units | `Double`: Convert the chosen precision to double. |
| `rm_fftlog_is_finite_f32` | `isFinite(v: Float)` | `v`: input units | `Boolean`: True if the value is finite. |
| `rm_fftlog_ln_f32` | `ln(v: Float)` | `v`: input units | `Float`: Natural logarithm of the value. |
| `rm_fftlog_atan2_f32` | `atan2(v: Float, x: Float)` | `v`: input units; `x`: input units | `Float`: Angle of (x, v), in radians. |
| `rm_fftlog_hypot_f32` | `hypot(v: Float, y: Float)` | `v`: input units; `y`: input units | `Float`: Length of (v, y), in input units. |
| `rm_fftlog_log_grid_f32` | `logGrid(center: Float, dln: Float, n: Int)` | `center`: center units; `dln`: none; `n`: count | `FloatArray`: Logarithmic grid around center, in center units. |
| `rm_fftlog_coefficients_f32` | `coefficients(mu: Float, bias: Float = 0.0f, n: Long, dln: Float, offset: Float = 0.0f)` | `mu`: none; `bias`: none; `n`: count; `dln`: none; `offset`: none | `Array<ComplexF32>`: FFTLog coefficients, with n / 2 + 1 complex items. |
| `rm_fftlog_fht_f32` | `fht(a: FloatArray, mu: Float, dln: Float, offset: Float = 0.0f, bias: Float = 0.0f)` | `a`: sample units; `mu`: none; `dln`: none; `offset`: none; `bias`: none | `FloatArray`: Forward Hankel transform of real log-grid samples. |
| `rm_fftlog_ifht_f32` | `ifht(a: FloatArray, mu: Float, dln: Float, offset: Float = 0.0f, bias: Float = 0.0f)` | `a`: sample units; `mu`: none; `dln`: none; `offset`: none; `bias`: none | `FloatArray`: Inverse Hankel transform, with the same grid parameters. |
| `rm_fftlog_spherical_bessel` | `sphericalBessel(a: DoubleArray, mu: Double, dln: Double, offset: Double = 0.0, bias: Double = 0.0)` | `a`: sample units; `mu`: none; `dln`: none; `offset`: none; `bias`: none | `DoubleArray`: Spherical transform of real log-grid samples, in sample units. |
| `rm_fftlog_ispherical_bessel` | `isphericalBessel(a: DoubleArray, mu: Double, dln: Double, offset: Double = 0.0, bias: Double = 0.0)` | `a`: sample units; `mu`: none; `dln`: none; `offset`: none; `bias`: none | `DoubleArray`: Inverse spherical transform, in sample units. |
| `rm_fftlog_spherical_bessel_f32` | `sphericalBessel(a: FloatArray, mu: Float, dln: Float, offset: Float = 0.0f, bias: Float = 0.0f)` | `a`: sample units; `mu`: none; `dln`: none; `offset`: none; `bias`: none | `FloatArray`: Spherical transform of real log-grid samples, in sample units. |
| `rm_fftlog_ispherical_bessel_f32` | `isphericalBessel(a: FloatArray, mu: Float, dln: Float, offset: Float = 0.0f, bias: Float = 0.0f)` | `a`: sample units; `mu`: none; `dln`: none; `offset`: none; `bias`: none | `FloatArray`: Inverse spherical transform, in sample units. |
| `rm_fftlog_mellin_scratch_len` | `mellinScratchLen(n: Long)` | `n`: count | `Long`: Complex scratch item count. |
| `rm_fftlog_fht_u_scratch_len` | `fhtUScratchLen(n: Long)` | `n`: count | `Long`: Complex scratch item count. |
| `rm_fftlog_fht_u` | `fhtU(a: DoubleArray, stdDev: DoubleArray, mu: Double, dln: Double, offset: Double = 0.0, bias: Double = 0.0)` | `a`: sample units; `stdDev`: sample units; `mu`: none; `dln`: none; `offset`: none; `bias`: none | `RealUncertainty`: Transform values and independent output uncertainties. |
| `rm_fftlog_ifht_u` | `ifhtU(a: DoubleArray, stdDev: DoubleArray, mu: Double, dln: Double, offset: Double = 0.0, bias: Double = 0.0)` | `a`: sample units; `stdDev`: sample units; `mu`: none; `dln`: none; `offset`: none; `bias`: none | `RealUncertainty`: Transform values and independent output uncertainties. |
| `rm_fftlog_spherical_bessel_u` | `sphericalBesselU(a: DoubleArray, stdDev: DoubleArray, mu: Double, dln: Double, offset: Double = 0.0, bias: Double = 0.0)` | `a`: sample units; `stdDev`: sample units; `mu`: none; `dln`: none; `offset`: none; `bias`: none | `RealUncertainty`: Transform values and independent output uncertainties. |
| `rm_fftlog_ispherical_bessel_u` | `isphericalBesselU(a: DoubleArray, stdDev: DoubleArray, mu: Double, dln: Double, offset: Double = 0.0, bias: Double = 0.0)` | `a`: sample units; `stdDev`: sample units; `mu`: none; `dln`: none; `offset`: none; `bias`: none | `RealUncertainty`: Transform values and independent output uncertainties. |
| `rm_fftlog_mellin` | `mellin(a: DoubleArray, dln: Double, c: Double = 0.0)` | `a`: sample units; `dln`: none; `c`: none | `Array<Complex>`: Mellin sum of real log-grid samples, in sample units. |
| `rm_fftlog_mellin_u` | `mellinU(a: DoubleArray, stdDev: DoubleArray, dln: Double, c: Double = 0.0)` | `a`: sample units; `stdDev`: sample units; `dln`: none; `c`: none | `MellinUncertainty`: Transform values and independent output uncertainties. |
| `rm_fftlog_inverse_mellin` | `inverseMellin(a: Array<Complex>, dln: Double, c: Double = 0.0)` | `a`: sample units; `dln`: none; `c`: none | `DoubleArray`: Inverse Mellin sum, returning real samples in sample units. |
| `rm_fftlog_amplitude_phase_std` | `amplitudePhaseStd(re: Double, im: Double, varRe: Double, varIm: Double, cov: Double)` | `re`: sample units; `im`: sample units; `varRe`: squared sample units; `varIm`: squared sample units; `cov`: squared sample units | `DoubleArray`: Amplitude and phase standard uncertainties, in sample units and radians. |
| `rm_fftlog_mellin_scratch_len_f32` | `mellinScratchLenF32(n: Long)` | `n`: count | `Long`: Complex scratch item count. |
| `rm_fftlog_fht_u_scratch_len_f32` | `fhtUScratchLenF32(n: Long)` | `n`: count | `Long`: Complex scratch item count. |
| `rm_fftlog_fht_u_f32` | `fhtU(a: FloatArray, stdDev: FloatArray, mu: Float, dln: Float, offset: Float = 0.0f, bias: Float = 0.0f)` | `a`: sample units; `stdDev`: sample units; `mu`: none; `dln`: none; `offset`: none; `bias`: none | `RealUncertaintyF32`: Transform values and independent output uncertainties. |
| `rm_fftlog_ifht_u_f32` | `ifhtU(a: FloatArray, stdDev: FloatArray, mu: Float, dln: Float, offset: Float = 0.0f, bias: Float = 0.0f)` | `a`: sample units; `stdDev`: sample units; `mu`: none; `dln`: none; `offset`: none; `bias`: none | `RealUncertaintyF32`: Transform values and independent output uncertainties. |
| `rm_fftlog_spherical_bessel_u_f32` | `sphericalBesselU(a: FloatArray, stdDev: FloatArray, mu: Float, dln: Float, offset: Float = 0.0f, bias: Float = 0.0f)` | `a`: sample units; `stdDev`: sample units; `mu`: none; `dln`: none; `offset`: none; `bias`: none | `RealUncertaintyF32`: Transform values and independent output uncertainties. |
| `rm_fftlog_ispherical_bessel_u_f32` | `isphericalBesselU(a: FloatArray, stdDev: FloatArray, mu: Float, dln: Float, offset: Float = 0.0f, bias: Float = 0.0f)` | `a`: sample units; `stdDev`: sample units; `mu`: none; `dln`: none; `offset`: none; `bias`: none | `RealUncertaintyF32`: Transform values and independent output uncertainties. |
| `rm_fftlog_mellin_f32` | `mellin(a: FloatArray, dln: Float, c: Float = 0.0f)` | `a`: sample units; `dln`: none; `c`: none | `Array<ComplexF32>`: Mellin sum of real log-grid samples, in sample units. |
| `rm_fftlog_mellin_u_f32` | `mellinU(a: FloatArray, stdDev: FloatArray, dln: Float, c: Float = 0.0f)` | `a`: sample units; `stdDev`: sample units; `dln`: none; `c`: none | `MellinUncertaintyF32`: Transform values and independent output uncertainties. |
| `rm_fftlog_inverse_mellin_f32` | `inverseMellin(a: Array<ComplexF32>, dln: Float, c: Float = 0.0f)` | `a`: sample units; `dln`: none; `c`: none | `FloatArray`: Inverse Mellin sum, returning real samples in sample units. |
| `rm_fftlog_amplitude_phase_std_f32` | `amplitudePhaseStd(re: Float, im: Float, varRe: Float, varIm: Float, cov: Float)` | `re`: sample units; `im`: sample units; `varRe`: squared sample units; `varIm`: squared sample units; `cov`: squared sample units | `FloatArray`: Amplitude and phase standard uncertainties, in sample units and radians. |
| `rm_fftlog_hankel_ogata_nodes` | `hankelOgataNodes(nu: Int, k: Double, n: Long, h: Double)` | `nu`: none; `k`: inverse coordinate units; `n`: count; `h`: none | `DoubleArray`: Ogata sample positions, in reciprocal k units. |
| `rm_fftlog_hankel_ogata` | `hankelOgata(a: DoubleArray, nu: Int, k: Double, n: Long, h: Double)` | `a`: sample units; `nu`: none; `k`: inverse coordinate units; `n`: count; `h`: none | `DoubleArray`: Ogata integral and truncation estimate, in sample times squared coordinate units. |
| `rm_fftlog_hankel_ogata` | `hankelOgata(function: (Double) -> Double, nu: Int, k: Double, n: Long, h: Double)` | `function`: sample units; `nu`: none; `k`: inverse coordinate units; `n`: count; `h`: none | `DoubleArray`: Ogata integral and truncation estimate. `function` gives the samples; Kotlin calls it at each node. |

## Release notes

Initial Kotlin package. It has both precisions, results with a standard deviation,
Ogata calls with a Kotlin function, named and default arguments, and a test of each C function.

## Technical notes

Run `bash kotlin/gate.sh` from the source folder. It needs `kotlinc`, `javac`, `java`, `gcc`, Rust and Cargo.
It stops with status 1 and names `kotlinc` when that tool is not installed.
It reads the C header, replays the fixtures in `Double` and `Float`, compares each function with the C library,
checks errors and runs the example of this page.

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
