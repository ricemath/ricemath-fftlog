# ricemath-fftlog for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-fftlog/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fftlog/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fftlog/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fftlog/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fftlog/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fftlog/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fftlog/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fftlog/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fftlog/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/pages/under-construction.md#vb)

This package computes the fast Hankel transform on a logarithmic grid (FFTLog).
It also gives the spherical Bessel transform, the Mellin transform, the low-ringing offset and the grid functions.
Your COBOL program calls the C library of ricemath-fftlog with `CALL`. Results are the same on every platform.
Samples are `COMP-2` items (double). Functions with the suffix `_f32` use `COMP-1` items (float).

## Install

You need GnuCOBOL 3 or later (`cobc`) and the C library.
Build the C library, then compile your program against it.

```
cargo build --release --manifest-path capi/Cargo.toml
cobc -x -free -I cobol/copy -o demo cobol/example/demo.cob \
  -Ltarget/release -Q -Wl,--no-as-needed -lricemath_fftlog_capi
LD_LIBRARY_PATH=target/release ./demo
```

Use the shared library and a dynamic `CALL`. A static `CALL` has no prototype, so GnuCOBOL passes a `COMP-1` item as a double. The single precision functions then fail.
The folder `cobol/copy` has the copybooks. Add `COPY RMSTATUS.` for the status codes and `COPY RMDETAIL.` for the error record.
`RMCOMPLEX` and `RMCOMPLEX32` give the layout of one complex number.

How to pass each type:

| C type | COBOL item | How |
|---|---|---|
| `double` | `COMP-2` | `BY VALUE` for a scalar |
| `float` | `COMP-1` | `BY VALUE` for a scalar |
| `size_t` | `BINARY-DOUBLE UNSIGNED` | `BY VALUE` |
| `int32_t` | `BINARY-LONG` | `BY VALUE`, or `BY REFERENCE` for a result |
| `double *`, `const double *` | a group with `COMP-2 OCCURS` | `BY REFERENCE` |
| `rm_fftlog_complex *` | a group with `OCCURS` of two `COMP-2` items | `BY REFERENCE` |
| `rm_fftlog_detail *` | `RM-DETAIL` | `BY REFERENCE` |

Give a group that holds the table, not a subscripted item, as the array.
Give the scratch space and the output as arrays of the size that the function needs.
The status comes back with `RETURNING`.

## Example

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. DEMO.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMSTATUS.
COPY RMDETAIL.
01 STATUS-CODE  BINARY-LONG.
01 GRID-CENTER  COMP-2 VALUE 1.0.
01 STEP-DLN     COMP-2 VALUE 0.5.
01 BAD-CENTER   COMP-2 VALUE -1.0.
01 SAMPLE-COUNT BINARY-DOUBLE UNSIGNED.
01 GRID.
   05 GRID-ITEM COMP-2 OCCURS 3.
01 SHOWN        PIC -9.999999.
01 IDX          BINARY-LONG.
PROCEDURE DIVISION.
    MOVE 3 TO SAMPLE-COUNT
    CALL "rm_fftlog_log_grid" USING BY VALUE GRID-CENTER STEP-DLN
        BY REFERENCE GRID BY VALUE SAMPLE-COUNT BY REFERENCE RM-DETAIL
        RETURNING STATUS-CODE
    DISPLAY "log_grid:" WITH NO ADVANCING
    PERFORM VARYING IDX FROM 1 BY 1 UNTIL IDX > 3
        COMPUTE SHOWN ROUNDED = GRID-ITEM(IDX)
        DISPLAY " " SHOWN WITH NO ADVANCING
    END-PERFORM
    DISPLAY " "
    CALL "rm_fftlog_log_grid" USING BY VALUE BAD-CENTER STEP-DLN
        BY REFERENCE GRID BY VALUE SAMPLE-COUNT BY REFERENCE RM-DETAIL
        RETURNING STATUS-CODE
    IF STATUS-CODE NOT = RM-OK
        INSPECT RM-DETAIL-ARGUMENT REPLACING ALL X"00" BY SPACE
        INSPECT RM-DETAIL-REASON REPLACING ALL X"00" BY SPACE
        DISPLAY "error: " FUNCTION TRIM(RM-DETAIL-ARGUMENT) ": "
            FUNCTION TRIM(RM-DETAIL-REASON)
    END-IF
    STOP RUN.
