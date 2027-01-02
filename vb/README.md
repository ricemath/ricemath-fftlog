# ricemath-fftlog for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-fftlog/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fftlog/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fftlog/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fftlog/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fftlog/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fftlog/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fftlog/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fftlog/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fftlog/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fftlog/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fftlog/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fftlog/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fftlog/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-fftlog/blob/main/blood/README.md)

Fast Hankel transforms on a logarithmic grid, in single or double precision.
Use a spherical kernel, a Mellin transform, or an Ogata integral for one point.
The uncertainty functions give output error bars from independent sample errors.
This page is for VB.NET with .NET 10 or newer. The package is the assembly `RiceMath.Fftlog` of the C# package: Visual Basic calls it with no second wrapper.
VBA in Office is not covered. For Excel, use the [Excel page](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/excel.md).
## Install

If the registry does not have this version, build it from the source. Rust, Cargo and the .NET 10 SDK are required. Run these commands in a copy of this repository:

```sh
cargo build --release -p ricemath-fftlog-capi
dotnet build csharp/src/RiceMath.Fftlog.csproj
```

In your project file, add a project reference to `csharp/src/RiceMath.Fftlog.csproj`. Give the full path:

```xml
<ItemGroup>
  <ProjectReference Include="/full/path/to/csharp/src/RiceMath.Fftlog.csproj" />
</ItemGroup>
```

Then set the environment variable `RICEMATH_FFTLOG_LIB` to the full path of the built C library.
The file is in `target/release/`. Its name is `libricemath_fftlog_capi.so` on Linux,
`libricemath_fftlog_capi.dylib` on macOS and `ricemath_fftlog_capi.dll` on Windows.
When the library is not found, the error names `RICEMATH_FFTLOG_LIB` and the expected file name.

## Example

Save this complete program as `Program.vb`. It makes a grid, runs a transform and shows one error.

```vb
Imports System
Imports System.Collections.Generic
Imports System.Globalization
Imports RiceMath.Fftlog

Module Program
    Function Show(values As Double()) As String
        Dim parts As New List(Of String)
        For Each v As Double In values
            parts.Add(v.ToString("F4", CultureInfo.InvariantCulture))
        Next
        Return String.Join(" ", parts)
    End Function

    Sub Main()
        Dim grid As Double() = Fftlog.LogGrid(1.0, 0.25, 4)
        Dim data As Double() = {1.0, 2.0, 3.0, 4.0}
        Dim transform As Double() = Fftlog.Fht(data, 0.0, 0.25, 0.0, 0.0)
        Console.WriteLine("grid: " & Show(grid))
        Console.WriteLine("fht: " & Show(transform))
        Try
            Fftlog.LogGrid(-1.0, 0.25, 4)
        Catch failure As FftlogException
            Console.WriteLine("{0} {1}: {2}", failure.Kind, failure.Argument, failure.Reason)
        End Try
    End Sub
End Module
```

Output:

```text
grid: 0.6873 0.8825 1.1331 1.4550
fht: 4.3441 1.7500 1.5758 2.3301
Invalid center: must be finite and positive
```

## How to read an error

Each function that the C library rejects throws one `FftlogException`. It has three fields:

- `Kind`: `Invalid` (an argument breaks a rule), `Length` (a buffer has the wrong length),
  `Overflow` (a size does not fit), `Null` (a required address is null) or `Internal`.
- `Argument`: the name of the argument that failed, for example `center`.
- `Reason`: the rule that it broke, for example `must be finite and positive`.

The program does not stop. Catch the exception and read the fields:

```vb
Try
    Fftlog.LogGrid(-1.0, 0.25, 4)
Catch failure As FftlogException When failure.Kind = FftlogErrorKind.Invalid
    Console.WriteLine(failure.Argument) ' center
End Try
```

## How to read a result with a standard deviation

