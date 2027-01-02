# ricemath-fftlog for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-fftlog/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fftlog/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fftlog/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fftlog/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fftlog/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fftlog/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fftlog/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fftlog/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fftlog/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fftlog/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fftlog/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fftlog/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fftlog/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-fftlog/blob/main/blood/README.md)

Fast Hankel transforms on a logarithmic grid, in single or double precision.
Use a spherical kernel, a Mellin transform, or an Ogata integral for one point.
The uncertainty methods give output error bars from independent sample errors.
The assembly is `RiceMath.Fftlog` for `net10.0`. It has no third-party package.
The package name is `RiceMath.Fftlog`.

## Install

If the registry does not have this version, build it from the source: Rust, Cargo and the .NET 10 SDK are required. Run these commands in a copy of this repository:

```sh
cargo build --release -p ricemath-fftlog-capi
dotnet build csharp/src/RiceMath.Fftlog.csproj
dotnet add reference csharp/src/RiceMath.Fftlog.csproj
```

Run the last command in the folder of your own project, and give it the full path of the project file.
Then set the environment variable `RICEMATH_FFTLOG_LIB` to the full path of the C library.
The C library file is in `target/release/`. Its name is
`libricemath_fftlog_capi.so` on Linux, `libricemath_fftlog_capi.dylib` on macOS and
`ricemath_fftlog_capi.dll` on Windows.

Install version 0.1.0 with this command:

```sh
dotnet add package RiceMath.Fftlog
```

The package has the C library in `runtimes/<rid>/native/` for these platforms:
`linux-x64`, `linux-arm64`, `osx-x64`, `osx-arm64` and `win-x64`.
It has no package dependency.

The loader uses the first source that works:

1. The file named by the environment variable `RICEMATH_FFTLOG_LIB`.
2. The library of the package, in `runtimes/<rid>/native/` or next to the assembly.
3. The system search path.

When none works, the error names `RICEMATH_FFTLOG_LIB` and the expected file name.

## Example

Save this complete program as `Program.cs`. It makes a grid, runs a transform and shows one error.

```csharp
using System;
using System.Linq;
using RiceMath.Fftlog;

double[] grid = Fftlog.LogGrid(1.0, 0.25, 4);
double[] transform = Fftlog.Fht([1, 2, 3, 4], 0.0, 0.25, 0.0, 0.0);
Console.WriteLine("grid: " + string.Join(" ", grid.Select(v => v.ToString("F4"))));
Console.WriteLine("fht: " + string.Join(" ", transform.Select(v => v.ToString("F4"))));
try
{
    Fftlog.LogGrid(-1.0, 0.25, 4);
}
catch (FftlogException error)
{
    Console.WriteLine($"{error.Kind} {error.Argument}: {error.Reason}");
}
```

Output:

```text
grid: 0.6873 0.8825 1.1331 1.4550
fht: 4.3441 1.7500 1.5758 2.3301
Invalid center: must be finite and positive
```

### F#

```fsharp
open RiceMath.Fftlog

let grid = Fftlog.LogGrid(1.0, 0.25, 4)
printfn "%A" grid
let transform = Fftlog.Fht([| 1.0; 2.0; 3.0; 4.0 |], 0.0, 0.25, 0.0, 0.0)
printfn "%A" transform
```

### Visual Basic

```vb
Imports RiceMath.Fftlog

Module Program
    Sub Main()
        Dim data As Double() = {1.0, 2.0, 3.0, 4.0}
        Dim transform As Double() = Fftlog.Fht(data, 0.0, 0.25, 0.0, 0.0)
        Console.WriteLine(String.Join(" ", transform))
    End Sub
End Module
```

## How to read an error

Each method that the C library rejects throws one `FftlogException`. It has three fields:

- `Kind`: `Invalid` (an argument breaks a rule), `Length` (a buffer has the wrong length),
  `Overflow` (a size does not fit), `Null` (a required address is null) or `Internal`.
- `Argument`: the name of the argument that failed, for example `center`.
- `Reason`: the rule that it broke, for example `must be finite and positive`.

The program does not stop. Catch the exception and read the fields. A status number of the C library never reaches you.

```csharp
try
{
    Fftlog.LogGrid(-1.0, 0.25, 4);
}
catch (FftlogException error) when (error.Kind == FftlogErrorKind.Invalid)
{
    Console.WriteLine(error.Argument); // center
}
```

## Functions

