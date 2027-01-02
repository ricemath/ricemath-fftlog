# ricemath-fftlog for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-fftlog/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fftlog/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fftlog/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fftlog/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fftlog/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fftlog/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fftlog/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fftlog/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fftlog/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fftlog/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fftlog/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fftlog/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fftlog/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-fftlog/blob/main/blood/README.md)

Fast Hankel transforms on a logarithmic grid, in single or double precision.
Use a spherical kernel, a Mellin transform, or an Ogata integral for one point.
The uncertainty methods give output error bars from independent sample errors.
The package is PHP 8.2 or later with the `ffi` extension. It calls the C library of this project.
There is no other PHP package.

## Install

If the registry does not have this version, use the source tree.

1. Copy the `php/` folder of the source tree to your project.
2. Build the C library with Cargo. Rust and Cargo are required.
3. Use a Composer path repository, or load the classes with `php/src/autoload.php`.

```sh
cargo build --release -p ricemath-fftlog-capi
```

On Linux the library is `target/release/libricemath_fftlog_capi.so`.
On macOS it is `libricemath_fftlog_capi.dylib`. On Windows it is `ricemath_fftlog_capi.dll`.

This is a Composer path repository. Put it in the `composer.json` of your project, then run
`composer update`. The folder name is the folder that you copied:

```json
{
    "repositories": [{"type": "path", "url": "php"}],
    "require": {"ricemath/fftlog": "*@dev"}
}
```

The loader uses the first source that works, in this order:

1. The file named by the environment variable `RICEMATH_FFTLOG_LIB`.
   When this variable is set and the file fails to load, the loader stops with an error.
2. The file in the `lib/` folder of the package (`php/lib/`).
3. The system search of your operating system, for the library file name.

When no source works, the error names each place that was tried.

### The `ffi.enable` setting

PHP allows FFI in the command line only when `ffi.enable` is `1` (or `true`).
The default value is `preload`. In the default setting a web server cannot load the library
from a request. A command line program must run with `php -d ffi.enable=1`.

For a web server, preload the library. Make a header file that has the scope and the library path
before the declarations, and a preload script:

```sh
{ printf '#define FFI_SCOPE "ricemath_fftlog"\n#define FFI_LIB "/absolute/path/to/libricemath_fftlog_capi.so"\n'; \
  cat php/src/declarations.h; } > /etc/php/ricemath_fftlog.h
```

```php
<?php
// Name this script in opcache.preload, and set ffi.enable=preload.
FFI::load('/etc/php/ricemath_fftlog.h');
```

When `ffi.enable` is `preload`, the package uses the preloaded scope. It does not read
`RICEMATH_FFTLOG_LIB`.

## Example

Save this complete program as `example.php`. Run it from the root of the source tree
(the folder with `php/`). With Composer, use `require 'vendor/autoload.php';` instead of the first
`require` line.

```php
<?php

declare(strict_types=1);

require 'php/src/autoload.php';

use RiceMath\Fftlog\Fftlog;
use RiceMath\Fftlog\FftlogException;

printf("%.1f\n", Fftlog::hypot(3.0, 4.0));
echo implode(' ', array_map(fn (float $x): string => sprintf('%.6f', $x), Fftlog::logGrid(1.0, 0.5, 3))), "\n";
$result = Fftlog::fhtU([1.0, 2.0, 3.0, 4.0], [0.1], 0.0, 0.25, 0.0, 0.0);
printf("%.6f +- %.6f\n", $result->values[0], $result->stdDev[0]);
try {
    Fftlog::logGrid(-1.0, 0.5, 4);
} catch (FftlogException $error) {
    echo $error->kind->name, ' ', $error->argument, ' ', $error->reason, "\n";
}
```

Run on Linux:

```sh
RICEMATH_FFTLOG_LIB="$PWD/target/release/libricemath_fftlog_capi.so" php -d ffi.enable=1 example.php
```