The functions that end in `U` take the standard deviation of each sample, in the units of the samples.
`FhtU`, `IfhtU`, `SphericalBesselU` and `IsphericalBesselU` return a `RealUncertainty`.
It has `Values` and `StdDev`. Each `StdDev` item belongs to the `Values` item at the same index.
`MellinU` returns a `MellinUncertainty`. It has `Values` and `Covariance`.
`Covariance` has three numbers for each value: the variance of the real part, the variance of the imaginary part, and the covariance.
`AmplitudePhaseStd` returns the standard deviation of the amplitude and of the phase (radians).
`HankelOgata` returns an `OgataResult`. Its `Truncation` field is an error estimate.

```vb
Dim result As RealUncertainty = Fftlog.FhtU(data, sd, 0.0, 0.25, 0.0, 0.0)
Console.WriteLine(result.Values(0) & " +/- " & result.StdDev(0))
```

## Functions

Functions are shared members of `Fftlog`. Each function with a `Double` form has a `Single` overload for the `_f32` form of the C function.
The functions make the work buffers for you. They are safe to call from several threads at once.
The scalar functions and whole-array transforms of the C header are available.
Table batch calls with caller-owned results are exposed in Rust, C and Python. The same table is on the [C# page](https://github.com/ricemath/ricemath-fftlog/blob/main/csharp/README.md).

| Function | C function | What it does |
|---|---|---|
| `LnGamma(z)` | `rm_fftlog_ln_gamma`, `rm_fftlog_ln_gamma_f32` | Logarithm of the gamma function of a complex number `z`. Result: a `Complex`. |
| `ReciprocalCenter(center, offset)` | `rm_fftlog_reciprocal_center`, `rm_fftlog_reciprocal_center_f32` | Centre of the partner grid, from the centre `center` (above 0, in your x units) and the `offset` (log units). Result: one number, in 1/x units. |
| `LowRingingOffset(mu, bias, dln, initial)` | `rm_fftlog_low_ringing_offset`, `rm_fftlog_low_ringing_offset_f32` | Offset that gives little ringing, near `initial`. `mu` is the order, `bias` the power-law bias, `dln` the grid step in natural-log units. Result: the offset. |
| `FhtScratchLen(n)` | `rm_fftlog_fht_scratch_len`, `rm_fftlog_fht_scratch_len_f32` | Number of work items that `fht` needs for `n` samples. |
| `NewComplex(re, im)` | `rm_fftlog_new`, `rm_fftlog_new_f32` | Make a complex number after the C library checks both parts are finite. |
| `FromF64(v)` | `rm_fftlog_from_f64`, `rm_fftlog_from_f64_f32` | Convert a double to the chosen precision. In the `_f32` form the method is `FromF64F32`. |
| `ToF64(v)` | `rm_fftlog_to_f64`, `rm_fftlog_to_f64_f32` | Convert to a double. |
| `IsFinite(v)` | `rm_fftlog_is_finite`, `rm_fftlog_is_finite_f32` | `true` when `v` is not NaN and not infinite. |
| `Ln(v)` | `rm_fftlog_ln`, `rm_fftlog_ln_f32` | Natural logarithm of `v` (above 0). |
| `Atan2(v, x)` | `rm_fftlog_atan2`, `rm_fftlog_atan2_f32` | Angle in radians of the point `(x, v)`. |
| `Hypot(v, y)` | `rm_fftlog_hypot`, `rm_fftlog_hypot_f32` | Length of the vector `(v, y)`, in the units of the inputs. |
| `LogGrid(center, dln, n)` | `rm_fftlog_log_grid`, `rm_fftlog_log_grid_f32` | The `n` grid points, spaced by `dln` in natural-log units around `center` (above 0). Result: array in x units. |
| `Coefficients(mu, bias, n, dln, offset)` | `rm_fftlog_coefficients`, `rm_fftlog_coefficients_f32` | Coefficients of the transform: `n / 2 + 1` complex numbers. Order, bias, step and offset have no unit (log units). |
| `Fht(a, mu, dln, offset, bias)` | `rm_fftlog_fht`, `rm_fftlog_fht_f32` | Forward Hankel transform of the samples `a` on a log grid, for all `k` at once. Result: array of the same length as `a`, the convention of `scipy.fft.fht`. |
| `Ifht(a, mu, dln, offset, bias)` | `rm_fftlog_ifht`, `rm_fftlog_ifht_f32` | The inverse of `Fht`. Same inputs, same result length. |
| `SphericalBessel(a, mu, dln, offset, bias)` | `rm_fftlog_spherical_bessel`, `rm_fftlog_spherical_bessel_f32` | Transform with a spherical kernel (for example in three dimensions). Result: array of the same length as `a`. |
| `IsphericalBessel(a, mu, dln, offset, bias)` | `rm_fftlog_ispherical_bessel`, `rm_fftlog_ispherical_bessel_f32` | The inverse of `SphericalBessel`. |
| `MellinScratchLen(n)` | `rm_fftlog_mellin_scratch_len`, `rm_fftlog_mellin_scratch_len_f32` | Number of work items that the Mellin methods need for `n` samples. |
| `FhtUScratchLen(n)` | `rm_fftlog_fht_u_scratch_len`, `rm_fftlog_fht_u_scratch_len_f32` | Number of work items that the uncertainty methods need for `n` samples. |
| `FhtU(a, stdDev, mu, dln, offset, bias)` | `rm_fftlog_fht_u`, `rm_fftlog_fht_u_f32` | `Fht` with the standard uncertainty `stdDev` of each sample (same units as `a`). Result: `RealUncertainty` with `Values` and `StdDev`. |
| `IfhtU(a, stdDev, mu, dln, offset, bias)` | `rm_fftlog_ifht_u`, `rm_fftlog_ifht_u_f32` | `Ifht` with uncertainty. Result: `RealUncertainty`. |
| `SphericalBesselU(a, stdDev, mu, dln, offset, bias)` | `rm_fftlog_spherical_bessel_u`, `rm_fftlog_spherical_bessel_u_f32` | `SphericalBessel` with uncertainty. Result: `RealUncertainty`. |
| `IsphericalBesselU(a, stdDev, mu, dln, offset, bias)` | `rm_fftlog_ispherical_bessel_u`, `rm_fftlog_ispherical_bessel_u_f32` | `IsphericalBessel` with uncertainty. Result: `RealUncertainty`. |
| `Mellin(a, dln, c)` | `rm_fftlog_mellin`, `rm_fftlog_mellin_f32` | Mellin transform of the samples `a`; `c` is the real part of the exponent. Result: array of `Complex`, one for each sample. |
| `MellinU(a, stdDev, dln, c)` | `rm_fftlog_mellin_u`, `rm_fftlog_mellin_u_f32` | `Mellin` with uncertainty. Result: `MellinUncertainty` with `Values` and `Covariance` (three numbers for each value: variance of the real part, variance of the imaginary part, covariance). |
| `InverseMellin(a, dln, c)` | `rm_fftlog_inverse_mellin`, `rm_fftlog_inverse_mellin_f32` | The inverse of `Mellin`. Input: array of `Complex`. Result: real array. |
| `AmplitudePhaseStd(re, im, varRe, varIm, cov)` | `rm_fftlog_amplitude_phase_std`, `rm_fftlog_amplitude_phase_std_f32` | Standard uncertainty of the amplitude and of the phase (radians) of a complex value with the given variances and covariance. Result: `AmplitudePhaseStd` with `Amplitude` and `Phase`. |
| `HankelOgataNodes(nu, k, n, h)` | `rm_fftlog_hankel_ogata_nodes` | The `n` quadrature positions for order `nu` (integer, 0 or more), wave number `k` (above 0) and step `h` (above 0). Result: array. |
| `HankelOgata(a, nu, k, n, h)` | `rm_fftlog_hankel_ogata` | The Hankel integral for one `k`, from the values `a` of your function at the nodes. Result: `OgataResult` with `Value` and `Truncation` (error estimate). A second overload takes a `Func<double, double>` and calls it at each node. |

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fftlog/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fftlog/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
