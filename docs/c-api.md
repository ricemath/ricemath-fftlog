# C API

**Languages:** [Rust](https://github.com/ricemath/ricemath-fftlog/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fftlog/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fftlog/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fftlog/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fftlog/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fftlog/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fftlog/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fftlog/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fftlog/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fftlog/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fftlog/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fftlog/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fftlog/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-fftlog/blob/main/blood/README.md)

The C library uses caller-owned buffers. It has no shared error state.
Normal calls allocate no memory. Rust panics are caught and return status 5.
All Rust numerical functions have a C export. Ogata and batch calls use `double` only.
The other numerical functions support `double` and `float`.
The `float` name ends in `_f32`. The other name uses `double`.
The C crate depends only on the root crate. It is not published.

## Build and link

Run these commands from the repository root. They need no network.

```sh
cargo build --offline --locked --release -p ricemath-fftlog-capi
cc -std=c99 -I capi/include capi/examples/grid.c \
  target/release/libricemath_fftlog_capi.a -ldl -lpthread -lm -o target/grid-example
./target/grid-example
```

The build also makes `libricemath_fftlog_capi.so` on Linux.
Use `-L target/release -lricemath_fftlog_capi` to link that library.
The library names itself, not the build folder. A program finds it through an rpath set at link time (`-Wl,-rpath,<folder>`) or through a standard folder after installation.
Other targets use their standard shared library suffix and system link flags.
The header works with C99 and C++11.
Run `python3 -I tools/gen_capi.py` to make the header from the Rust exports.

## Types and buffers

`rm_fftlog_complex` has two `double` fields: `re`, then `im`.
`rm_fftlog_complex_f32` has the same fields as `float`.
Rust `usize` uses C `size_t`. No function uses a 128-bit integer.
There is no generic integer function that needs another integer type.
The sealed `Float` trait is instantiated as `double` and `float`.
Trait operators on `Complex` use ordinary C arithmetic on its two fields.

Each slice is a pointer followed by a length in items, not bytes.
A null pointer is valid only for a zero length slice.
Scalar result pointers must be nonnull.
Storage must be live, initialized, aligned, and valid for the stated length.
Input, result, and work buffers must be disjoint. Overlap returns status 1.
The library checks null pointers, alignment, length overflow, and buffer overlap.
It cannot check whether a nonnull pointer names live storage.
The caller must not access a mutable buffer during a call.
The optional last parameter is a `rm_fftlog_detail *`. It may be null.
A nonnull detail pointer must name exclusive, aligned storage, disjoint from all buffers.
An invalid detail alignment returns status 1 without writing detail.

Each function returns an `int32_t` status. New transform outputs can change on
arithmetic overflow. Ogata node outputs can change on an error.
Extra result items stay unchanged. Work and scratch items may change on an error.
On success, a supplied detail is cleared. On error, it receives the status kind,
the argument or function name, and a reason. Its fixed byte arrays contain UTF-8
and a trailing zero. They do not need a text allocation or a size query.
There is no variable text result function in this crate.

| Status | Header constant | Meaning |
|---|---|---|
| 0 | `RM_FFTLOG_OK` | Success |
| 1 | `RM_FFTLOG_INVALID` | Invalid value, alignment, or overlap |
| 2 | `RM_FFTLOG_LENGTH` | Short buffer or unrepresentable range |
| 3 | `RM_FFTLOG_OVERFLOW` | Result or scratch size does not fit |
| 4 | `RM_FFTLOG_NULL` | Null pointer for a nonempty buffer or scalar result |
| 5 | `RM_FFTLOG_INTERNAL` | Unexpected Rust error or caught panic |

## Functions

The table names each `double` function without its `rm_fftlog_` prefix.
Every row below also has an `_f32` export. The header gives the full signatures.
Float arguments and results use the selected precision except where stated.
All scalar results are written through `out`.

| Name | Inputs and units | Result and rules |
|---|---|---|
| `ln_gamma` | Complex `z`, dimensionless | Complex log gamma. The real part of `z` must be positive. Each part must have magnitude at most 1e6. The imaginary result is continuous from the real axis. |
| `coefficients` | Dimensionless `mu`, `bias`, `dln`, `offset`; count `n`; complex result and work slices | Write `n / 2 + 1` FFTLog coefficients. Both slices need at least that length. Work stages the result before copying. `n` must be positive. |
| `low_ringing_offset` | Dimensionless `mu`, `bias`, `dln`, `initial` | Nearest low-ringing logarithmic offset to `initial`. |
| `fht_scratch_len` | Count `n` as `size_t` | Complex scratch item count as `size_t`. Return overflow when it does not fit. Both precision names return the same count. |
| `fht` | Real input slice `a`; dimensionless `mu`, `dln`, `offset`, `bias`; result and complex scratch slices | Forward transform `A(k) = k integral a(r) J_mu(k r) dr`. Output has the units of `a`. Grid units obey `k_c r_c = exp(offset)`. |
| `ifht` | Same inputs and units as `fht` | Inverse transform with the same parameters. Coefficients must be nonzero. |
| `log_grid` | Positive `center` in grid units; positive dimensionless `dln`; real result slice | Point `j` is `center * exp((j - (n - 1) / 2) * dln)`. The result slice must be nonempty. |
| `reciprocal_center` | Positive `center` in grid units; finite dimensionless `offset` | `exp(offset) / center`, in reciprocal grid units. Result must be finite and positive. |
| `new` | Real `re`, `im` in the same units | Complex value with those parts. This exports `Complex::new`. |
| `from_f64` | `v` always a `double` | Selected float type, with IEEE rounding. This exports `Float::from_f64`. |
| `to_f64` | Selected float `v` | Exact `double` value. This exports `Float::to_f64`. |
| `is_finite` | Selected float `v` | `int32_t` 1 for finite, 0 for NaN or infinity. |
| `ln` | Dimensionless `v` | Natural log, including IEEE NaN and infinity results. |
| `atan2` | `v` and `x` in the same units | Angle in radians for the point `(x, v)`. |
| `hypot` | `v` and `y` in the same units | `sqrt(v*v + y*y)` in those units. |

Coefficient and transform inputs use the Rust rules. `mu` and `bias` must be
finite. Both `(mu + 1 + bias) / 2` and `(mu + 1 - bias) / 2` must be positive
and at most 1e6. `dln` must be positive and finite. Coefficient gamma imaginary
parts must be at most 1e6. `offset` must be finite and give a finite phase product.
Transforms need a nonempty finite input, at least `a_len` result items, and the
scratch length from `fht_scratch_len`. Inverse zero coefficients are invalid.
Arithmetic overflow returns status 3. Coefficients can underflow to zero.
The `Float` helper exports keep IEEE nonfinite results and return success.

## Complete example

This is also `capi/examples/grid.c`.

```c
#include "ricemath_fftlog.h"
#include <stdio.h>

int main(void) {
    double grid[3] = {0.0, 0.0, 0.0};
    rm_fftlog_detail detail = {0};
    int32_t status = rm_fftlog_log_grid(2.0, 0.25, grid, 3, &detail);
    if (status != RM_FFTLOG_OK) {
        return 1;
    }
    printf("%.6f %.6f %.6f\n", grid[0], grid[1], grid[2]);
    return 0;
}
```

Output:

```text
1.557602 2.000000 2.568051
```

## Spectral transforms and uncertainty

The header gives buffer lengths in items. The names below omit `rm_fftlog_`.
All names except Ogata also have an `_f32` form.

| Name | Inputs | Result |
|---|---|---|
| `spherical_bessel` | Real `a`, order `l`, `dln`, `offset`, `bias` | Real spherical transform `k integral a(r) j_l(k r) dr`. |
| `ispherical_bessel` | Same parameters | Real inverse spherical transform. |
| `mellin` | Real `a`, `dln`, `c` | Complex Mellin sum. |
| `inverse_mellin` | Complex `a`, `dln`, `c` | Real inverse Mellin samples. |
| `mellin_scratch_len` | Count `n` | Complex scratch item count for Mellin and its inverse. |
| `fht_u_scratch_len` | Count `n` | Complex scratch item count for real uncertainty transforms. |
| `fht_u`, `ifht_u` | Real `a`, `std_dev`, order `mu`, `dln`, `offset`, `bias` | Real values and standard uncertainties. |
| `spherical_bessel_u`, `ispherical_bessel_u` | Real `a`, `std_dev`, order `l`, `dln`, `offset`, `bias` | Real values and standard uncertainties. |
| `mellin_u` | Real `a`, `std_dev`, `dln`, `c` | Complex values and flat variance triples. |
| `amplitude_phase_std` | `re`, `im`, `var_re`, `var_im`, `cov` | Two standard uncertainties: amplitude, then phase. |
| `hankel_ogata_nodes` | `nu`, `k`, `n`, `h` | The `n` quadrature positions. |
| `hankel_ogata` | `n` values of `f` at those nodes; the same `nu`, `k`, `n`, `h` | Two items: integral and truncation error estimate. The callback stays `f64`, so it has no numeric variants. |

Real outputs need `a_len` items. Complex Mellin outputs need `a_len` complex
items. `mellin_u` needs `3 * a_len` real items in `out_std`.
Mellin uses scratch from `mellin_scratch_len`. Other uncertainty transforms use
`fht_u_scratch_len`. Other spherical calls use `fht_scratch_len`.
Scratch size functions report overflow for zero or an unrepresentable size.
The C interface uses caller storage and does not allocate.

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

This example is exercised by `capi/tests/smoke.c`. It prints the first value and
its standard uncertainty. The sample standard uncertainty is 0.1 for each sample.

```c
static void uncertainty_example(void) {
    const double a[4] = {1, 2, 3, 4};
    const double std_dev[1] = {0.1};
    double value[4] = {0};
    double std[4] = {0};
    rm_fftlog_complex scratch[8] = {{0}};
    rm_fftlog_detail detail = {0};
    const int32_t status = rm_fftlog_spherical_bessel_u(
        a, 4, std_dev, 1, 0, 0.25, 0, 0, value, 4, std, 4, scratch, 8, &detail);
    if (status != RM_FFTLOG_OK) { return; }
    printf("%.6f +/- %.6f\n", value[0], std[0]);
}
```

## Prebuilt archives

You do not need a Rust toolchain to use the C library. Each release has one archive per
platform. Each archive holds the shared library, the static library, the header
`include/ricemath_fftlog.h`, the licences, and the file `SHA256SUMS` is attached to the
release beside the archives.

Platforms:

| Platform | Archive |
| --- | --- |
| Linux x86_64 | `ricemath-fftlog-capi-<version>-x86_64-unknown-linux-gnu.tar.gz` |
| Linux aarch64 | `ricemath-fftlog-capi-<version>-aarch64-unknown-linux-gnu.tar.gz` |
| macOS x86_64 | `ricemath-fftlog-capi-<version>-x86_64-apple-darwin.tar.gz` |
| macOS aarch64 | `ricemath-fftlog-capi-<version>-aarch64-apple-darwin.tar.gz` |
| Windows x86_64 | `ricemath-fftlog-capi-<version>-x86_64-pc-windows-msvc.zip` |
| Windows aarch64 | `ricemath-fftlog-capi-<version>-aarch64-pc-windows-msvc.zip` |

Level archives (Linux and Windows x86_64 only) add `-x86-64-v3` or `-x86-64-v4` to the name.
Use the normal archive first: it runs on every processor of its platform.
Each level archive is built without fused multiply-add. Its fixture results have the same bits as the normal archive.
A build machine without x86-64-v4 builds that archive but does not run it. The release text says so.

| Archive | Processor needed | Advice |
| --- | --- | --- |
| normal (no level in the name) | any of its platform | recommended |
| `-x86-64-v3` | AVX2 | use when `avx2` is listed |
| `-x86-64-v4` | AVX-512 | use when `avx512f` is listed |

See the level of a processor on Linux: `grep -o -w -e avx2 -e avx512f /proc/cpuinfo | sort -u`.
On Windows, use the processor name in Task Manager and look up its instruction sets.

Download steps:

1. Download the archive for your platform and `SHA256SUMS` from the release page.
2. Check it: `sha256sum -c --ignore-missing SHA256SUMS`.
3. Unpack it. Use `tar -xzf` on Linux and macOS, or unzip on Windows.
4. Link it. On Linux or macOS:
   `cc -I pkg/include prog.c -L pkg/lib -lricemath_fftlog_capi -lm -ldl -lpthread`
   For the static library, give `pkg/lib/libricemath_fftlog_capi.a` instead of `-l`.
   At run time set `LD_LIBRARY_PATH` (Linux) or `DYLD_LIBRARY_PATH` (macOS) to `pkg/lib`.
   On Windows, link `ricemath_fftlog_capi.dll.lib` and keep the `.dll` next to the program
   or on `PATH`.

## Fixture results file

The program `wasm/examples/fixture_results.rs` prints the result of the Rust core for every row of `tests/fixtures/values.tsv`.
Run it from the repository root:
`cargo run --offline --locked --quiet -p ricemath-fftlog-wasm --example fixture_results`.
The replay tests of the other languages compare their result bits with this output.

Each line has fields that a tab separates:
`R`, type, function number, name, arguments, results, status, detail.

- Type: `f64`, `f32`, or `text` for a function with text or integers only.
- Function number: the position of the function name in the sorted list of the names in the fixture file, from 0.
- Name: the function name, `:`, and the line number of the fixture row.
- Arguments and results: lists that commas separate.
  A floating-point number is its bits as 16 (f64) or 8 (f32) hexadecimal digits.
  An integer is `i` and its decimal digits.
  A text is `t` and its UTF-8 bytes as hexadecimal digits.
  A complex number is two numbers.
  A slice argument is `n` and its length, then its elements.
  An empty list is `-`.
- Status: the C status number. 0 is success.
- Detail: the name of the detail field that the C function sets, or `-`.

The last line is `END`, a tab, and the number of `R` lines.
The program ends with a failure status when a result is outside the tolerance of the Rust tests.
`wasm/tests/fixture_results.rs` checks the line count, the format and that two runs are equal.

## Number types

Except for Ogata and batch calls, each numerical function has the plain form (`double`) and the `_f32` form (`float`). Three functions with real numbers also have two exact forms.

- `rm_fftlog_NAME_f32` takes and gives `float`.
- `rm_fftlog_NAME_ratio` takes the struct `rm_ratio { int64_t num; int64_t den; }` for each real input.
- `rm_fftlog_NAME_i64` takes `int64_t` for each real input. It is necessary: C changes an `int64_t` to `double` with no message, also above 2^53, and the plain form would round it. The `_i64` form gives an error for such a value. An `int32_t` goes into it with no loss.

Each input is rounded one time to `double`. A denominator of 0 gives status `RM_FFTLOG_INVALID`, and the output is not changed. These functions have no exact formula, so the result is a `double`, not an `rm_ratio`.

```c
rm_ratio quarter = { 1, 4 };
rm_ratio zero = { 0, 1 };
double out;
rm_fftlog_low_ringing_offset_ratio(zero, zero, quarter, zero, &out, NULL); /* status 0, same out as the plain call */
rm_fftlog_reciprocal_center_i64(2, 0, &out, NULL);                          /* status 0, out = 0.5 */
rm_fftlog_reciprocal_center_i64(9007199254740993, 0, &out, NULL);           /* status 1: 2^53 + 1 is refused */
```

The functions with these forms are `low_ringing_offset`, `reciprocal_center` and `amplitude_phase_std`.
The others have the `_f32` form only: `coefficients`, `log_grid`, `mellin`, `inverse_mellin`, `spherical_bessel`,
`ispherical_bessel`, `fht` and `ifht` take an array or write an array, and the library does not allocate to convert it;
`ln_gamma` takes a complex number. The `_u` functions take measured numbers and have no exact form.

The batch calls `ln_gamma_batch`, `reciprocal_center_batch` and
`low_ringing_offset_batch` have no `_f32`, `_ratio` or `_i64` form.
They apply the plain `double` function to each row. Use the scalar function
for other number forms.

## Release notes

Version 0.1.0: first version. See the [changelog](https://github.com/ricemath/ricemath-fftlog/blob/main/CHANGELOG.md).

## Technical notes

The gate checks the committed header against the output of `python3 -I tools/gen_capi.py`. The gate compares the source and output of `capi/examples/grid.c`.

### Checks

`capi/tests/coverage.rs` checks exports against public Rust functions.
`capi/tests/fixtures.rs` compares C and Rust result bits for every fixture input.
It also checks inverse transforms and grids in both precisions.
`capi/tests/errors.rs` checks errors, result preservation, and four threads.
`capi/tests/smoke.c` calls every export from C99 and starts four C threads.
The gate runs the C program with address and undefined behavior sanitizers.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fftlog/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fftlog/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Table batch calls

`rm_fftlog_ln_gamma_batch`, `rm_fftlog_reciprocal_center_batch` and
`rm_fftlog_low_ringing_offset_batch` take one input pointer per scalar argument,
then `n`, result pointers, `first_bad` and `detail`.
Each input and output has room for `n` doubles. Complex values use separate real
and imaginary buffers. All buffers must be disjoint. Empty data buffers may be null.
`first_bad` must point to writable `size_t` storage. `detail` may be null.

The functions process all rows. Each failed row gets NaN. The return status and
`detail` describe the first scalar error, and `first_bad` gives its index.
On success the status is zero and `first_bad` is `n`. A boundary error preserves
all result buffers and `first_bad`.
