# FFTLog functions for Excel (XLL add-in)

**Languages:** [Rust](https://github.com/ricemath/ricemath-fftlog/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fftlog/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fftlog/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fftlog/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fftlog/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fftlog/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fftlog/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fftlog/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fftlog/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/pages/under-construction.md#vb)

This add-in gives you the FFTLog functions as worksheet functions in Excel for Windows. The functions turn function values on a logarithmic grid into values on a partner grid. They use the Hankel transform and the FFTLog method. They also give the Mellin transform, the spherical Bessel transform, the standard uncertainty of each output, and the logarithm of the gamma function of a complex number. See [the function pages](pages/functions.md) for the mathematics.

The add-in works with 64-bit Excel for Windows only. It is not signed and it is not published. Each name starts with `FFTLOG.`

**Which add-in to use.** There is also an Office.js add-in (where it exists). It runs in Excel on the web, on Mac and on Windows. The XLL runs in Excel for Windows desktop only. It needs no web server, and it is faster on large sheets. Both add-ins use the same names `FFTLOG.<ID>`. Load only one of them at a time.

## Install

These steps are for the owner of the computer. The add-in is not signed (see the section Unblock below).

1. Build the file `target/xll/ricemath_fftlog.xll` (see the section Technical notes).
2. Copy the file to a trusted folder on your computer.
3. Unblock the file (see below).
4. In Excel, open File > Options > Add-ins. In the list Manage, choose Excel Add-ins and click Go. Click Browse, choose the file, and click OK.

### Unblock

The add-in is never code-signed (owner decision D55). The build has no signing step and no certificate placeholder. Windows marks a file that came from the web or from another computer. Excel then refuses to load it. To remove the mark:

1. In File Explorer, right-click the file `ricemath_fftlog.xll`.
2. Choose Properties.
3. On the General tab, tick Unblock, and click OK.
4. Then add the file in Excel (step 4 above).

Windows SmartScreen or Excel can show a warning about an unsigned add-in. Read the warning. Continue only if you built the file yourself or you trust its source.

## Quick start

Type these formulas in a sheet. The add-in must be loaded.

```text
=FFTLOG.LN_GAMMA(0.25, 0.5)
=FFTLOG.LN_GAMMA(0, 0)
```

The first formula gives one row with two cells: the real part and the imaginary part. The second formula gives `#NUM!` because the input is not valid. The section Example gives the printed values.

## Functions

The index below gives each function. The column C function names the function of the C library that the add-in calls. A function that returns many values returns them as one column or one row. In Excel 365, the values spill. In older versions, enter the formula as an array formula.

| Excel name | Arguments | C function |
| --- | --- | --- |
| `FFTLOG.LN_GAMMA` | re, im | `rm_fftlog_ln_gamma` |
| `FFTLOG.COEFFICIENTS` | mu, bias, n, dln, offset | `rm_fftlog_coefficients` |
| `FFTLOG.LOW_RINGING_OFFSET` | mu, bias, dln, initial | `rm_fftlog_low_ringing_offset` |
| `FFTLOG.LOG_GRID` | center, dln, n | `rm_fftlog_log_grid` |
| `FFTLOG.RECIPROCAL_CENTER` | center, offset | `rm_fftlog_reciprocal_center` |
| `FFTLOG.FHT_SCRATCH_LEN` | n | `rm_fftlog_fht_scratch_len` |
| `FFTLOG.FHT` | a, mu, dln, offset, bias, out, scratch | `rm_fftlog_fht` |
| `FFTLOG.IFHT` | a, mu, dln, offset, bias, out, scratch | `rm_fftlog_ifht` |
| `FFTLOG.MELLIN_SCRATCH_LEN` | n | `rm_fftlog_mellin_scratch_len` |
| `FFTLOG.MELLIN` | a, dln, c, out, scratch | `rm_fftlog_mellin` |
| `FFTLOG.INVERSE_MELLIN` | m, dln, c, out, scratch | `rm_fftlog_inverse_mellin` |
| `FFTLOG.SPHERICAL_BESSEL` | a, l, dln, offset, bias, out, scratch | `rm_fftlog_spherical_bessel` |
| `FFTLOG.ISPHERICAL_BESSEL` | a, l, dln, offset, bias, out, scratch | `rm_fftlog_ispherical_bessel` |
| `FFTLOG.FHT_U_SCRATCH_LEN` | n | `rm_fftlog_fht_u_scratch_len` |
| `FFTLOG.FHT_U` | a, std_dev, parameters, out, out_std, scratch | `rm_fftlog_fht_u` |
| `FFTLOG.IFHT_U` | a, std_dev, parameters, out, out_std, scratch | `rm_fftlog_ifht_u` |
| `FFTLOG.SPHERICAL_BESSEL_U` | a, std_dev, parameters, out, out_std, scratch | `rm_fftlog_spherical_bessel_u` |
| `FFTLOG.ISPHERICAL_BESSEL_U` | a, std_dev, parameters, out, out_std, scratch | `rm_fftlog_ispherical_bessel_u` |
| `FFTLOG.MELLIN_U` | a, std_dev, dln, c, out, out_var, scratch | `rm_fftlog_mellin_u` |
| `FFTLOG.AMPLITUDE_PHASE_STD` | re, im, var_re, var_im, cov | `rm_fftlog_amplitude_phase_std` |

No function takes an enum argument. Every numeric argument is a plain number. An argument that is a count (`n`, `out`, `scratch`, `out_std`, `out_var`, `l`) must be a whole number from 0 to 2147483647. A count above 2^53 gives `#NUM!`.

Units: `dln` and `offset` are in natural-log units. `center` is in the unit of your grid. Other values are dimensionless unless the function says otherwise.

### `FFTLOG.LN_GAMMA`

**In plain words:** The natural logarithm of the gamma function of a complex number.

**Call:** `=FFTLOG.LN_GAMMA(re, im)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re` | number | none | Real part of `z` | Must be above 0; magnitude at most 1e6 |
| `im` | number | none | Imaginary part of `z` | Magnitude at most 1e6 |

**Result:** One row of two cells: the real part and the imaginary part of the result.

**Errors:** `#NUM!` when the input is not valid (cause: `re` is not above 0 or a part is too large; fix: use a valid `z`).

**Example:** `=FFTLOG.LN_GAMMA(0.25, 0.5)` and `=FFTLOG.LN_GAMMA(0, 0)`. The section Example shows the printed values.

**Method:** The add-in calls `rm_fftlog_ln_gamma`.

### `FFTLOG.COEFFICIENTS`

**In plain words:** The coefficients of the FFTLog transform.

**Call:** `=FFTLOG.COEFFICIENTS(mu, bias, n, dln, offset)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | number | none | Order of the Hankel kernel | See the C API page |
| `bias` | number | none | Power-law bias | See the C API page |
| `n` | count | items | Number of samples | Whole number |
| `dln` | number | natural log | Grid step | Not 0 |
| `offset` | number | natural log | Offset of the partner grid | None |

**Result:** One column of `re, im` values. It has `n / 2 + 1` complex items.

**Errors:** `#NUM!` for an invalid input (cause: a limit is broken; fix: change the input). `#VALUE!` for another C status.

**Example:** `=FFTLOG.COEFFICIENTS(0.5, 0, 8, 0.1, 0)`.

**Method:** The add-in calls `rm_fftlog_coefficients`.

### `FFTLOG.LOW_RINGING_OFFSET`

**In plain words:** The offset between the two grids that gives little ringing.

**Call:** `=FFTLOG.LOW_RINGING_OFFSET(mu, bias, dln, initial)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | number | none | Order of the kernel | See the C API page |
| `bias` | number | none | Power-law bias | See the C API page |
| `dln` | number | natural log | Grid step | Not 0 |
| `initial` | number | natural log | Start value of the search | None |

**Result:** One number, in natural-log units.

**Errors:** `#NUM!` when `dln` is 0 or an input is not valid (fix: use a valid value).

**Example:** `=FFTLOG.LOW_RINGING_OFFSET(0.5, 0, 0.1, 0)`. The section Example shows the printed value.

**Method:** The add-in calls `rm_fftlog_low_ringing_offset`.

### `FFTLOG.LOG_GRID`

**In plain words:** The points of a logarithmic grid.

**Call:** `=FFTLOG.LOG_GRID(center, dln, n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `center` | number | grid unit | Centre of the grid | Above 0 |
| `dln` | number | natural log | Step | Not 0 |
| `n` | count | items | Number of points | Whole number |

**Result:** One column of `n` points, in the unit of `center`.

**Errors:** `#NUM!` for an invalid input (fix: use `center` above 0).

**Example:** `=FFTLOG.LOG_GRID(1, 0.1, 8)`.

**Method:** The add-in calls `rm_fftlog_log_grid`.

### `FFTLOG.RECIPROCAL_CENTER`

**In plain words:** The centre of the partner grid.

**Call:** `=FFTLOG.RECIPROCAL_CENTER(center, offset)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `center` | number | grid unit | Centre of the grid | Above 0 |
| `offset` | number | natural log | Offset of the partner grid | None |

**Result:** One number, in the reciprocal unit of `center`.

**Errors:** `#NUM!` when `center` is below 0 (fix: use a valid value).

**Example:** `=FFTLOG.RECIPROCAL_CENTER(2, 0.25)`. The section Example shows the printed value.

**Method:** The add-in calls `rm_fftlog_reciprocal_center`.

### `FFTLOG.FHT_SCRATCH_LEN`

**In plain words:** The work length that `FFTLOG.FHT` needs.

**Call:** `=FFTLOG.FHT_SCRATCH_LEN(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | count | items | Number of samples | Whole number |

**Result:** One number: the count of complex work items.

**Errors:** `#NUM!` for an invalid `n`; `#VALUE!` for another C status.

**Example:** `=FFTLOG.FHT_SCRATCH_LEN(8)`.

**Method:** The add-in calls `rm_fftlog_fht_scratch_len`.

### `FFTLOG.FHT`

**In plain words:** The fast Hankel transform of a column of samples.

**Call:** `=FFTLOG.FHT(a, mu, dln, offset, bias, out, scratch)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | column | sample unit | Samples on the log grid | At least 1 item |
| `mu` | number | none | Order of the kernel | See the C API page |
| `dln` | number | natural log | Grid step | Not 0 |
| `offset` | number | natural log | Offset of the partner grid | None |
| `bias` | number | none | Power-law bias | See the C API page |
| `out` | count | items | Output length | Whole number |
| `scratch` | count | items | Work length | At least the value of `FFTLOG.FHT_SCRATCH_LEN` |

**Result:** One column of `out` values.

**Errors:** `#NUM!` for an invalid input; `#VALUE!` for a bad argument type or another C status.

**Example:** `=FFTLOG.FHT(A1:A8, 0.5, 0.1, 0, 0, 8, FFTLOG.FHT_SCRATCH_LEN(8))`.

**Method:** The add-in calls `rm_fftlog_fht`.

### `FFTLOG.IFHT`

**In plain words:** The inverse fast Hankel transform.

**Call:** `=FFTLOG.IFHT(a, mu, dln, offset, bias, out, scratch)`

**Inputs:** The same as `FFTLOG.FHT`.

**Result:** One column of `out` values.

**Errors:** The same as `FFTLOG.FHT`.

**Example:** `=FFTLOG.IFHT(A1:A8, 0.5, 0.1, 0, 0, 8, FFTLOG.FHT_SCRATCH_LEN(8))`.

**Method:** The add-in calls `rm_fftlog_ifht`.

### `FFTLOG.MELLIN_SCRATCH_LEN`

**In plain words:** The work length that `FFTLOG.MELLIN` needs.

**Call:** `=FFTLOG.MELLIN_SCRATCH_LEN(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | count | items | Number of samples | Whole number |

**Result:** One number: the count of complex work items.

**Errors:** `#NUM!` for an invalid `n`; `#VALUE!` for another C status.

**Example:** `=FFTLOG.MELLIN_SCRATCH_LEN(8)`.

**Method:** The add-in calls `rm_fftlog_mellin_scratch_len`.

### `FFTLOG.MELLIN`

**In plain words:** The Mellin transform of a column of samples.

**Call:** `=FFTLOG.MELLIN(a, dln, c, out, scratch)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | column | sample unit | Samples on the log grid | At least 1 item |
| `dln` | number | natural log | Grid step | Not 0 |
| `c` | number | none | Real part of the Mellin variable | None |
| `out` | count | items | Number of output items | Whole number |
| `scratch` | count | items | Work length | At least the value of `FFTLOG.MELLIN_SCRATCH_LEN` |

**Result:** One column of `re, im` values for each output item.

**Errors:** `#NUM!` for an invalid input; `#VALUE!` for a bad argument type or another C status.

**Example:** `=FFTLOG.MELLIN(A1:A8, 0.1, 0.5, 5, FFTLOG.MELLIN_SCRATCH_LEN(8))`.

**Method:** The add-in calls `rm_fftlog_mellin`.

### `FFTLOG.INVERSE_MELLIN`

**In plain words:** The inverse Mellin transform.

**Call:** `=FFTLOG.INVERSE_MELLIN(m, dln, c, out, scratch)`

**Inputs:** The same as `FFTLOG.MELLIN`, but `m` is a column of `re, im` values.

**Result:** One column of `out` values.

**Errors:** The same as `FFTLOG.MELLIN`.

**Example:** `=FFTLOG.INVERSE_MELLIN(B1:B10, 0.1, 0.5, 8, FFTLOG.MELLIN_SCRATCH_LEN(8))`.

**Method:** The add-in calls `rm_fftlog_inverse_mellin`.

### `FFTLOG.SPHERICAL_BESSEL`

**In plain words:** The spherical Bessel transform of order `l`.

**Call:** `=FFTLOG.SPHERICAL_BESSEL(a, l, dln, offset, bias, out, scratch)`

**Inputs:** The same as `FFTLOG.FHT`, but `l` (a whole number, 0 or more) takes the place of `mu`.

**Result:** One column of `out` values.

**Errors:** The same as `FFTLOG.FHT`.

**Example:** `=FFTLOG.SPHERICAL_BESSEL(A1:A8, 0, 0.1, 0, 0, 8, FFTLOG.FHT_SCRATCH_LEN(8))`.

**Method:** The add-in calls `rm_fftlog_spherical_bessel`.

### `FFTLOG.ISPHERICAL_BESSEL`

**In plain words:** The inverse spherical Bessel transform of order `l`.

**Call:** `=FFTLOG.ISPHERICAL_BESSEL(a, l, dln, offset, bias, out, scratch)`

**Inputs:** The same as `FFTLOG.SPHERICAL_BESSEL`.

**Result:** One column of `out` values.

**Errors:** The same as `FFTLOG.FHT`.

**Example:** `=FFTLOG.ISPHERICAL_BESSEL(A1:A8, 0, 0.1, 0, 0, 8, FFTLOG.FHT_SCRATCH_LEN(8))`.

**Method:** The add-in calls `rm_fftlog_ispherical_bessel`.

### `FFTLOG.FHT_U_SCRATCH_LEN`

**In plain words:** The work length that the functions with uncertainty need.

**Call:** `=FFTLOG.FHT_U_SCRATCH_LEN(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | count | items | Number of samples | Whole number |

**Result:** One number: the count of complex work items.

**Errors:** `#NUM!` for an invalid `n`; `#VALUE!` for another C status.

**Example:** `=FFTLOG.FHT_U_SCRATCH_LEN(8)`.

**Method:** The add-in calls `rm_fftlog_fht_u_scratch_len`.

### `FFTLOG.FHT_U`

**In plain words:** The fast Hankel transform with the standard uncertainty of each output.

**Call:** `=FFTLOG.FHT_U(a, std_dev, parameters, out, out_std, scratch)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | column | sample unit | Samples | At least 1 item |
| `std_dev` | column | sample unit | Standard deviation of each sample | Same length as `a` |
| `parameters` | column | mixed | `mu`, `dln`, `offset`, `bias` in this order | 4 items |
| `out` | count | items | Output length | Whole number |
| `out_std` | count | items | Length of the uncertainty output | Whole number |
| `scratch` | count | items | Work length | At least the value of `FFTLOG.FHT_U_SCRATCH_LEN` |

**Result:** One column: the `out` items, then the `out_std` items.

**Errors:** `#NUM!` for an invalid input; `#VALUE!` for a bad argument type or another C status.

**Example:** `=FFTLOG.FHT_U(A1:A8, B1:B8, C1:C4, 8, 8, FFTLOG.FHT_U_SCRATCH_LEN(8))`.

**Method:** The add-in calls `rm_fftlog_fht_u`.

### `FFTLOG.IFHT_U`

**In plain words:** The inverse fast Hankel transform with uncertainty.

**Call:** `=FFTLOG.IFHT_U(a, std_dev, parameters, out, out_std, scratch)`

**Inputs:** The same as `FFTLOG.FHT_U`.

**Result:** One column: the `out` items, then the `out_std` items.

**Errors:** The same as `FFTLOG.FHT_U`.

**Example:** `=FFTLOG.IFHT_U(A1:A8, B1:B8, C1:C4, 8, 8, FFTLOG.FHT_U_SCRATCH_LEN(8))`.

**Method:** The add-in calls `rm_fftlog_ifht_u`.

### `FFTLOG.SPHERICAL_BESSEL_U`

**In plain words:** The spherical Bessel transform with uncertainty.

**Call:** `=FFTLOG.SPHERICAL_BESSEL_U(a, std_dev, parameters, out, out_std, scratch)`

**Inputs:** The same as `FFTLOG.FHT_U`, but `parameters` holds `l`, `dln`, `offset`, `bias`.

**Result:** One column: the `out` items, then the `out_std` items.

**Errors:** The same as `FFTLOG.FHT_U`.

**Example:** `=FFTLOG.SPHERICAL_BESSEL_U(A1:A8, B1:B8, C1:C4, 8, 8, FFTLOG.FHT_U_SCRATCH_LEN(8))`.

**Method:** The add-in calls `rm_fftlog_spherical_bessel_u`.

### `FFTLOG.ISPHERICAL_BESSEL_U`

**In plain words:** The inverse spherical Bessel transform with uncertainty.

**Call:** `=FFTLOG.ISPHERICAL_BESSEL_U(a, std_dev, parameters, out, out_std, scratch)`

**Inputs:** The same as `FFTLOG.SPHERICAL_BESSEL_U`.

**Result:** One column: the `out` items, then the `out_std` items.

**Errors:** The same as `FFTLOG.FHT_U`.

**Example:** `=FFTLOG.ISPHERICAL_BESSEL_U(A1:A8, B1:B8, C1:C4, 8, 8, FFTLOG.FHT_U_SCRATCH_LEN(8))`.

**Method:** The add-in calls `rm_fftlog_ispherical_bessel_u`.

### `FFTLOG.MELLIN_U`

**In plain words:** The Mellin transform with uncertainty.

**Call:** `=FFTLOG.MELLIN_U(a, std_dev, dln, c, out, out_var, scratch)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | column | sample unit | Samples | At least 1 item |
| `std_dev` | column | sample unit | Standard deviation of each sample | Same length as `a` |
| `dln` | number | natural log | Grid step | Not 0 |
| `c` | number | none | Real part of the Mellin variable | None |
| `out` | count | items | Number of output items | Whole number |
| `out_var` | count | items | Number of variance items | Whole number |
| `scratch` | count | items | Work length | At least the value of `FFTLOG.FHT_U_SCRATCH_LEN` |

**Result:** One column: `re, im` of each output item, then the `out_var` values (three per item).

**Errors:** `#NUM!` for an invalid input; `#VALUE!` for a bad argument type or another C status.

**Example:** `=FFTLOG.MELLIN_U(A1:A8, B1:B8, 0.1, 0.5, 5, 5, FFTLOG.FHT_U_SCRATCH_LEN(8))`.

**Method:** The add-in calls `rm_fftlog_mellin_u`.

### `FFTLOG.AMPLITUDE_PHASE_STD`

**In plain words:** The standard deviations of the amplitude and the phase of a complex value.

**Call:** `=FFTLOG.AMPLITUDE_PHASE_STD(re, im, var_re, var_im, cov)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re` | number | value unit | Real part | None |
| `im` | number | value unit | Imaginary part | None |
| `var_re` | number | value unit squared | Variance of `re` | 0 or more |
| `var_im` | number | value unit squared | Variance of `im` | 0 or more |
| `cov` | number | value unit squared | Covariance of `re` and `im` | Must fit the two variances |

**Result:** One row: the amplitude (in units of `re`) and the phase (in radian).

**Errors:** `#NUM!` for an invalid input (fix: use valid variances).

**Example:** `=FFTLOG.AMPLITUDE_PHASE_STD(3, 4, 0.01, 0.01, 0)`.

**Method:** The add-in calls `rm_fftlog_amplitude_phase_std`.

## Errors

- `#NUM!`: the C library says the input is invalid or the result overflows. A count above 2^53 also gives `#NUM!`.
- `#VALUE!`: an argument has the wrong type, an array has the wrong shape, or the C library gives another status.

## Number types

Every number is a 64-bit floating-point number (`double`). A count is a whole number below 2^53, so it is exact.

## Accuracy

Each function calls the C library and returns its result bit for bit. The test harness checks each function against the fixture rows of the C library, with the same bits.

## Release notes

The add-in is not published. There is no released version. See `CHANGELOG.md` for changes.

## Help

Open an issue in the repository of the project. Give the Excel version, the formula and the printed result.

## Technical notes

### Build

The gate builds the add-in with mingw-w64 and the Rust target `x86_64-pc-windows-gnu`:

```text
cargo build --offline --locked --release --target x86_64-pc-windows-gnu -p ricemath-fftlog-capi
x86_64-w64-mingw32-gcc -shared -static-libgcc excel-xll/src/xll.c <capi library> -o target/xll/ricemath_fftlog.xll
```

`tools/gate.sh` has the full commands. The output is `target/xll/ricemath_fftlog.xll`. The build has no signing step.

### The declarations

The file `excel-xll/src/xll_abi.h` holds our own declarations of the Excel C API (`XLOPER12`, the type bits, the error codes and the callback form). The text is our own and it uses the public reference for the interface facts only. No Microsoft SDK file is in the tree, and the build does not fetch one. The size checks (`_Static_assert`) pin the layout of `XLOPER12` (32 bytes, `xltype` at offset 24).

### Lint and tests

- The gate compiles with gcc flags `-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow` and more.
- The gate runs clang-tidy (`excel-xll/.clang-tidy`) and cppcheck.
- The gate runs the harness `target/xll/harness.exe` under wine. The harness loads the XLL, runs `xlAutoOpen`, calls each function, and replays the fixture rows.
- The wine prefix is `target/xll/wine`. The gate sets `WINEDLLOVERRIDES="mscoree,mshtml="` so that wine does not ask for extra packages.
- A lint exception is written as `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.
- The harness also reads this page. It fails when the example block below differs from the printed output, and when a registered Excel name is missing from this page. It prints the first differing line.

## Example

The harness prints the results of three functions of different modules and one `#NUM!` case, with 12 significant digits. The lines below are checked by the harness.

<!-- expected output of the XLL harness example -->
```text
=FFTLOG.LN_GAMMA(0.25, 0.5)  ->  0.340250420408 -1.19518300989
=FFTLOG.LOW_RINGING_OFFSET(0.5, 0, 0.1, 0)  ->  -0.0276428015007
=FFTLOG.RECIPROCAL_CENTER(2, 0.25)  ->  0.642012708344
=FFTLOG.LN_GAMMA(0, 0)  ->  #NUM!
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fftlog/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fftlog/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