Methods are static members of `Fftlog`. Each method with a `double` form has a `float` overload for the `_f32` form of the C function.
A slice is a `ReadOnlySpan<double>` or `ReadOnlySpan<float>`; an array converts to it. Results are new arrays.
The methods make the work buffers for you, so the `scratch` and `work` arguments of the C functions do not appear.
The uncertainty methods end in `U`: C# optional arguments cannot change the result type, so `FhtU` is a separate method, as `fht_u` is in the C library.
The methods are safe to call from several threads at once.

Unavailable: `rm_fftlog_ln_gamma_batch`. Table batches with caller-owned results are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms.
Unavailable: `rm_fftlog_reciprocal_center_batch`. Table batches with caller-owned results are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms.
Unavailable: `rm_fftlog_low_ringing_offset_batch`. Table batches with caller-owned results are exposed in Rust, C and Python. This binding uses scalar calls or whole-array transforms.
The method that takes a `Func<double, double>` calls it before the C call. An exception from it is thrown again unchanged.

- `rm_fftlog_ln_gamma` and `rm_fftlog_ln_gamma_f32`: `LnGamma(z)`. Logarithm of the gamma function of a complex number `z`. Result: a `Complex`. The `float` overload is the `_f32` form.
- `rm_fftlog_reciprocal_center` and `rm_fftlog_reciprocal_center_f32`: `ReciprocalCenter(center, offset)`. Centre of the partner grid, from the centre `center` (above 0, in your x units) and the `offset` (log units). Result: one number, in 1/x units. The `float` overload is the `_f32` form.
- `rm_fftlog_low_ringing_offset` and `rm_fftlog_low_ringing_offset_f32`: `LowRingingOffset(mu, bias, dln, initial)`. Offset that gives little ringing, near `initial`. `mu` is the order, `bias` the power-law bias, `dln` the grid step in natural-log units. Result: the offset. The `float` overload is the `_f32` form.
- `rm_fftlog_fht_scratch_len` and `rm_fftlog_fht_scratch_len_f32`: `FhtScratchLen(n)`. Number of work items that `fht` needs for `n` samples. The C# methods make the work buffer for you. The `float` overload is the `_f32` form.
- `rm_fftlog_new` and `rm_fftlog_new_f32`: `NewComplex(re, im)`. Make a complex number after the C library checks both parts are finite. The `float` overload is the `_f32` form.
- `rm_fftlog_from_f64` and `rm_fftlog_from_f64_f32`: `FromF64(v)`. Convert a double to the chosen precision. In the `_f32` form the method is `FromF64F32`. The `float` overload is the `_f32` form.
- `rm_fftlog_to_f64` and `rm_fftlog_to_f64_f32`: `ToF64(v)`. Convert to a double. The `float` overload is the `_f32` form.
- `rm_fftlog_is_finite` and `rm_fftlog_is_finite_f32`: `IsFinite(v)`. `true` when `v` is not NaN and not infinite. The `float` overload is the `_f32` form.
- `rm_fftlog_ln` and `rm_fftlog_ln_f32`: `Ln(v)`. Natural logarithm of `v` (above 0). The `float` overload is the `_f32` form.
- `rm_fftlog_atan2` and `rm_fftlog_atan2_f32`: `Atan2(v, x)`. Angle in radians of the point `(x, v)`. The `float` overload is the `_f32` form.
- `rm_fftlog_hypot` and `rm_fftlog_hypot_f32`: `Hypot(v, y)`. Length of the vector `(v, y)`, in the units of the inputs. The `float` overload is the `_f32` form.
- `rm_fftlog_log_grid` and `rm_fftlog_log_grid_f32`: `LogGrid(center, dln, n)`. The `n` grid points, spaced by `dln` in natural-log units around `center` (above 0). Result: array in x units. The `float` overload is the `_f32` form.
- `rm_fftlog_coefficients` and `rm_fftlog_coefficients_f32`: `Coefficients(mu, bias, n, dln, offset)`. Coefficients of the transform: `n / 2 + 1` complex numbers. Order, bias, step and offset have no unit (log units). The `float` overload is the `_f32` form.
- `rm_fftlog_fht` and `rm_fftlog_fht_f32`: `Fht(a, mu, dln, offset, bias)`. Forward Hankel transform of the samples `a` on a log grid, for all `k` at once. Result: array of the same length as `a`, the convention of `scipy.fft.fht`. The `float` overload is the `_f32` form.
- `rm_fftlog_ifht` and `rm_fftlog_ifht_f32`: `Ifht(a, mu, dln, offset, bias)`. The inverse of `Fht`. Same inputs, same result length. The `float` overload is the `_f32` form.
- `rm_fftlog_spherical_bessel` and `rm_fftlog_spherical_bessel_f32`: `SphericalBessel(a, mu, dln, offset, bias)`. Transform with a spherical kernel (for example in three dimensions). Result: array of the same length as `a`. The `float` overload is the `_f32` form.
- `rm_fftlog_ispherical_bessel` and `rm_fftlog_ispherical_bessel_f32`: `IsphericalBessel(a, mu, dln, offset, bias)`. The inverse of `SphericalBessel`. The `float` overload is the `_f32` form.
- `rm_fftlog_mellin_scratch_len` and `rm_fftlog_mellin_scratch_len_f32`: `MellinScratchLen(n)`. Number of work items that the Mellin methods need for `n` samples. The C# methods make the work buffer for you. The `float` overload is the `_f32` form.
- `rm_fftlog_fht_u_scratch_len` and `rm_fftlog_fht_u_scratch_len_f32`: `FhtUScratchLen(n)`. Number of work items that the uncertainty methods need for `n` samples. The C# methods make the work buffer for you. The `float` overload is the `_f32` form.
- `rm_fftlog_fht_u` and `rm_fftlog_fht_u_f32`: `FhtU(a, stdDev, mu, dln, offset, bias)`. `Fht` with the standard uncertainty `stdDev` of each sample (same units as `a`). Result: `RealUncertainty` with `Values` and `StdDev`. The `float` overload is the `_f32` form.
- `rm_fftlog_ifht_u` and `rm_fftlog_ifht_u_f32`: `IfhtU(a, stdDev, mu, dln, offset, bias)`. `Ifht` with uncertainty. Result: `RealUncertainty`. The `float` overload is the `_f32` form.
- `rm_fftlog_spherical_bessel_u` and `rm_fftlog_spherical_bessel_u_f32`: `SphericalBesselU(a, stdDev, mu, dln, offset, bias)`. `SphericalBessel` with uncertainty. Result: `RealUncertainty`. The `float` overload is the `_f32` form.
- `rm_fftlog_ispherical_bessel_u` and `rm_fftlog_ispherical_bessel_u_f32`: `IsphericalBesselU(a, stdDev, mu, dln, offset, bias)`. `IsphericalBessel` with uncertainty. Result: `RealUncertainty`. The `float` overload is the `_f32` form.
- `rm_fftlog_mellin` and `rm_fftlog_mellin_f32`: `Mellin(a, dln, c)`. Mellin transform of the samples `a`; `c` is the real part of the exponent. Result: array of `Complex`, one for each sample. The `float` overload is the `_f32` form.
- `rm_fftlog_mellin_u` and `rm_fftlog_mellin_u_f32`: `MellinU(a, stdDev, dln, c)`. `Mellin` with uncertainty. Result: `MellinUncertainty` with `Values` and `Covariance` (three numbers for each value: variance of the real part, variance of the imaginary part, covariance). The `float` overload is the `_f32` form.
- `rm_fftlog_inverse_mellin` and `rm_fftlog_inverse_mellin_f32`: `InverseMellin(a, dln, c)`. The inverse of `Mellin`. Input: array of `Complex`. Result: real array. The `float` overload is the `_f32` form.
- `rm_fftlog_amplitude_phase_std` and `rm_fftlog_amplitude_phase_std_f32`: `AmplitudePhaseStd(re, im, varRe, varIm, cov)`. Standard uncertainty of the amplitude and of the phase (radians) of a complex value with the given variances and covariance. Result: `AmplitudePhaseStd` with `Amplitude` and `Phase`. The `float` overload is the `_f32` form.
- `rm_fftlog_hankel_ogata_nodes`: `HankelOgataNodes(nu, k, n, h)`. The `n` quadrature positions for order `nu` (integer, 0 or more), wave number `k` (above 0) and step `h` (above 0). Result: array.
- `rm_fftlog_hankel_ogata`: `HankelOgata(a, nu, k, n, h)`. The Hankel integral for one `k`, from the values `a` of your function at the nodes. Result: `OgataResult` with `Value` and `Truncation` (error estimate). A second overload takes a `Func<double, double>` and calls it at each node.

## Release notes

- 0.1.0: first version. All 56 functions of the C header, both precisions, the uncertainty methods and the Ogata integral.

[Source and release history](https://github.com/ricemath/ricemath-fftlog/tree/main/csharp).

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