Output:

```text
5.0
0.606531 1.000000 1.648721
4.344066 +- 0.098057
Invalid center must be finite and positive
```

## How to read an error

`FftlogException` extends `RuntimeException`. It has three read-only fields:
`kind`, `argument` and `reason`. The `kind` is a value of the enum `Kind`:
`Invalid`, `Length`, `Overflow`, `Null` or `Internal`. These are the five C error kinds.
`Library` means that the loader did not find the C library. The `argument` and `reason`
fields hold the strings of the C error detail. The message is `kind: argument: reason`.
The example above shows an invalid grid center. Catch the error and correct the named argument.
No C status number is returned to your program.
An array that has a value that is not a number gives `Invalid` with the argument name.

## Values and units

An `array` in this table is a list of numbers (`float` or `int`), and a result `list of float`
is a PHP array. Complex values use the readonly class `Complex` with the properties `re` and `im`.
Single precision methods end in `F32`. They take and return PHP floats.
The C library rounds the input to a 32-bit float, and the result has a 32-bit float value.
PHP has no overload, so a function with a `_f32` form has two methods.
PHP reserves `new`, so the wrapper of `rm_fftlog_new` is `newComplex`.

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

## How to read a result with a standard deviation

The methods with `U` in the name (`fhtU`, `ifhtU`, `sphericalBesselU`, `isphericalBesselU`, `mellinU`)
take a second list `stdDev`. It holds one standard deviation for each sample, in sample units.
Each value must be finite and not negative. A list of one value is used for every sample.
The method returns a readonly object.

- `RealUncertainty` has `values` and `stdDev`. Each `stdDev[j]` is the standard deviation of
  `values[j]`, in output units. The errors of the samples are independent. The `values` are the
  same as the result of the method with no `U`, bit for bit.
- `MellinUncertainty` has `values` (a list of `Complex`) and `covariance`. The `covariance`
  is a flat list of triples `(varRe, varIm, covReIm)`, one triple for each value, in squared
  output units.
- `amplitudePhaseStd` returns `[amplitudeStd, phaseStd]`. The phase value is in radians.
  It gives an error when the value is zero within its uncertainty.

The note: these values are the standard deviations of independent input errors, mapped through the
linear transform. They are not a bound.

Ogata computes `integral_0^inf f(x) J_nu(k*x) x dx`.
`nu` is a nonnegative integer, `k` is positive in inverse coordinate units,
`n` is a positive count and `h` is positive and dimensionless.
`hankelOgataNodes` gives the positions at which to sample a function.
`hankelOgata` takes those samples. `hankelOgataOf` takes a PHP function and calls it at the positions.
Each returns `[integral, truncationEstimate]`, in function times squared coordinate units.
The estimate is not a bound or a standard deviation.
When the PHP function throws, the sampling stops and the same exception reaches the caller.
Ogata supports double precision only.

## Functions

The table lists every C function and its PHP method. The static methods are on the class
`RiceMath\Fftlog\Fftlog`. Buffers, lengths and scratch space are managed by the package.
Scratch methods return a count of complex items. A function with a single precision form
shares one line with it. Each call takes one array.