```

The file `cobol/example/demo.cob` also runs a transform. Output of that file:

```
log_grid:  0.606531  1.000000  1.648721
fht:       4.344066  1.750034  1.575766  2.330134
error: center: must be finite and positive
```

## How to read an error

Each function returns an integer status. `RM-OK` (0) means success.
The other values are `RM-INVALID` (1), `RM-LENGTH` (2), `RM-OVERFLOW` (3), `RM-NULL` (4) and `RM-INTERNAL` (5).
A function never stops your program. The output is not valid when the status is not `RM-OK`.
Pass `RM-DETAIL` as the last argument. After a failure it holds `RM-DETAIL-KIND` (the status), `RM-DETAIL-ARGUMENT` (the name of the input that is wrong) and `RM-DETAIL-REASON` (the reason).
The text items end with `X"00"` bytes. Replace them with spaces before you show them.

## Functions

The name of the C function is `rm_fftlog_` and the name below. Use it as the literal of `CALL`.
The result comes last, before `RM-DETAIL`. Array arguments come with their length as a `size_t`.
COBOL has no optional argument. The functions with `std_dev` have the name with `_u` at the end: `fht_u`, `ifht_u`, `spherical_bessel_u`, `ispherical_bessel_u` and `mellin_u`.
They take `std_dev` and its length, and `out_std` and its length. `std_dev` has one value for all samples, or one value for each sample. It must be finite and not negative, in the unit of the samples.
Grid steps and offsets are in `ln` units.
Each name below also exists with the suffix `_f32` for single precision, except the two Ogata functions.

| Function | In plain words | Inputs | Result |
|---|---|---|---|
| `new(re, im, out)` | Builds a complex number. | `re`, `im`, finite numbers. | `out`, one complex number. |
| `coefficients(mu, bias, n, dln, offset, out, out_len, work, work_len)` | Gives the numbers that the transform multiplies in. | Order `mu`, `bias`, point count `n` above 0, step `dln` above 0, `offset`. `out` and `work` hold at least `n/2 + 1` complex items. | `out`, a complex array of `n/2 + 1` items. |
| `low_ringing_offset(mu, bias, dln, initial, out)` | Finds the best offset between the two grids. With it the transform has little ringing at the grid ends. | `mu`, `bias`, `dln` above 0, the offset `initial` you would like. | `out`, the offset in `ln` units. |
| `log_grid(center, dln, out, out_len)` | Makes a logarithmic grid: points whose neighbours have a constant ratio. | `center` above 0, `dln` above 0. `out_len` is the point count. | `out`, the points. |
| `reciprocal_center(center, offset, out)` | Gives the centre of the partner grid `k` when you know the centre of the grid `r`. | `center` above 0, `offset`. | `out`, one number. |
| `fht_scratch_len(n, out)` | Tells you how big the work buffer of `fht` is. | `n`, the number of samples. | `out`, the number of complex items. |
| `fht(a, a_len, mu, dln, offset, bias, out, out_len, scratch, scratch_len)` | Computes the Hankel transform of a list of values on a logarithmic grid, for all `k` at once. | Samples `a` (not empty, finite), order `mu`, `dln` above 0, `offset`, `bias`. `out` has the size of `a`. | `out`. |
| `ifht(...)` | Undoes `fht`. | The same as `fht`. `a` holds the transformed values. | The same as `fht`. |
| `spherical_bessel(...)` | Computes a Hankel-type transform with a spherical kernel. Use it for problems with spherical symmetry in three dimensions. | The same as `fht`, but `mu` is the order of the spherical Bessel function. | The same as `fht`. |
| `ispherical_bessel(...)` | Undoes `spherical_bessel`. | The same as `spherical_bessel`. | The same as `fht`. |
| `mellin_scratch_len(n, out)` | Tells you how big the work buffer of the Mellin functions is. | `n`, the number of samples. | `out`, the number of complex items. |
| `mellin(a, a_len, dln, c, out, out_len, scratch, scratch_len)` | Computes the Mellin transform of samples on a log grid, on a line `c + i t` in the complex plane. | Samples `a`, `dln` above 0, `c`. `out` is complex and has the size of `a`. | `out`. |
| `inverse_mellin(a, a_len, dln, c, out, out_len, scratch, scratch_len)` | Undoes `mellin`. | Complex values `a`, `dln`, `c`. | `out`, a real array. |
| `hankel_ogata(a, a_len, nu, k, n, h, out, out_len)` | Computes the Hankel integral for one value of `k`. Use it when `k` is not on a log grid. | `a`, the function values at the nodes of `hankel_ogata_nodes`; order `nu`, a whole number; `k` above 0; term count `n`; step `h` above 0. `out_len` is 2. | `out(1)` is the value. `out(2)` is an estimate of the cut-off error. It is not a standard uncertainty. |
| `hankel_ogata_nodes(nu, k, n, h, out, out_len)` | Gives the points where you must compute your function for `hankel_ogata`. | `nu`, `k`, `n`, `h` as above. | `out`, the nodes. |
| `fht_u_scratch_len(n, out)` | Tells you how big the work buffer of the transforms with uncertainty is. | `n`, the number of samples. | `out`, the number of complex items. |
| `fht_u`, `ifht_u`, `spherical_bessel_u`, `ispherical_bessel_u` | The transforms above, with the uncertainty of the output. | The inputs of `fht`, with `std_dev` after `a`. `out_std` has the size of `out`. | `out` and `out_std`. |
| `mellin_u(a, a_len, std_dev, std_dev_len, dln, c, out, out_len, out_std, out_std_len, scratch, scratch_len)` | The Mellin transform, with uncertainty. | The inputs of `mellin`, with `std_dev` after `a`. `out_std` holds 3 values for each sample. | `out`, and for each sample `out_std` holds the variances `var_re`, `var_im` and the covariance `cov`. |
| `amplitude_phase_std(re, im, var_re, var_im, cov, out)` | Turns the variances of a complex output into the uncertainty of its size (amplitude) and of its angle (phase). | The output `re + i im`, the variances `var_re` and `var_im` (not negative), the covariance `cov`. | `out`, the amplitude uncertainty. |
| `from_f64(v, out)`, `to_f64(v, out)` | Convert a number to the float type of the library, and back. | One number. | One number. |
| `ln(v, out)`, `atan2(v, x, out)`, `hypot(v, y, out)`, `is_finite(v, out)` | Natural logarithm, angle of the point (`x`, `v`), length of the vector (`v`, `y`), and a check for a finite number. | Numbers. | A number. `is_finite` gives an `int32` that is 0 or 1. |

The functions with uncertainty give the same values with and without `std_dev`.
The errors of different samples are independent.
A zero input uncertainty gives a zero output uncertainty.

### Functions that COBOL cannot call

`ln_gamma` and `ln_gamma_f32` take a complex number by value, as a C struct. COBOL cannot pass a struct by value, so you cannot call them.
No function of the library takes a C callback, so no `PROCEDURE-POINTER` is needed.

## Release notes

Version 0.1.0: first version. It has the Hankel, spherical Bessel and Mellin transforms, the Ogata rule, the uncertainty of the outputs, the low-ringing offset and the grid functions.

## Source

The source folder is at https://github.com/ricemath/ricemath-fftlog/tree/main/cobol

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fftlog/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fftlog/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
