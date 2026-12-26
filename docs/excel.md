# FFTLog functions for Excel (Office.js add-in)

**Languages:** [Rust](https://github.com/ricemath/ricemath-fftlog/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fftlog/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fftlog/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fftlog/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fftlog/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fftlog/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fftlog/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fftlog/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fftlog/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/pages/under-construction.md#vb)

This add-in gives you the FFTLog functions as custom functions in Excel. The functions turn function values on a logarithmic grid into values on a partner grid. They use the Hankel transform and the FFTLog method. They also give the Mellin transform, the spherical Bessel transform, the standard uncertainty of each output, and the logarithm of the gamma function of a complex number. See [the function pages](pages/functions.md) for the mathematics.

The add-in runs in Excel on the web, on Mac and on Windows. All names start with `FFTLOG.` All numbers are double precision (`f64`). The Rust code is built to WebAssembly and runs in the browser pane of Excel.

There is also an XLL add-in for Excel for Windows only: see [the XLL page](excel-xll.md). Both add-ins use the same names `FFTLOG.<ID>`. Load only one of them at a time.

## Install

Status: nothing is published. There is no AppSource entry and no npm package. The XLL add-in is a separate build chain. Use the add-in from a clone of the repository. The steps are in the section Build and sideload.

### Build and sideload

These steps are owner steps. The gate does not run them. The URLs in the manifest are placeholders.

1. Owner step: build the add-in files with `node excel/tools/addin.mjs build target/excel/dist`.
2. Owner step: serve the folder `target/excel/dist` over HTTPS on `localhost:3000`. Excel does not load an add-in over plain HTTP.
3. Owner step: in Excel, choose Insert > Add-ins > Upload My Add-in. Choose the file `manifest.xml` from the folder `target/excel/dist`.
4. Owner step: the online `office-addin-manifest validate` tool checks the manifest. Run it before you share the add-in. The gate does not run it.

## Quick start

Type these formulas in a sheet. The add-in must be loaded.

```text
=FFTLOG.LN_GAMMA(0.25, 0.125)
=FFTLOG.LOG_GRID(-1, 0.1, 3)
```

The first formula gives one row with two cells: the real part and the imaginary part. The second formula gives `#NUM!` because `center` is not above 0. The section Example gives the printed values.

## Functions

The index gives each function. The column Rust function names the function of the Rust crate that the add-in calls through the WebAssembly module. A function that returns many values returns them as one column or one matrix. In Excel 365, the values spill. A count (`n`) must be a whole number from 0 to 2147483647.

The Rust function `hankel_ogata` takes a callback. It has no Excel form, and the add-in has no function for it. The same holds for the complex type and the memory size function of the wrapper.

| Excel name | Arguments | Rust function |
| --- | --- | --- |
| `FFTLOG.LN_GAMMA` | re, im | `ln_gamma` |
| `FFTLOG.COEFFICIENTS` | mu, bias, n, dln, offset | `coefficients` |
| `FFTLOG.LOW_RINGING_OFFSET` | mu, bias, dln, initial | `low_ringing_offset` |
| `FFTLOG.LOG_GRID` | center, dln, n | `log_grid` |
| `FFTLOG.RECIPROCAL_CENTER` | center, offset | `reciprocal_center` |
| `FFTLOG.FHT_SCRATCH_LEN` | n | `fht_scratch_len` |
| `FFTLOG.FHT` | a, mu, dln, offset, bias | `fht` |
| `FFTLOG.IFHT` | a, mu, dln, offset, bias | `ifht` |
| `FFTLOG.MELLIN_SCRATCH_LEN` | n | `mellin_scratch_len` |
| `FFTLOG.MELLIN` | a, dln, c | `mellin` |
| `FFTLOG.INVERSE_MELLIN` | m, dln, c | `inverse_mellin` |
| `FFTLOG.SPHERICAL_BESSEL` | a, l, dln, offset, bias | `spherical_bessel` |
| `FFTLOG.ISPHERICAL_BESSEL` | a, l, dln, offset, bias | `ispherical_bessel` |
| `FFTLOG.FHT_U_SCRATCH_LEN` | n | `fht_u_scratch_len` |
| `FFTLOG.FHT_U` | a, stdDev, mu, dln, offset, bias | `fht_u` |
| `FFTLOG.IFHT_U` | a, stdDev, mu, dln, offset, bias | `ifht_u` |
| `FFTLOG.SPHERICAL_BESSEL_U` | a, stdDev, l, dln, offset, bias | `spherical_bessel_u` |
| `FFTLOG.ISPHERICAL_BESSEL_U` | a, stdDev, l, dln, offset, bias | `ispherical_bessel_u` |
| `FFTLOG.MELLIN_U` | a, stdDev, dln, c | `mellin_u` |
| `FFTLOG.AMPLITUDE_PHASE_STD` | re, im, varRe, varIm, cov | `amplitude_phase_std` |

Units: `dln` and `offset` are in natural-log units. `center` is in the unit of your grid. Other values are dimensionless unless the function says otherwise.

### `FFTLOG.LN_GAMMA`

**In plain words:** Natural logarithm of the complex gamma function.

**Call:** `=FFTLOG.LN_GAMMA(re, im)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re` | number | none | Real part of z | dimensionless, finite |
| `im` | number | none | Imaginary part of z | dimensionless, finite |

**Result:** A matrix with 1x2 cells (rows x columns).

**Errors:** `#NUM!` when an input is not valid (cause: an argument is outside its limits; fix: use a value inside the limits). `#VALUE!` when the wrapper reports another failure.

**Example:** `=FFTLOG.LN_GAMMA(0.25, 0.125)`. In the example the range `A1:A4` holds 1, 2, 3, 4 and `C1:C4` holds 0.1. The first cells of the result are:

```text
1.16712474544  -0.491649209204
```

**Method:** The add-in calls the Rust function `ln_gamma` of the wasm wrapper.

### `FFTLOG.COEFFICIENTS`

**In plain words:** Coefficients of the FFTLog transform as interleaved re, im values.

**Call:** `=FFTLOG.COEFFICIENTS(mu, bias, n, dln, offset)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | number | none | Order of the transform | dimensionless, finite |
| `bias` | number | none | Power-law bias | dimensionless, finite |
| `n` | number | none | Number of grid points | whole number, 0 to 2147483647 |
| `dln` | number | natural-log | Grid step in natural-log units | finite, not zero |
| `offset` | number | natural-log | Low-ringing offset in natural-log units | finite |

**Result:** A matrix with 10x1 cells (rows x columns).

**Errors:** `#NUM!` when an input is not valid (cause: an argument is outside its limits; fix: use a value inside the limits). `#VALUE!` when the wrapper reports another failure.

**Example:** `=FFTLOG.COEFFICIENTS(0, 0, 8, 0.1, 0)`. In the example the range `A1:A4` holds 1, 2, 3, 4 and `C1:C4` holds 0.1. The first cells of the result are:

```text
1
0
-0.479914697117
```

**Method:** The add-in calls the Rust function `coefficients` of the wasm wrapper.

### `FFTLOG.LOW_RINGING_OFFSET`

**In plain words:** Low-ringing offset of the transform.

**Call:** `=FFTLOG.LOW_RINGING_OFFSET(mu, bias, dln, initial)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | number | none | Order of the transform | dimensionless, finite |
| `bias` | number | none | Power-law bias | dimensionless, finite |
| `dln` | number | natural-log | Grid step in natural-log units | finite, not zero |
| `initial` | number | natural-log | Start value of the offset in natural-log units | finite |

**Result:** A number.

**Errors:** `#NUM!` when an input is not valid (cause: an argument is outside its limits; fix: use a value inside the limits). `#VALUE!` when the wrapper reports another failure.

**Example:** `=FFTLOG.LOW_RINGING_OFFSET(0.5, 0, 0.1, 0)`. In the example the range `A1:A4` holds 1, 2, 3, 4 and `C1:C4` holds 0.1. The first cells of the result are:

```text
-0.0276428015007
```

**Method:** The add-in calls the Rust function `low_ringing_offset` of the wasm wrapper.

### `FFTLOG.LOG_GRID`

**In plain words:** Points of the logarithmic grid.

**Call:** `=FFTLOG.LOG_GRID(center, dln, n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `center` | number | none | Center of the grid | finite, greater than zero |
| `dln` | number | natural-log | Grid step in natural-log units | finite, not zero |
| `n` | number | none | Number of points | whole number, 0 to 2147483647 |

**Result:** A matrix with 3x1 cells (rows x columns).

**Errors:** `#NUM!` when an input is not valid (cause: an argument is outside its limits; fix: use a value inside the limits). `#VALUE!` when the wrapper reports another failure.

**Example:** `=FFTLOG.LOG_GRID(2, 0.1, 3)`. In the example the range `A1:A4` holds 1, 2, 3, 4 and `C1:C4` holds 0.1. The first cells of the result are:

```text
1.80967483607
2
2.21034183615
```

**Method:** The add-in calls the Rust function `log_grid` of the wasm wrapper.

### `FFTLOG.RECIPROCAL_CENTER`

**In plain words:** Center of the reciprocal grid.

**Call:** `=FFTLOG.RECIPROCAL_CENTER(center, offset)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `center` | number | none | Center of the grid | finite, greater than zero |
| `offset` | number | natural-log | Low-ringing offset in natural-log units | finite |

**Result:** A number.

**Errors:** `#NUM!` when an input is not valid (cause: an argument is outside its limits; fix: use a value inside the limits). `#VALUE!` when the wrapper reports another failure.

**Example:** `=FFTLOG.RECIPROCAL_CENTER(2, 0.1)`. In the example the range `A1:A4` holds 1, 2, 3, 4 and `C1:C4` holds 0.1. The first cells of the result are:

```text
0.552585459038
```

**Method:** The add-in calls the Rust function `reciprocal_center` of the wasm wrapper.

### `FFTLOG.FHT_SCRATCH_LEN`

**In plain words:** Scratch size of the transform.

**Call:** `=FFTLOG.FHT_SCRATCH_LEN(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | number | none | Number of samples | whole number, 0 to 2147483647 |

**Result:** A number.

**Errors:** `#NUM!` when an input is not valid (cause: an argument is outside its limits; fix: use a value inside the limits). `#VALUE!` when the wrapper reports another failure.

**Example:** `=FFTLOG.FHT_SCRATCH_LEN(8)`. In the example the range `A1:A4` holds 1, 2, 3, 4 and `C1:C4` holds 0.1. The first cells of the result are:

```text
13
```

**Method:** The add-in calls the Rust function `fht_scratch_len` of the wasm wrapper.

### `FFTLOG.FHT`

**In plain words:** Fast Hankel transform of real samples on a logarithmic grid.

**Call:** `=FFTLOG.FHT(a, mu, dln, offset, bias)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | range | sample unit | Samples, a range read row by row | sample units |
| `mu` | number | none | Order of the transform | dimensionless, finite |
| `dln` | number | natural-log | Grid step in natural-log units | finite, not zero |
| `offset` | number | natural-log | Low-ringing offset in natural-log units | finite |
| `bias` | number | none | Power-law bias | dimensionless, finite |

**Result:** A matrix with 4x1 cells (rows x columns).

**Errors:** `#NUM!` when an input is not valid (cause: an argument is outside its limits; fix: use a value inside the limits). `#VALUE!` when the wrapper reports another failure.

**Example:** `=FFTLOG.FHT(A1:A4, 0, 0.1, 0, 0)`. In the example the range `A1:A4` holds 1, 2, 3, 4 and `C1:C4` holds 0.1. The first cells of the result are:

```text
1.12936003742
2.35301720472
3.94960367828
```

**Method:** The add-in calls the Rust function `fht` of the wasm wrapper.

### `FFTLOG.IFHT`

**In plain words:** Inverse fast Hankel transform of real samples on a logarithmic grid.

**Call:** `=FFTLOG.IFHT(a, mu, dln, offset, bias)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | range | sample unit | Samples, a range read row by row | sample units |
| `mu` | number | none | Order of the transform | dimensionless, finite |
| `dln` | number | natural-log | Grid step in natural-log units | finite, not zero |
| `offset` | number | natural-log | Low-ringing offset in natural-log units | finite |
| `bias` | number | none | Power-law bias | dimensionless, finite |

**Result:** A matrix with 4x1 cells (rows x columns).

**Errors:** `#NUM!` when an input is not valid (cause: an argument is outside its limits; fix: use a value inside the limits). `#VALUE!` when the wrapper reports another failure.

**Example:** `=FFTLOG.IFHT(A1:A4, 0, 0.1, 0, 0)`. In the example the range `A1:A4` holds 1, 2, 3, 4 and `C1:C4` holds 0.1. The first cells of the result are:

```text
7.42190037006
-3.93952312792
10.2421440109
```

**Method:** The add-in calls the Rust function `ifht` of the wasm wrapper.

### `FFTLOG.MELLIN_SCRATCH_LEN`

**In plain words:** Scratch size of the Mellin transform.

**Call:** `=FFTLOG.MELLIN_SCRATCH_LEN(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | number | none | Number of samples | whole number, 1 to 2147483647 |

**Result:** A number.

**Errors:** `#NUM!` when an input is not valid (cause: an argument is outside its limits; fix: use a value inside the limits). `#VALUE!` when the wrapper reports another failure.

**Example:** `=FFTLOG.MELLIN_SCRATCH_LEN(8)`. In the example the range `A1:A4` holds 1, 2, 3, 4 and `C1:C4` holds 0.1. The first cells of the result are:

```text
8
```

**Method:** The add-in calls the Rust function `mellin_scratch_len` of the wasm wrapper.

### `FFTLOG.MELLIN`

**In plain words:** Mellin transform of real samples on a logarithmic grid.

**Call:** `=FFTLOG.MELLIN(a, dln, c)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | range | sample unit | Samples, a range read row by row | sample units |
| `dln` | number | natural-log | Grid step in natural-log units | finite, not zero |
| `c` | number | none | Real part of the Mellin variable | dimensionless, finite |

**Result:** A matrix with 8x1 cells (rows x columns).

**Errors:** `#NUM!` when an input is not valid (cause: an argument is outside its limits; fix: use a value inside the limits). `#VALUE!` when the wrapper reports another failure.

**Example:** `=FFTLOG.MELLIN(A1:A4, 0.1, 0)`. In the example the range `A1:A4` holds 1, 2, 3, 4 and `C1:C4` holds 0.1. The first cells of the result are:

```text
1
0
-2.22044604925e-17
```

**Method:** The add-in calls the Rust function `mellin` of the wasm wrapper.

### `FFTLOG.INVERSE_MELLIN`

**In plain words:** Inverse Mellin transform of complex samples on a logarithmic grid.

**Call:** `=FFTLOG.INVERSE_MELLIN(m, dln, c)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | range | sample unit | Interleaved re, im samples, a range read row by row | sample units |
| `dln` | number | natural-log | Grid step in natural-log units | finite, not zero |
| `c` | number | none | Real part of the Mellin variable | dimensionless, finite |

**Result:** A matrix with 4x1 cells (rows x columns).

**Errors:** `#NUM!` when an input is not valid (cause: an argument is outside its limits; fix: use a value inside the limits). `#VALUE!` when the wrapper reports another failure.

**Example:** `=FFTLOG.INVERSE_MELLIN(A1:B4, 0.1, 0)`. In the example the range `A1:A4` holds 1, 2, 3, 4 and `C1:C4` holds 0.1. The first cells of the result are:

```text
-8.1066017178
13.1066017178
13.1066017178
```

**Method:** The add-in calls the Rust function `inverse_mellin` of the wasm wrapper.

### `FFTLOG.SPHERICAL_BESSEL`

**In plain words:** Spherical Bessel transform of real samples.

**Call:** `=FFTLOG.SPHERICAL_BESSEL(a, l, dln, offset, bias)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | range | sample unit | Samples, a range read row by row | sample units |
| `l` | number | none | Order of the transform | dimensionless, finite |
| `dln` | number | natural-log | Grid step in natural-log units | finite, not zero |
| `offset` | number | natural-log | Low-ringing offset in natural-log units | finite |
| `bias` | number | none | Power-law bias | dimensionless, finite |

**Result:** A matrix with 4x1 cells (rows x columns).

**Errors:** `#NUM!` when an input is not valid (cause: an argument is outside its limits; fix: use a value inside the limits). `#VALUE!` when the wrapper reports another failure.

**Example:** `=FFTLOG.SPHERICAL_BESSEL(A1:A4, 1, 0.1, 0, 0)`. In the example the range `A1:A4` holds 1, 2, 3, 4 and `C1:C4` holds 0.1. The first cells of the result are:

```text
4.08626831191
2.51820801882
1.42934314456
```

**Method:** The add-in calls the Rust function `spherical_bessel` of the wasm wrapper.

### `FFTLOG.ISPHERICAL_BESSEL`

**In plain words:** Inverse spherical Bessel transform of real samples.

**Call:** `=FFTLOG.ISPHERICAL_BESSEL(a, l, dln, offset, bias)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | range | sample unit | Samples, a range read row by row | sample units |
| `l` | number | none | Order of the transform | dimensionless, finite |
| `dln` | number | natural-log | Grid step in natural-log units | finite, not zero |
| `offset` | number | natural-log | Low-ringing offset in natural-log units | finite |
| `bias` | number | none | Power-law bias | dimensionless, finite |

**Result:** A matrix with 4x1 cells (rows x columns).

**Errors:** `#NUM!` when an input is not valid (cause: an argument is outside its limits; fix: use a value inside the limits). `#VALUE!` when the wrapper reports another failure.

**Example:** `=FFTLOG.ISPHERICAL_BESSEL(A1:A4, 1, 0.1, 0, 0)`. In the example the range `A1:A4` holds 1, 2, 3, 4 and `C1:C4` holds 0.1. The first cells of the result are:

```text
2.16532078024
1.6431184788
0.627006110465
```

**Method:** The add-in calls the Rust function `ispherical_bessel` of the wasm wrapper.

### `FFTLOG.FHT_U_SCRATCH_LEN`

**In plain words:** Scratch size of the transforms with uncertainty.

**Call:** `=FFTLOG.FHT_U_SCRATCH_LEN(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | number | none | Number of samples | whole number, 1 to 2147483647 |

**Result:** A number.

**Errors:** `#NUM!` when an input is not valid (cause: an argument is outside its limits; fix: use a value inside the limits). `#VALUE!` when the wrapper reports another failure.

**Example:** `=FFTLOG.FHT_U_SCRATCH_LEN(8)`. In the example the range `A1:A4` holds 1, 2, 3, 4 and `C1:C4` holds 0.1. The first cells of the result are:

```text
16
```

**Method:** The add-in calls the Rust function `fht_u_scratch_len` of the wasm wrapper.

### `FFTLOG.FHT_U`

**In plain words:** Fast Hankel transform with the standard uncertainty of each value.

**Call:** `=FFTLOG.FHT_U(a, stdDev, mu, dln, offset, bias)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | range | sample unit | Samples, a range read row by row | sample units |
| `stdDev` | range | sample unit | One standard uncertainty, or one per sample in a range | sample units, not negative |
| `mu` | number | none | Order of the transform | dimensionless, finite |
| `dln` | number | natural-log | Grid step in natural-log units | finite, not zero |
| `offset` | number | natural-log | Low-ringing offset in natural-log units | finite |
| `bias` | number | none | Power-law bias | dimensionless, finite |

**Result:** A matrix with 4x2 cells (rows x columns).

**Errors:** `#NUM!` when an input is not valid (cause: an argument is outside its limits; fix: use a value inside the limits). `#VALUE!` when the wrapper reports another failure.

**Example:** `=FFTLOG.FHT_U(A1:A4, C1:C4, 0, 0.1, 0, 0)`. In the example the range `A1:A4` holds 1, 2, 3, 4 and `C1:C4` holds 0.1. The first cells of the result are:

```text
1.12936003742  0.0866924920105
2.35301720472  0.0866924920105
3.94960367828  0.0866924920105
```

**Method:** The add-in calls the Rust function `fht_u` of the wasm wrapper.

### `FFTLOG.IFHT_U`

**In plain words:** Inverse fast Hankel transform with the standard uncertainty of each value.

**Call:** `=FFTLOG.IFHT_U(a, stdDev, mu, dln, offset, bias)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | range | sample unit | Samples, a range read row by row | sample units |
| `stdDev` | range | sample unit | One standard uncertainty, or one per sample in a range | sample units, not negative |
| `mu` | number | none | Order of the transform | dimensionless, finite |
| `dln` | number | natural-log | Grid step in natural-log units | finite, not zero |
| `offset` | number | natural-log | Low-ringing offset in natural-log units | finite |
| `bias` | number | none | Power-law bias | dimensionless, finite |

**Result:** A matrix with 4x2 cells (rows x columns).

**Errors:** `#NUM!` when an input is not valid (cause: an argument is outside its limits; fix: use a value inside the limits). `#VALUE!` when the wrapper reports another failure.

**Example:** `=FFTLOG.IFHT_U(A1:A4, C1:C4, 0, 0.1, 0, 0)`. In the example the range `A1:A4` holds 1, 2, 3, 4 and `C1:C4` holds 0.1. The first cells of the result are:

```text
7.42190037006  0.63909705852
-3.93952312792  0.63909705852
10.2421440109  0.63909705852
```

**Method:** The add-in calls the Rust function `ifht_u` of the wasm wrapper.

### `FFTLOG.SPHERICAL_BESSEL_U`

**In plain words:** Spherical Bessel transform with the standard uncertainty of each value.

**Call:** `=FFTLOG.SPHERICAL_BESSEL_U(a, stdDev, l, dln, offset, bias)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | range | sample unit | Samples, a range read row by row | sample units |
| `stdDev` | range | sample unit | One standard uncertainty, or one per sample in a range | sample units, not negative |
| `l` | number | none | Order of the transform | dimensionless, finite |
| `dln` | number | natural-log | Grid step in natural-log units | finite, not zero |
| `offset` | number | natural-log | Low-ringing offset in natural-log units | finite |
| `bias` | number | none | Power-law bias | dimensionless, finite |

**Result:** A matrix with 4x2 cells (rows x columns).

**Errors:** `#NUM!` when an input is not valid (cause: an argument is outside its limits; fix: use a value inside the limits). `#VALUE!` when the wrapper reports another failure.

**Example:** `=FFTLOG.SPHERICAL_BESSEL_U(A1:A4, C1:C4, 1, 0.1, 0, 0)`. In the example the range `A1:A4` holds 1, 2, 3, 4 and `C1:C4` holds 0.1. The first cells of the result are:

```text
4.08626831191  0.125279716334
2.51820801882  0.125197961811
1.42934314456  0.125129930235
```

**Method:** The add-in calls the Rust function `spherical_bessel_u` of the wasm wrapper.

### `FFTLOG.ISPHERICAL_BESSEL_U`

**In plain words:** Inverse spherical Bessel transform with the standard uncertainty of each value.

**Call:** `=FFTLOG.ISPHERICAL_BESSEL_U(a, stdDev, l, dln, offset, bias)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | range | sample unit | Samples, a range read row by row | sample units |
| `stdDev` | range | sample unit | One standard uncertainty, or one per sample in a range | sample units, not negative |
| `l` | number | none | Order of the transform | dimensionless, finite |
| `dln` | number | natural-log | Grid step in natural-log units | finite, not zero |
| `offset` | number | natural-log | Low-ringing offset in natural-log units | finite |
| `bias` | number | none | Power-law bias | dimensionless, finite |

**Result:** A matrix with 4x2 cells (rows x columns).

**Errors:** `#NUM!` when an input is not valid (cause: an argument is outside its limits; fix: use a value inside the limits). `#VALUE!` when the wrapper reports another failure.

**Example:** `=FFTLOG.ISPHERICAL_BESSEL_U(A1:A4, C1:C4, 1, 0.1, 0, 0)`. In the example the range `A1:A4` holds 1, 2, 3, 4 and `C1:C4` holds 0.1. The first cells of the result are:

```text
2.16532078024  0.0816163457945
1.6431184788  0.0816841533636
0.627006110465  0.0817639471674
```

**Method:** The add-in calls the Rust function `ispherical_bessel_u` of the wasm wrapper.

### `FFTLOG.MELLIN_U`

**In plain words:** Mellin transform with the covariance of each complex value.

**Call:** `=FFTLOG.MELLIN_U(a, stdDev, dln, c)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | range | sample unit | Samples, a range read row by row | sample units |
| `stdDev` | range | sample unit | One standard uncertainty, or one per sample in a range | sample units, not negative |
| `dln` | number | natural-log | Grid step in natural-log units | finite, not zero |
| `c` | number | none | Real part of the Mellin variable | dimensionless, finite |

**Result:** A matrix with 4x5 cells (rows x columns).

**Errors:** `#NUM!` when an input is not valid (cause: an argument is outside its limits; fix: use a value inside the limits). `#VALUE!` when the wrapper reports another failure.

**Example:** `=FFTLOG.MELLIN_U(A1:A4, C1:C4, 0.1, 0)`. In the example the range `A1:A4` holds 1, 2, 3, 4 and `C1:C4` holds 0.1. The first cells of the result are:

```text
1  0  0.0004  0  0
-2.22044604925e-17  0.282842712475  0.0002  0.0002  0
-1.22464679915e-17  -0.2  0  0.0004  2.44929359829e-20
```

**Method:** The add-in calls the Rust function `mellin_u` of the wasm wrapper.

### `FFTLOG.AMPLITUDE_PHASE_STD`

**In plain words:** Standard uncertainty of the amplitude and the phase of a complex value.

**Call:** `=FFTLOG.AMPLITUDE_PHASE_STD(re, im, varRe, varIm, cov)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re` | number | none | Real part of the value | finite |
| `im` | number | none | Imaginary part of the value | finite |
| `varRe` | number | none | Variance of re | squared unit of re, not negative |
| `varIm` | number | none | Variance of im | squared unit of re, not negative |
| `cov` | number | none | Covariance of re and im | squared unit of re |

**Result:** A matrix with 1x2 cells (rows x columns).

**Errors:** `#NUM!` when an input is not valid (cause: an argument is outside its limits; fix: use a value inside the limits). `#VALUE!` when the wrapper reports another failure.

**Example:** `=FFTLOG.AMPLITUDE_PHASE_STD(3, 4, 0.01, 0.01, 0)`. In the example the range `A1:A4` holds 1, 2, 3, 4 and `C1:C4` holds 0.1. The first cells of the result are:

```text
0.1  0.02
```

**Method:** The add-in calls the Rust function `amplitude_phase_std` of the wasm wrapper.

## Errors

- `#NUM!`: an input is not valid. The wrapper reports the kind `invalid-input` or `null`. The hover message names the argument and the reason, for example `center: must be finite and positive`.
- `#VALUE!`: the wrapper reports another kind of failure, for example `std_dev: needs one value or one per sample`.
- A range with a text cell gives `#NUM!` and the message `must hold numbers only`.

Excel shows the message when you hover over the cell. The mapping is in `excel/src/engine.ts`.

## Number types

Every number is a 64-bit floating-point number. A count is a whole number, so it is exact. A function that returns a size gives a number, or digit text when the size is above 2^53.

## Accuracy

Each function equals the wrapper function bit for bit. The tests replay the fixture rows of `tests/fixtures/values.tsv` and compare with the same tolerance as the Rust tests.

## Release notes

The add-in is not published. There is no released version. See `CHANGELOG.md` for changes.

## Help

Open an issue in the repository of the project. Give the Excel version, the formula and the printed result.

## Technical notes

### How it works

One shared runtime page (`excel/src/functions.html`) loads the wasm module and associates every function with its name. The file `functions.json` is generated from the JSDoc comments of `excel/src/functions.ts`. The gate checks that it is current with `node excel/tools/addin.mjs functions-json --check`. The mathematics is in the Rust code. The TypeScript code only checks arguments and maps errors.

### Lint and tests

- The gate runs `tsc`, `eslint` and `prettier` on `excel/`, and runs every `excel/tests/*.test.ts` with `node --test`. The tests need no Excel.
- On the host, install the tools with `npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node`.
- A lint exception is written as `// eslint-disable-next-line <rule> -- <reason>`.
- The test `excel/tests/docs.test.ts` runs the example and compares its output with the block in the section Example. It also checks that the `ts` block equals the source and that this page names every id of `functions.json`.

## Example

The example loads the wasm module from its first argument and prints five formulas with 12 significant digits and two error cells. Run it with `node --experimental-strip-types excel/examples/example.ts <wasm file>`. The lines below are checked by the test.

<!-- expected output of excel/examples/example.ts -->
```text
=FFTLOG.LN_GAMMA(0.25, 0.125)                1.16712474544
=FFTLOG.LOG_GRID(2, 0.1, 3)                  1.80967483607
=FFTLOG.RECIPROCAL_CENTER(2, 0.1)            0.552585459038
=FFTLOG.FHT_SCRATCH_LEN(8)                   13
=FFTLOG.FHT(A1:A4, 0, 0.1, 0, 0)             1.12936003742
=FFTLOG.LOG_GRID(-1, 0.1, 3)                 #NUM! (center: must be finite and positive)
=FFTLOG.FHT_U(A1:A4, B1:B2, 0, 0.1, 0, 0)    #VALUE! (std_dev: needs one value or one per sample)
```

The source:

```ts
import { readFileSync } from "node:fs";
import * as wrapper from "../../wasm/js/index.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const path = process.argv[2];
if (path === undefined) {
  throw new Error("usage: node --experimental-strip-types example.ts <wasm file>");
}
await wrapper.init(readFileSync(path));
setEngine({ f64: wrapper });

/** The cell text for a result: the first number of a range, 12 significant digits. */
function show(value: number | string | number[][]): string {
  if (typeof value === "string") {
    return value;
  }
  const first = typeof value === "number" ? value : (value[0] ?? [])[0];
  return typeof first === "number" ? String(Number(first.toPrecision(12))) : "";
}

/** Print one row of the table: the formula and the cell as Excel shows it. */
function row(formula: string, run: () => number | string | number[][]): void {
  let cell: string;
  try {
    cell = show(run());
  } catch (error: unknown) {
    const code = error instanceof Error && "code" in error ? String(error.code) : "#VALUE!";
    const text = error instanceof Error ? error.message.slice(code.length + 1) : String(error);
    cell = `${code} (${text})`;
  }
  console.log(`${formula.padEnd(44)} ${cell}`);
}

const samples = [[1], [2], [3], [4]];
row("=FFTLOG.LN_GAMMA(0.25, 0.125)", () => functions.lnGamma(0.25, 0.125));
row("=FFTLOG.LOG_GRID(2, 0.1, 3)", () => functions.logGrid(2, 0.1, 3));
row("=FFTLOG.RECIPROCAL_CENTER(2, 0.1)", () => functions.reciprocalCenter(2, 0.1));
row("=FFTLOG.FHT_SCRATCH_LEN(8)", () => functions.fhtScratchLen(8));
row("=FFTLOG.FHT(A1:A4, 0, 0.1, 0, 0)", () => functions.fht(samples, 0, 0.1, 0, 0));
row("=FFTLOG.LOG_GRID(-1, 0.1, 3)", () => functions.logGrid(-1, 0.1, 3));
row("=FFTLOG.FHT_U(A1:A4, B1:B2, 0, 0.1, 0, 0)", () =>
  functions.fhtU(samples, [[1], [1]], 0, 0.1, 0, 0),
);
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fftlog/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fftlog/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