| C function | PHP method and inputs | Result |
|---|---|---|
| `rm_fftlog_ln_gamma` and `rm_fftlog_ln_gamma_f32` | `lnGamma(Complex $z)`; single precision: `lnGammaF32(...)` with the same inputs | `Complex`: Natural log of the complex gamma function. Its phase is in radians. |
| `rm_fftlog_reciprocal_center` and `rm_fftlog_reciprocal_center_f32` | `reciprocalCenter(float $center, float $offset)`; single precision: `reciprocalCenterF32(...)` with the same inputs | `float`: Center of the partner grid, in reciprocal center units. |
| `rm_fftlog_low_ringing_offset` and `rm_fftlog_low_ringing_offset_f32` | `lowRingingOffset(float $mu, float $bias, float $dln, float $initial)`; single precision: `lowRingingOffsetF32(...)` with the same inputs | `float`: Low-ringing offset in natural log units. |
| `rm_fftlog_fht_scratch_len` and `rm_fftlog_fht_scratch_len_f32` | `fhtScratchLen(int $n)`; single precision: `fhtScratchLenF32(...)` with the same inputs | `int`: Complex scratch item count. |
| `rm_fftlog_new` and `rm_fftlog_new_f32` | `newComplex(float $re, float $im)`; single precision: `newComplexF32(...)` with the same inputs | `Complex`: Complex value from its real and imaginary parts. |
| `rm_fftlog_from_f64` | `fromF64(float $v)` | `float`: Convert a double to the chosen precision. |
| `rm_fftlog_to_f64` | `toF64(float $v)` | `float`: Convert the chosen precision to double. |
| `rm_fftlog_is_finite` and `rm_fftlog_is_finite_f32` | `isFinite(float $v)`; single precision: `isFiniteF32(...)` with the same inputs | `bool`: True if the value is finite. |
| `rm_fftlog_ln` and `rm_fftlog_ln_f32` | `ln(float $v)`; single precision: `lnF32(...)` with the same inputs | `float`: Natural logarithm of the value. |
| `rm_fftlog_atan2` and `rm_fftlog_atan2_f32` | `atan2(float $v, float $x)`; single precision: `atan2F32(...)` with the same inputs | `float`: Angle of (x, v), in radians. |
| `rm_fftlog_hypot` and `rm_fftlog_hypot_f32` | `hypot(float $v, float $y)`; single precision: `hypotF32(...)` with the same inputs | `float`: Length of (v, y), in input units. |
| `rm_fftlog_log_grid` and `rm_fftlog_log_grid_f32` | `logGrid(float $center, float $dln, int $n)`; single precision: `logGridF32(...)` with the same inputs | `list of float`: Logarithmic grid around center, in center units. |
| `rm_fftlog_coefficients` and `rm_fftlog_coefficients_f32` | `coefficients(float $mu, float $bias, int $n, float $dln, float $offset)`; single precision: `coefficientsF32(...)` with the same inputs | `list of Complex`: FFTLog coefficients, with n / 2 + 1 complex items. |
| `rm_fftlog_fht` and `rm_fftlog_fht_f32` | `fht(array $a, float $mu, float $dln, float $offset, float $bias)`; single precision: `fhtF32(...)` with the same inputs | `list of float`: Forward Hankel transform of real log-grid samples. |
| `rm_fftlog_ifht` and `rm_fftlog_ifht_f32` | `ifht(array $a, float $mu, float $dln, float $offset, float $bias)`; single precision: `ifhtF32(...)` with the same inputs | `list of float`: Inverse Hankel transform, with the same grid parameters. |
| `rm_fftlog_from_f64_f32` | `fromF64F32(float $v)` | `float`: Convert a double to the chosen precision. |
| `rm_fftlog_to_f64_f32` | `toF64F32(float $v)` | `float`: Convert the chosen precision to double. |
| `rm_fftlog_spherical_bessel` and `rm_fftlog_spherical_bessel_f32` | `sphericalBessel(array $a, float $mu, float $dln, float $offset, float $bias)`; single precision: `sphericalBesselF32(...)` with the same inputs | `list of float`: Spherical transform of real log-grid samples, in sample units. |
| `rm_fftlog_ispherical_bessel` and `rm_fftlog_ispherical_bessel_f32` | `isphericalBessel(array $a, float $mu, float $dln, float $offset, float $bias)`; single precision: `isphericalBesselF32(...)` with the same inputs | `list of float`: Inverse spherical transform, in sample units. |
| `rm_fftlog_mellin_scratch_len` and `rm_fftlog_mellin_scratch_len_f32` | `mellinScratchLen(int $n)`; single precision: `mellinScratchLenF32(...)` with the same inputs | `int`: Complex scratch item count. |
| `rm_fftlog_fht_u_scratch_len` and `rm_fftlog_fht_u_scratch_len_f32` | `fhtUScratchLen(int $n)`; single precision: `fhtUScratchLenF32(...)` with the same inputs | `int`: Complex scratch item count. |
| `rm_fftlog_fht_u` and `rm_fftlog_fht_u_f32` | `fhtU(array $a, array $stdDev, float $mu, float $dln, float $offset, float $bias)`; single precision: `fhtUF32(...)` with the same inputs | `RealUncertainty`: Transform values and independent output uncertainties. |
| `rm_fftlog_ifht_u` and `rm_fftlog_ifht_u_f32` | `ifhtU(array $a, array $stdDev, float $mu, float $dln, float $offset, float $bias)`; single precision: `ifhtUF32(...)` with the same inputs | `RealUncertainty`: Transform values and independent output uncertainties. |
| `rm_fftlog_spherical_bessel_u` and `rm_fftlog_spherical_bessel_u_f32` | `sphericalBesselU(array $a, array $stdDev, float $mu, float $dln, float $offset, float $bias)`; single precision: `sphericalBesselUF32(...)` with the same inputs | `RealUncertainty`: Transform values and independent output uncertainties. |
| `rm_fftlog_ispherical_bessel_u` and `rm_fftlog_ispherical_bessel_u_f32` | `isphericalBesselU(array $a, array $stdDev, float $mu, float $dln, float $offset, float $bias)`; single precision: `isphericalBesselUF32(...)` with the same inputs | `RealUncertainty`: Transform values and independent output uncertainties. |
| `rm_fftlog_mellin` and `rm_fftlog_mellin_f32` | `mellin(array $a, float $dln, float $c)`; single precision: `mellinF32(...)` with the same inputs | `list of Complex`: Mellin sum of real log-grid samples, in sample units. |
| `rm_fftlog_mellin_u` and `rm_fftlog_mellin_u_f32` | `mellinU(array $a, array $stdDev, float $dln, float $c)`; single precision: `mellinUF32(...)` with the same inputs | `MellinUncertainty`: Transform values and independent output uncertainties. |
| `rm_fftlog_inverse_mellin` and `rm_fftlog_inverse_mellin_f32` | `inverseMellin(array $a, float $dln, float $c)`; single precision: `inverseMellinF32(...)` with the same inputs | `list of float`: Inverse Mellin sum, returning real samples in sample units. |
| `rm_fftlog_amplitude_phase_std` and `rm_fftlog_amplitude_phase_std_f32` | `amplitudePhaseStd(float $re, float $im, float $varRe, float $varIm, float $cov)`; single precision: `amplitudePhaseStdF32(...)` with the same inputs | `list of float`: Amplitude and phase standard uncertainties, in sample units and radians. |
| `rm_fftlog_hankel_ogata_nodes` | `hankelOgataNodes(int $nu, float $k, int $n, float $h)` | `list of float`: Ogata sample positions, in reciprocal k units. |
| `rm_fftlog_hankel_ogata` | `hankelOgata(array $a, int $nu, float $k, int $n, float $h)` | `list of float`: Ogata integral and truncation estimate, in sample times squared coordinate units. |
## Release notes

First release of the PHP package: both precisions, results with a standard deviation, Ogata
integrals with a PHP function, C error details as `FftlogException`, a loader with a clear error,
and tests that replay the data of the C library.

## Technical notes

### Tests

Run `tools/gate.sh` from the source tree. The PHP step is `php/gate.sh`. It needs PHP 8.2 or later
with `ffi`, Rust and a C compiler. The plain PHP programs in `php/tests/` check that each C
function has a PHP method, replay the data of the C library and of the fixtures in `double` and
in `float`, check the errors and the loader, and run the example of this page.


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
