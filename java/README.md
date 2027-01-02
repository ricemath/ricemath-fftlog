# ricemath-fftlog for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-fftlog/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fftlog/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fftlog/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fftlog/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fftlog/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fftlog/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fftlog/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fftlog/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fftlog/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fftlog/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fftlog/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fftlog/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fftlog/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-fftlog/blob/main/blood/README.md)

Fast Hankel transforms on a logarithmic grid, in single or double precision.
Use a spherical kernel, a Mellin transform, or an Ogata integral for one point.
The uncertainty methods give output error bars from independent sample errors.
Java 22 or later is required. There is no third-party Java package.
The jar holds the native library for each platform below.

## Install

Dependency lines for version 0.1.0:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-fftlog</artifactId>
  <version>0.1.0</version>
</dependency>
```

```groovy
implementation 'com.ricemath:ricemath-fftlog:0.1.0'
```

If the registry does not have this version, build it from the source. Run `cargo build --release -p ricemath-fftlog-capi` in a copy of this repository, then build the Java sources in `java/src/main/java`.

The jar holds the C library at `native/<os>-<arch>/<file>`. The loader extracts it to a private
temporary folder and removes it at exit. Platforms: linux-x86_64, linux-aarch64, macos-x86_64,
macos-aarch64, windows-x86_64 and windows-aarch64. On another platform the error names the platform
and the property `ricemath.fftlog.lib`; set it to a library file.

Build the native library and a jar from this source tree. A JDK, Rust and Cargo are required.

```sh
cargo build --release --manifest-path capi/Cargo.toml
mkdir -p target/java
javac --release 22 -Xlint:all -Werror -d target/java java/src/main/java/com/ricemath/fftlog/*.java
jar --create --file target/ricemath-fftlog.jar -C target/java com
```

The jar currently contains Java classes. Keep the shared C library with your application.
On Linux, the native file is `libricemath_fftlog_capi.so`.
On macOS, use `libricemath_fftlog_capi.dylib`. On Windows, use `ricemath_fftlog_capi.dll`.
The loader uses the first configured source in this order:

1. The file named by `-Dricemath.fftlog.lib=/absolute/path/to/library`.
2. The file named by `RICEMATH_FFTLOG_LIB`.
3. A jar resource at `/com/ricemath/fftlog/_lib/` with the native file name.
4. The system library path, set with `-Djava.library.path=/directory` if needed.

An explicit path takes priority. An invalid explicit path gives an error.
A missing library error names the expected file and the system property.
A packed native library is extracted to a temporary directory and removed at JVM exit.
Enable native access when you run the program.

## Example

Save this complete program as `Example.java`:

```java
import com.ricemath.fftlog.Fftlog;
import com.ricemath.fftlog.FftlogException;
import java.util.Arrays;

public class Example {
    public static void main(String[] args) {
        System.out.println(Fftlog.hypot(3.0, 4.0));
        System.out.println(Arrays.toString(Fftlog.logGrid(1.0, 0.5, 3)));
        try {
            Fftlog.logGrid(-1.0, 0.5, 4);
        } catch (FftlogException error) {
            System.out.println(error.kind + " " + error.argument + " " + error.reason);
        }
    }
}
```

Compile and run on Linux:

```sh
javac --release 22 -cp target/ricemath-fftlog.jar Example.java
java --enable-native-access=ALL-UNNAMED -Dricemath.fftlog.lib="$PWD/target/release/libricemath_fftlog_capi.so" -cp target/ricemath-fftlog.jar:. Example
```

Output:

```text
5.0
[0.6065306597126334, 1.0, 1.6487212707001282]
INVALID center must be finite and positive
```

## How to read an error

`FftlogException` is unchecked. Its `kind` enum is `INVALID`, `LENGTH`, `OVERFLOW`,
`NULL` or `INTERNAL`. Its `argument` and `reason` fields retain the C detail strings.
The example above shows an invalid grid center. Catch the error and correct the named argument.
No C status number is returned to your program.
Java null arrays or null record elements give `NullPointerException`.

## Values and units

Use `double[]` for double precision and `float[]` for single precision.
Complex values use the records `Fftlog.Complex` and `Fftlog.ComplexF32`.
A complex record has `re()` and `im()` components.
All array results are owned by Java. Each native call uses a confined Arena.
No native sample buffer survives its call. Calls can run from several threads.
Do not change an input array while a call copies it.

`dln`, `offset`, `initial`, `bias`, `mu`, `c` and the spherical order have no unit.
`dln` is a positive step in the natural logarithm. The partner centers obey
`kCenter * rCenter = exp(offset)`. Their physical units are reciprocal.
`logGrid` returns points in center units. `reciprocalCenter` returns reciprocal units.
Coefficients and complex gamma arguments are dimensionless.

The Hankel convention is `A(k) = k integral a(r) J_mu(k r) dr`.
The spherical convention is `A(k) = k integral a(r) j_l(k r) dr`.
The spherical coordinates are `r_j = exp((j-(n-1)/2)*dln)` and
`k_j = exp((j-(n-1)/2)*dln+offset)`. Transform results have sample units.
Mellin uses `dln sum_j a_j exp((c+i*t_m)*u_j)`, where
`u_j=(j-(n-1)/2)*dln` and `t_m=2*pi*m/(n*dln)` with signed frequency indices.
Mellin results and inverse samples have sample units.
The imaginary part of `lnGamma` is continuous and is not reduced to a principal phase.

Java has no optional arguments. The C `_u` methods have names ending in `U`.
Pass one `stdDev` value per sample. Each must be finite and nonnegative.
`RealUncertainty` and `RealUncertaintyF32` return `values()` and `stdDev()` arrays.
The standard uncertainties have output units. Values match the plain transform bit for bit.
`MellinUncertainty` and `MellinUncertaintyF32` return `values()` and `covariance()`.
Covariance is a flat array of triples `(varRe, varIm, covReIm)`, in squared output units.
The amplitude helper returns `[amplitudeStd, phaseStd]`. Phase uncertainty is in radians.
It fails if the value is zero within its uncertainty.

Ogata computes `integral_0^inf f(x) J_nu(k*x) x dx`.
`nu` is a nonnegative integer, `k` is positive in inverse coordinate units,
`n` is a positive count and `h` is positive and dimensionless.
`hankelOgataNodes` gives the positions at which to sample a function.
`hankelOgata` takes those samples or an `Integrand` lambda.
It returns `[integral, truncationEstimate]`, in function times squared coordinate units.
The estimate is not a bound or a standard uncertainty.
A callback runs in Java before the native solve. If it throws, sampling stops at once
and the same exception reaches the caller. No callback exception crosses a C call.
Ogata supports double precision only.

## Functions

The table lists every C symbol and its Java method. Slice lengths, outputs and scratch
buffers are managed by the binding. Scratch methods return a count of complex items.
The float overload selects each `_f32` symbol. Where inputs cannot select a precision,
use the `F32` suffix. Java reserves `new`, so its wrapper is `newComplex`.
Unavailable: `rm_fftlog_ln_gamma_batch`. Table batches with caller-owned results are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms.
Unavailable: `rm_fftlog_reciprocal_center_batch`. Table batches with caller-owned results are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms.
Unavailable: `rm_fftlog_low_ringing_offset_batch`. Table batches with caller-owned results are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms.

| C symbol | Java method and inputs | Result |
|---|---|---|
| `rm_fftlog_ln_gamma` | `lnGamma(Complex z)` | `Complex`: Natural log of the complex gamma function. Its phase is in radians. |
| `rm_fftlog_reciprocal_center` | `reciprocalCenter(double center, double offset)` | `double`: Center of the partner grid, in reciprocal center units. |
| `rm_fftlog_low_ringing_offset` | `lowRingingOffset(double mu, double bias, double dln, double initial)` | `double`: Low-ringing offset in natural log units. |
| `rm_fftlog_fht_scratch_len` | `fhtScratchLen(long n)` | `long`: Complex scratch item count. |
| `rm_fftlog_new` | `newComplex(double re, double im)` | `Complex`: Complex value from its real and imaginary parts. |
| `rm_fftlog_from_f64` | `fromF64(double v)` | `double`: Convert a double to the chosen precision. |
| `rm_fftlog_to_f64` | `toF64(double v)` | `double`: Convert the chosen precision to double. |
| `rm_fftlog_is_finite` | `isFinite(double v)` | `boolean`: True if the value is finite. |
| `rm_fftlog_ln` | `ln(double v)` | `double`: Natural logarithm of the value. |
| `rm_fftlog_atan2` | `atan2(double v, double x)` | `double`: Angle of (x, v), in radians. |
| `rm_fftlog_hypot` | `hypot(double v, double y)` | `double`: Length of (v, y), in input units. |
| `rm_fftlog_log_grid` | `logGrid(double center, double dln, int n)` | `double[]`: Logarithmic grid around center, in center units. |
| `rm_fftlog_coefficients` | `coefficients(double mu, double bias, long n, double dln, double offset)` | `Complex[]`: FFTLog coefficients, with n / 2 + 1 complex items. |
| `rm_fftlog_fht` | `fht(double[] a, double mu, double dln, double offset, double bias)` | `double[]`: Forward Hankel transform of real log-grid samples. |
| `rm_fftlog_ifht` | `ifht(double[] a, double mu, double dln, double offset, double bias)` | `double[]`: Inverse Hankel transform, with the same grid parameters. |
| `rm_fftlog_ln_gamma_f32` | `lnGamma(ComplexF32 z)` | `ComplexF32`: Natural log of the complex gamma function. Its phase is in radians. |
| `rm_fftlog_reciprocal_center_f32` | `reciprocalCenter(float center, float offset)` | `float`: Center of the partner grid, in reciprocal center units. |
| `rm_fftlog_low_ringing_offset_f32` | `lowRingingOffset(float mu, float bias, float dln, float initial)` | `float`: Low-ringing offset in natural log units. |
| `rm_fftlog_fht_scratch_len_f32` | `fhtScratchLenF32(long n)` | `long`: Complex scratch item count. |
| `rm_fftlog_new_f32` | `newComplex(float re, float im)` | `ComplexF32`: Complex value from its real and imaginary parts. |
| `rm_fftlog_from_f64_f32` | `fromF64F32(double v)` | `float`: Convert a double to the chosen precision. |
| `rm_fftlog_to_f64_f32` | `toF64(float v)` | `double`: Convert the chosen precision to double. |
| `rm_fftlog_is_finite_f32` | `isFinite(float v)` | `boolean`: True if the value is finite. |
| `rm_fftlog_ln_f32` | `ln(float v)` | `float`: Natural logarithm of the value. |
| `rm_fftlog_atan2_f32` | `atan2(float v, float x)` | `float`: Angle of (x, v), in radians. |
| `rm_fftlog_hypot_f32` | `hypot(float v, float y)` | `float`: Length of (v, y), in input units. |
| `rm_fftlog_log_grid_f32` | `logGrid(float center, float dln, int n)` | `float[]`: Logarithmic grid around center, in center units. |
| `rm_fftlog_coefficients_f32` | `coefficients(float mu, float bias, long n, float dln, float offset)` | `ComplexF32[]`: FFTLog coefficients, with n / 2 + 1 complex items. |
| `rm_fftlog_fht_f32` | `fht(float[] a, float mu, float dln, float offset, float bias)` | `float[]`: Forward Hankel transform of real log-grid samples. |
| `rm_fftlog_ifht_f32` | `ifht(float[] a, float mu, float dln, float offset, float bias)` | `float[]`: Inverse Hankel transform, with the same grid parameters. |
| `rm_fftlog_spherical_bessel` | `sphericalBessel(double[] a, double mu, double dln, double offset, double bias)` | `double[]`: Spherical transform of real log-grid samples, in sample units. |
| `rm_fftlog_ispherical_bessel` | `isphericalBessel(double[] a, double mu, double dln, double offset, double bias)` | `double[]`: Inverse spherical transform, in sample units. |
| `rm_fftlog_spherical_bessel_f32` | `sphericalBessel(float[] a, float mu, float dln, float offset, float bias)` | `float[]`: Spherical transform of real log-grid samples, in sample units. |
| `rm_fftlog_ispherical_bessel_f32` | `isphericalBessel(float[] a, float mu, float dln, float offset, float bias)` | `float[]`: Inverse spherical transform, in sample units. |
| `rm_fftlog_mellin_scratch_len` | `mellinScratchLen(long n)` | `long`: Complex scratch item count. |
| `rm_fftlog_fht_u_scratch_len` | `fhtUScratchLen(long n)` | `long`: Complex scratch item count. |
| `rm_fftlog_fht_u` | `fhtU(double[] a, double[] stdDev, double mu, double dln, double offset, double bias)` | `RealUncertainty`: Transform values and independent output uncertainties. |
| `rm_fftlog_ifht_u` | `ifhtU(double[] a, double[] stdDev, double mu, double dln, double offset, double bias)` | `RealUncertainty`: Transform values and independent output uncertainties. |
| `rm_fftlog_spherical_bessel_u` | `sphericalBesselU(double[] a, double[] stdDev, double mu, double dln, double offset, double bias)` | `RealUncertainty`: Transform values and independent output uncertainties. |
| `rm_fftlog_ispherical_bessel_u` | `isphericalBesselU(double[] a, double[] stdDev, double mu, double dln, double offset, double bias)` | `RealUncertainty`: Transform values and independent output uncertainties. |
| `rm_fftlog_mellin` | `mellin(double[] a, double dln, double c)` | `Complex[]`: Mellin sum of real log-grid samples, in sample units. |
| `rm_fftlog_mellin_u` | `mellinU(double[] a, double[] stdDev, double dln, double c)` | `MellinUncertainty`: Transform values and independent output uncertainties. |
| `rm_fftlog_inverse_mellin` | `inverseMellin(Complex[] a, double dln, double c)` | `double[]`: Inverse Mellin sum, returning real samples in sample units. |
| `rm_fftlog_amplitude_phase_std` | `amplitudePhaseStd(double re, double im, double varRe, double varIm, double cov)` | `double[]`: Amplitude and phase standard uncertainties, in sample units and radians. |
| `rm_fftlog_mellin_scratch_len_f32` | `mellinScratchLenF32(long n)` | `long`: Complex scratch item count. |
| `rm_fftlog_fht_u_scratch_len_f32` | `fhtUScratchLenF32(long n)` | `long`: Complex scratch item count. |
| `rm_fftlog_fht_u_f32` | `fhtU(float[] a, float[] stdDev, float mu, float dln, float offset, float bias)` | `RealUncertaintyF32`: Transform values and independent output uncertainties. |
| `rm_fftlog_ifht_u_f32` | `ifhtU(float[] a, float[] stdDev, float mu, float dln, float offset, float bias)` | `RealUncertaintyF32`: Transform values and independent output uncertainties. |
| `rm_fftlog_spherical_bessel_u_f32` | `sphericalBesselU(float[] a, float[] stdDev, float mu, float dln, float offset, float bias)` | `RealUncertaintyF32`: Transform values and independent output uncertainties. |
| `rm_fftlog_ispherical_bessel_u_f32` | `isphericalBesselU(float[] a, float[] stdDev, float mu, float dln, float offset, float bias)` | `RealUncertaintyF32`: Transform values and independent output uncertainties. |
| `rm_fftlog_mellin_f32` | `mellin(float[] a, float dln, float c)` | `ComplexF32[]`: Mellin sum of real log-grid samples, in sample units. |
| `rm_fftlog_mellin_u_f32` | `mellinU(float[] a, float[] stdDev, float dln, float c)` | `MellinUncertaintyF32`: Transform values and independent output uncertainties. |
| `rm_fftlog_inverse_mellin_f32` | `inverseMellin(ComplexF32[] a, float dln, float c)` | `float[]`: Inverse Mellin sum, returning real samples in sample units. |
| `rm_fftlog_amplitude_phase_std_f32` | `amplitudePhaseStd(float re, float im, float varRe, float varIm, float cov)` | `float[]`: Amplitude and phase standard uncertainties, in sample units and radians. |
| `rm_fftlog_hankel_ogata_nodes` | `hankelOgataNodes(int nu, double k, long n, double h)` | `double[]`: Ogata sample positions, in reciprocal k units. |
| `rm_fftlog_hankel_ogata` | `hankelOgata(double[] a, int nu, double k, long n, double h)` | `double[]`: Ogata integral and truncation estimate, in sample times squared coordinate units. |

## Release notes

Initial Java binding. Includes both precisions, uncertainty results, Ogata callbacks,
C error details, loader selection, fixture replay and concurrent call tests.

## Technical notes

### Tests

Run `tools/gate.sh` from the source tree. It requires `javac`, `java`, `javadoc` and `gcc`.
The plain Java programs replay the fixtures, compare every symbol with direct C calls,
check errors and callbacks, and call the transform from four threads.
The gate also compiles with `--release 22 -Xlint:all -Werror` and checks all Javadoc.

[Source and release history](https://github.com/ricemath/ricemath-fftlog/tree/main/java).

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
