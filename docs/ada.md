# Ada crate ricemath_fftlog

**Languages:** [Rust](https://github.com/ricemath/ricemath-fftlog/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fftlog/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fftlog/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fftlog/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fftlog/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fftlog/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-fftlog/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fftlog/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fftlog/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/pages/under-construction.md#vb)

This crate turns function values on a logarithmic grid into values on a partner grid. It uses the Hankel transform and the FFTLog method. It also gives the Mellin transform, the Hankel integral for one value of `k`, the standard uncertainty of each output, and the logarithm of the gamma function of a complex number.

It is a native Ada 2022 port of every public function of the Rust crate. An error is a value, not an exception. Each unit is generic over a floating-point type (`type Real is digits <>`).

## Install

The crate is not in the Alire index yet. Make a copy of this repository first:

```text
git clone https://github.com/ricemath/ricemath-fftlog
```

With Alire: in your own crate, add the crate of `ada/alire.toml` from the copy.

```text
alr with ricemath_fftlog --use=<path of the copy>/ada
```

With `gprbuild`: add the project file of the copy to your own project file.

```text
with "../ricemath-fftlog/ada/ricemath_fftlog.gpr";
```

Use GNAT with Ada 2022 support. Build with `-gnat2022`.

## Quick start

Each unit is generic. Make one instance of each unit that you use. The example below finds ln gamma of a complex number. A call gives its result in an `out` or `in out` parameter and its error in `Status`. Check `Status.Ok` after each call. Its output is in the section Example at the end of this page.

```ada
package Cx is new Ricemath_Fftlog.Complex_Types (Long_Float);
package Ops is new Ricemath_Fftlog.Float_Ops (Long_Float);
package Gam is new Ricemath_Fftlog.Gamma (Long_Float, Cx, Ops);

Value  : Cx.Complex := Cx.Zero;
Status : Ricemath_Fftlog.Outcome;
...
Gam.Ln_Gamma (Cx.New_Complex (0.25, 0.125), Value, Status);
if Status.Ok then
   Put_Line (Long_Float'Image (Value.Re));
else
   Put_Line ("error");
end if;
```

An input that the Rust code refuses gives `Status.Ok = False`. See the section Errors.

## Functions

Each function is in a generic package. The sections below name the procedure or function and its package. The package of `Fht`, `Ifht`, `Fht_Scratch_Len` is `Transform` (`Tr`); `Coefficients` and `Low_Ringing_Offset` are in `Coefficient` (`Co`); `Mellin`, `Inverse_Mellin` and `Scratch_Len` are in `Mellin` (`Mel`); `Spherical_Bessel` and `Ispherical_Bessel` are in `Spherical` (`Sph`); the `U` procedures, `Fht_U_Scratch_Len` and `Amplitude_Phase_Std` are in `Uncertainty` (`Unc`); `Ln_Gamma` is in `Gamma` (`Gam`); `Log_Grid` and `Reciprocal_Center` are in `Grid` (`Gr`); `Hankel_Ogata` and `Bessel_J` are in `Ogata` (no generic parameter for the number type: it uses `Long_Float`).

In the tables, `Real` is the number type of the instance. The examples use `Long_Float`, `N = 8`, `Dln = 0.25`, `Mu = 0.0` and `Bias = 0.0`. The input samples are exp (-x^2 / 2) on the grid from `Log_Grid`. The printed lines come from the program in the section Example.

### `Ln_Gamma`

**In plain words:** It gives the logarithm of the gamma function of a complex number.

**Call:** `procedure Ln_Gamma (Z : Cx.Complex; Value : in out Cx.Complex; Status : out Outcome)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Z` | `Cx.Complex` | none | The argument | Real part above 0; parts of at most 1e6 in size |
| `Value` | `Cx.Complex` | none | ln gamma(z) | Set on success |
| `Status` | `Outcome` | none | Result of the call | `Ok` is True on success |

**Result:** `Value` is ln gamma(z). The imaginary part is the continuous branch.

**Errors:** `Invalid_Input` named `z`. Cause: `Z` is outside the limits. Fix: give a `Z` inside the limits.

**Example:**

```ada
Gam.Ln_Gamma (Cx.New_Complex (0.25, 0.125), Value, Status);
```

```text
ln_gamma = 1.167125 -0.491649i
```

**Method:** The recurrence ln gamma(z) = ln gamma(z + 1) - ln z until the size of z is at least 10, then Stirling's series.

### `Coefficients`

**In plain words:** It fills the complex coefficients of the transform.

**Call:** `procedure Coefficients (Mu, Bias : Real; N : Natural; Dln, Offset : Real; Out_Buf : in out Cx.Complex_Array; Status : out Outcome)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Mu` | `Real` | none | Order of the Bessel kernel | Finite |
| `Bias` | `Real` | none | Power-law bias | Finite |
| `N` | `Natural` | points | Number of points | At least 1 |
| `Dln` | `Real` | natural log | Grid step | Above 0; finite |
| `Offset` | `Real` | natural log | Offset between the two grids | Finite |
| `Out_Buf` | `Cx.Complex_Array` | none | Coefficients | At least `N / 2 + 1` items |
| `Status` | `Outcome` | none | Result of the call | `Ok` is True on success |

**Result:** `Out_Buf` holds the first `N / 2 + 1` coefficients.

**Errors:** `Invalid_Input` named `mu`, `bias`, `n`, `dln` or `offset`; `Length` named `out`; `Overflow` named `coefficients`. Fix: obey the limits.

**Example:**

```ada
Co.Coefficients (Mu, Bias, N, Dln, Offset, Coef, Status);
```

```text
coefficients(1) = 1.000000 0.000000i
```

**Method:** Gamma-function ratios from `Ln_Gamma`, then a phase for the offset.

### `Low_Ringing_Offset`

**In plain words:** It finds the offset that gives little ringing.

**Call:** `procedure Low_Ringing_Offset (Mu, Bias, Dln, Initial : Real; Value : in out Real; Status : out Outcome)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Mu` | `Real` | none | Order of the Bessel kernel | Finite |
| `Bias` | `Real` | none | Power-law bias | Finite |
| `Dln` | `Real` | natural log | Grid step | Above 0; finite |
| `Initial` | `Real` | natural log | Start offset | Finite |
| `Value` | `Real` | natural log | The offset | Set on success |
| `Status` | `Outcome` | none | Result of the call | `Ok` is True on success |

**Result:** `Value` is the allowed offset nearest to `Initial`. Allowed offsets are `Dln` apart.

**Errors:** `Invalid_Input` named `mu`, `bias`, `dln` or `initial`; `Overflow` named `low_ringing_offset`. Fix: obey the limits.

**Example:**

```ada
Co.Low_Ringing_Offset (Mu, Bias, Dln, 0.0, Offset, Status);
```

```text
low_ringing_offset = 0.032081
```

**Method:** Choose the offset so that the phase of the kernel at y = pi / dln is a multiple of pi.

### `Log_Grid`

**In plain words:** It fills a logarithmic grid.

**Call:** `procedure Log_Grid (Center, Dln : Real; Points : in out Cx.Real_Array; Status : out Outcome)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Dln` | `Real` | natural log | Grid step | Above 0; finite |
| `Center` | `Real` | unit of the grid | Middle of the grid | Finite and above 0 |
| `Points` | `Cx.Real_Array` | unit of the grid | The grid | Not empty |
| `Status` | `Outcome` | none | Result of the call | `Ok` is True on success |

**Result:** `Points` holds center * exp ((j - (n - 1) / 2) * dln).

**Errors:** `Invalid_Input` named `center` or `dln`; `Length` named `out`; `Overflow` named `log_grid`. An error leaves `Points` unchanged. Fix: obey the limits.

**Example:**

```ada
Gr.Log_Grid (1.0, Dln, Points, Status);
```

```text
log_grid first three = 0.416862 0.535261 0.687289
```

**Method:** Each point is computed in `Long_Float` and rounded once to `Real`.

### `Reciprocal_Center`

**In plain words:** It gives the middle of the partner grid.

**Call:** `procedure Reciprocal_Center (Center, Offset : Real; Value : in out Real; Status : out Outcome)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Offset` | `Real` | natural log | Offset between the two grids | Finite |
| `Center` | `Real` | unit of the grid | Middle of the first grid | Finite and above 0 |
| `Value` | `Real` | inverse of the unit | Middle of the partner grid | Set on success |
| `Status` | `Outcome` | none | Result of the call | `Ok` is True on success |

**Result:** `Value` is exp (offset) / center.

**Errors:** `Invalid_Input` named `center` or `offset`; `Overflow` named `reciprocal_center`. Fix: obey the limits.

**Example:**

```ada
Gr.Reciprocal_Center (1.0, 0.5, Center, Status);
```

```text
reciprocal_center = 1.648721
```

**Method:** exp (offset - ln (center)) in `Long_Float`, rounded once.

### `Fht_Scratch_Len`

**In plain words:** It tells how many work items `Fht` and `Ifht` need.

**Call:** `function Fht_Scratch_Len (N : Natural) return Length_Result`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `N` | `Natural` | points | Number of points | At least 1 |

**Result:** A `Length_Result`. `Present` is True and `Count` is the number of `Cx.Complex` items.

**Errors:** `Present` is False for `N = 0` or when the size does not fit. Fix: give a length from 1.

**Example:**

```ada
Count (Tr.Fht_Scratch_Len (N))
```

```text
fht_scratch_len = 13
```

**Method:** n + n / 2 + 1 for a power of two. Other lengths need more, for a Bluestein convolution.

### `Fht`

**In plain words:** It computes the Hankel transform of samples on a log grid.

**Call:** `procedure Fht (A : Cx.Real_Array; Mu, Dln, Offset, Bias : Real; Out_Buf : in out Cx.Real_Array; Scratch : in out Cx.Complex_Array; Status : out Outcome)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `A` | `Cx.Real_Array` | unit of the function | Samples on the log grid | Not empty; finite |
| `Mu` | `Real` | none | Order of the Bessel kernel | Finite |
| `Dln` | `Real` | natural log | Grid step | Above 0; finite |
| `Offset` | `Real` | natural log | Offset between the two grids | Finite |
| `Bias` | `Real` | none | Power-law bias | Finite |
| `Out_Buf` | `Cx.Real_Array` | unit of the result | Result | At least `A'Length` items |
| `Scratch` | `Cx.Complex_Array` | none | Work space | At least the scratch length of the call |
| `Status` | `Outcome` | none | Result of the call | `Ok` is True on success |

**Result:** `Out_Buf` holds A(k) = k * integral a(r) J_mu(k r) dr on the partner grid.

**Errors:** `Invalid_Input` named `a`, `mu`, `dln`, `offset` or `bias`; `Length` named `out` or `scratch`; `Overflow` named `fht/ifht`. Cause: a value is outside its limits, or a buffer is short, or a result does not fit. Fix: obey the limits and the scratch length.

**Example:**

```ada
Tr.Fht (Samples, Mu, Dln, Offset, Bias, Result, Scratch, Status);
```

```text
fht(1) = 0.182225
```

**Method:** A Fourier transform of the weighted samples, a product with the coefficients, then the inverse Fourier transform.

### `Ifht`

**In plain words:** It undoes `Fht`.

**Call:** `procedure Ifht (A : Cx.Real_Array; Mu, Dln, Offset, Bias : Real; Out_Buf : in out Cx.Real_Array; Scratch : in out Cx.Complex_Array; Status : out Outcome)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `A` | `Cx.Real_Array` | unit of the function | Samples on the log grid | Not empty; finite |
| `Mu` | `Real` | none | Order of the Bessel kernel | Finite |
| `Dln` | `Real` | natural log | Grid step | Above 0; finite |
| `Offset` | `Real` | natural log | Offset between the two grids | Finite |
| `Bias` | `Real` | none | Power-law bias | Finite |
| `Out_Buf` | `Cx.Real_Array` | unit of the result | Result | At least `A'Length` items |
| `Scratch` | `Cx.Complex_Array` | none | Work space | At least the scratch length of the call |
| `Status` | `Outcome` | none | Result of the call | `Ok` is True on success |

**Result:** `Out_Buf` holds the samples on the first grid.

**Errors:** `Invalid_Input` named `a`, `mu`, `dln`, `offset` or `bias`; `Length` named `out` or `scratch`; `Overflow` named `fht/ifht`. Cause: a value is outside its limits, or a buffer is short, or a result does not fit. Fix: obey the limits and the scratch length. A zero coefficient gives `Invalid_Input` named `offset`.

**Example:**

```ada
Tr.Ifht (Result, Mu, Dln, Offset, Bias, Back, Scratch, Status);
```

```text
ifht(1) = 0.916781
```

**Method:** The steps of `Fht` in reverse, with a division by the coefficients.

### `Scratch_Len`

**In plain words:** It tells how many work items `Mellin` and `Inverse_Mellin` need. It is in the package `Mellin`.

**Call:** `function Scratch_Len (N : Natural) return Tr.Length_Result`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `N` | `Natural` | points | Number of points | At least 1 |

**Result:** A `Length_Result` with the number of `Cx.Complex` items.

**Errors:** `Present` is False for `N = 0` or when the size does not fit.

**Example:**

```ada
Count (Mel.Scratch_Len (N))
```

```text
mellin_scratch_len = 8
```

**Method:** n plus the work length of the Fourier transform.

### `Mellin`

**In plain words:** It computes the Mellin transform on the line with real part `C`.

**Call:** `procedure Mellin (A : Cx.Real_Array; Dln, C : Real; Out_Buf : in out Cx.Complex_Array; Scratch : in out Cx.Complex_Array; Status : out Outcome)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `A` | `Cx.Real_Array` | unit of the function | Samples on the log grid | Not empty; finite |
| `Dln` | `Real` | natural log | Grid step | Above 0; finite |
| `C` | `Real` | none | Real part of the Mellin line | Finite |
| `Out_Buf` | `Cx.Complex_Array` | unit of the function | Result in Fourier order | At least `A'Length` items |
| `Scratch` | `Cx.Complex_Array` | none | Work space | At least the scratch length of the call |
| `Status` | `Outcome` | none | Result of the call | `Ok` is True on success |

**Result:** `Out_Buf (m)` is the integral of a(x) x^(c - 1) dx at t = 2 pi m / (n dln).

**Errors:** `Invalid_Input` named `a`, `dln` or `c`; `Length` named `out` or `scratch`; `Overflow`. Fix: obey the limits.

**Example:**

```ada
Mel.Mellin (Samples, Dln, 1.0, Values, Scratch, Status);
```

```text
mellin(1) = 0.887239 0.000000i
```

**Method:** A weighted sum, done as one Fourier transform.

### `Inverse_Mellin`

**In plain words:** It undoes `Mellin`.

**Call:** `procedure Inverse_Mellin (M : Cx.Complex_Array; Dln, C : Real; Out_Buf : in out Cx.Real_Array; Scratch : in out Cx.Complex_Array; Status : out Outcome)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Dln` | `Real` | natural log | Grid step | Above 0; finite |
| `C` | `Real` | none | Real part of the Mellin line | Finite |
| `Out_Buf` | `Cx.Real_Array` | unit of the result | Result | At least `A'Length` items |
| `Scratch` | `Cx.Complex_Array` | none | Work space | At least the scratch length of the call |
| `Status` | `Outcome` | none | Result of the call | `Ok` is True on success |
| `M` | `Cx.Complex_Array` | unit of the function | Values from `Mellin` | Not empty; finite |

**Result:** `Out_Buf` holds the samples. Use the same grid and `C` as for `Mellin`.

**Errors:** The errors of `Mellin`. Fix: obey the limits.

**Example:**

```ada
Mel.Inverse_Mellin (Values, Dln, 1.0, Back, Scratch, Status);
```

```text
inverse_mellin(1) = 0.916781
```

**Method:** The real part of the inverse Fourier sum, divided by n dln and weighted by exp (-c u).

### `Hankel_Ogata`

**In plain words:** It computes the Hankel integral for one value of `K`.

**Call:** `generic with function F (X : Long_Float) return Long_Float; procedure Hankel_Ogata (Nu : Integer; K : Long_Float; N : Natural; H : Long_Float; Value, Estimate : out Long_Float; Status : out Outcome)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `F` | function | any | The function f(x) | Finite for each x |
| `Nu` | `Integer` | none | Order of the Bessel function | At least 0 |
| `K` | `Long_Float` | inverse of x | The point | Finite and above 0 |
| `N` | `Natural` | terms | Number of terms | At least 1 |
| `H` | `Long_Float` | none | Step | Finite and above 0, for example 0.005 |
| `Value` | `Long_Float` | unit of f times x squared | The integral of f(x) J_nu(k x) x dx | Set on success |
| `Estimate` | `Long_Float` | same as `Value` | Difference of the sums of `N` and `N / 2` terms. It is not a bound. | Set on success |
| `Status` | `Outcome` | none | Result of the call | `Ok` is True on success |

**Result:** `Value` and `Estimate`. Both are 0 on an error.

**Errors:** `Invalid_Input` named `nu`, `k`, `n`, `h` or `f`; `Overflow` named `hankel_ogata`. Fix: obey the limits.

**Example:**

```ada
procedure Gauss_Ogata is new Ricemath_Fftlog.Ogata.Hankel_Ogata (Gauss);
Gauss_Ogata (0, 1.0, 100, 0.005, Value, Guess, Status);
```

```text
hankel_ogata = 0.606531 estimate 0.000000
```

**Method:** The double-exponential rule of Ogata (2005), with the zeros of J_nu.

### `Bessel_J`

**In plain words:** It gives the Bessel function of the first kind of whole order. It is in the package `Ogata`.

**Call:** `function Bessel_J (N : Natural; X : Long_Float) return Long_Float`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `N` | `Natural` | none | Order | At least 0 |
| `X` | `Long_Float` | none | The argument | At least 0 |

**Result:** J_n (x). It is 0 for `X < 0` or for a value that is not a number.

**Errors:** None. The function raises no error.

**Example:**

```ada
Ricemath_Fftlog.Ogata.Bessel_J (0, 1.0)
```

```text
bessel_j(0, 1.0) = 0.765198
```

**Method:** A power series for small x, a trapezoid rule for medium x, and an asymptotic series for large x.

### `Spherical_Bessel`

**In plain words:** It computes the spherical Bessel transform of samples on a log grid.

**Call:** `procedure Spherical_Bessel (A : Cx.Real_Array; L, Dln, Offset, Bias : Real; Out_Buf : in out Cx.Real_Array; Scratch : in out Cx.Complex_Array; Status : out Outcome)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `A` | `Cx.Real_Array` | unit of the function | Samples on the log grid | Not empty; finite |
| `L` | `Real` | none | Order of the spherical Bessel function | Finite |
| `Dln` | `Real` | natural log | Grid step | Above 0; finite |
| `Offset` | `Real` | natural log | Offset between the two grids | Finite |
| `Bias` | `Real` | none | Power-law bias | Finite |
| `Out_Buf` | `Cx.Real_Array` | unit of the result | Result | At least `A'Length` items |
| `Scratch` | `Cx.Complex_Array` | none | Work space | At least the scratch length of the call |
| `Status` | `Outcome` | none | Result of the call | `Ok` is True on success |

**Result:** `Out_Buf` holds the transform of order `L`.

**Errors:** `Invalid_Input` named `a`, `mu`, `dln`, `offset` or `bias`; `Length` named `out` or `scratch`; `Overflow` named `fht/ifht`. Cause: a value is outside its limits, or a buffer is short, or a result does not fit. Fix: obey the limits and the scratch length.

**Example:**

```ada
Sph.Spherical_Bessel (Samples, 1.0, Dln, Offset, Bias, Result, Scratch, Status);
```

```text
spherical_bessel(1) = 2.390300
```

**Method:** The Hankel transform of order l + 1/2 with the factors of the spherical form.

### `Ispherical_Bessel`

**In plain words:** It undoes `Spherical_Bessel`.

**Call:** `procedure Ispherical_Bessel (A : Cx.Real_Array; L, Dln, Offset, Bias : Real; Out_Buf : in out Cx.Real_Array; Scratch : in out Cx.Complex_Array; Status : out Outcome)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `A` | `Cx.Real_Array` | unit of the function | Samples on the log grid | Not empty; finite |
| `L` | `Real` | none | Order of the spherical Bessel function | Finite |
| `Dln` | `Real` | natural log | Grid step | Above 0; finite |
| `Offset` | `Real` | natural log | Offset between the two grids | Finite |
| `Bias` | `Real` | none | Power-law bias | Finite |
| `Out_Buf` | `Cx.Real_Array` | unit of the result | Result | At least `A'Length` items |
| `Scratch` | `Cx.Complex_Array` | none | Work space | At least the scratch length of the call |
| `Status` | `Outcome` | none | Result of the call | `Ok` is True on success |

**Result:** `Out_Buf` holds the samples. Use the same grid and bias.

**Errors:** `Invalid_Input` named `a`, `mu`, `dln`, `offset` or `bias`; `Length` named `out` or `scratch`; `Overflow` named `fht/ifht`. Cause: a value is outside its limits, or a buffer is short, or a result does not fit. Fix: obey the limits and the scratch length.

**Example:**

```ada
Sph.Ispherical_Bessel (Result, 1.0, Dln, Offset, Bias, Back, Scratch, Status);
```

```text
ispherical_bessel(1) = 0.916781
```

**Method:** As `Ifht` for the order l + 1/2.

### `Fht_U_Scratch_Len`

**In plain words:** It tells how many work items the `U` procedures (except `Mellin_U`) need.

**Call:** `function Fht_U_Scratch_Len (N : Natural) return Tr.Length_Result`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `N` | `Natural` | points | Number of points | At least 1 |

**Result:** A `Length_Result`: 2 n plus the work length of the Fourier transform.

**Errors:** `Present` is False for `N = 0` or when the size does not fit.

**Example:**

```ada
Count (Unc.Fht_U_Scratch_Len (N))
```

```text
fht_u_scratch_len = 16
```

**Method:** Two arrays of n items, then the work space.

### `Fht_U`

**In plain words:** It computes `Fht` and the standard uncertainty of each output.

**Call:** `procedure Fht_U (A : Cx.Real_Array; Std_Dev : Cx.Real_Array; Mu, Dln, Offset, Bias : Real; Out_Buf, Out_Std : in out Cx.Real_Array; Scratch : in out Cx.Complex_Array; Status : out Outcome)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `A` | `Cx.Real_Array` | unit of the function | Samples on the log grid | Not empty; finite |
| `Std_Dev` | `Cx.Real_Array` | unit of `A` | Standard uncertainty of each sample | Not negative; 1 item or `A'Length` items |
| `Mu` | `Real` | none | Order of the Bessel kernel | Finite |
| `Dln` | `Real` | natural log | Grid step | Above 0; finite |
| `Offset` | `Real` | natural log | Offset between the two grids | Finite |
| `Bias` | `Real` | none | Power-law bias | Finite |
| `Out_Buf` | `Cx.Real_Array` | unit of the result | Result | At least `A'Length` items |
| `Out_Std` | `Cx.Real_Array` | unit of `Out_Buf` | Standard uncertainty of each result | At least `A'Length` items |
| `Scratch` | `Cx.Complex_Array` | none | Work space | At least the scratch length of the call |
| `Status` | `Outcome` | none | Result of the call | `Ok` is True on success |

**Result:** `Out_Buf` holds the result. `Out_Std` holds its standard uncertainty.

**Errors:** The errors of the plain call, and `Invalid_Input` or `Length` named `std_dev`, `out_std` or `out_var`. Cause: a bad uncertainty or a short buffer. Fix: give `Std_Dev` with 1 or `A'Length` items that are not negative.

**Example:**

```ada
Unc.Fht_U (Samples, Sigma, Mu, Dln, Offset, Bias, Result, Std, Scratch, Status);
```

```text
fht_u(1) = 0.182225 +- 0.010000
```

**Method:** Each sample has its own uncertainty. The variance of each output is a circular convolution of the squared samples uncertainties with the squared kernel.

### `Ifht_U`

**In plain words:** It computes `Ifht` and the standard uncertainty of each output.

**Call:** `procedure Ifht_U (A : Cx.Real_Array; Std_Dev : Cx.Real_Array; Mu, Dln, Offset, Bias : Real; Out_Buf, Out_Std : in out Cx.Real_Array; Scratch : in out Cx.Complex_Array; Status : out Outcome)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `A` | `Cx.Real_Array` | unit of the function | Samples on the log grid | Not empty; finite |
| `Std_Dev` | `Cx.Real_Array` | unit of `A` | Standard uncertainty of each sample | Not negative; 1 item or `A'Length` items |
| `Mu` | `Real` | none | Order of the Bessel kernel | Finite |
| `Dln` | `Real` | natural log | Grid step | Above 0; finite |
| `Offset` | `Real` | natural log | Offset between the two grids | Finite |
| `Bias` | `Real` | none | Power-law bias | Finite |
| `Out_Buf` | `Cx.Real_Array` | unit of the result | Result | At least `A'Length` items |
| `Out_Std` | `Cx.Real_Array` | unit of `Out_Buf` | Standard uncertainty of each result | At least `A'Length` items |
| `Scratch` | `Cx.Complex_Array` | none | Work space | At least the scratch length of the call |
| `Status` | `Outcome` | none | Result of the call | `Ok` is True on success |

**Result:** `Out_Buf` holds the result. `Out_Std` holds its standard uncertainty.

**Errors:** The errors of the plain call, and `Invalid_Input` or `Length` named `std_dev`, `out_std` or `out_var`. Cause: a bad uncertainty or a short buffer. Fix: give `Std_Dev` with 1 or `A'Length` items that are not negative.

**Example:**

```ada
Unc.Ifht_U (Samples, Sigma, Mu, Dln, Offset, Bias, Result, Std, Scratch, Status);
```

```text
ifht_u(1) = 0.182225 +- 0.010000
```

**Method:** As `Fht_U`, for the inverse map.

### `Spherical_Bessel_U`

**In plain words:** It computes `Spherical_Bessel` and the standard uncertainty of each output.

**Call:** `procedure Spherical_Bessel_U (A : Cx.Real_Array; Std_Dev : Cx.Real_Array; L, Dln, Offset, Bias : Real; Out_Buf, Out_Std : in out Cx.Real_Array; Scratch : in out Cx.Complex_Array; Status : out Outcome)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `A` | `Cx.Real_Array` | unit of the function | Samples on the log grid | Not empty; finite |
| `Std_Dev` | `Cx.Real_Array` | unit of `A` | Standard uncertainty of each sample | Not negative; 1 item or `A'Length` items |
| `L` | `Real` | none | Order of the spherical Bessel function | Finite |
| `Dln` | `Real` | natural log | Grid step | Above 0; finite |
| `Offset` | `Real` | natural log | Offset between the two grids | Finite |
| `Bias` | `Real` | none | Power-law bias | Finite |
| `Out_Buf` | `Cx.Real_Array` | unit of the result | Result | At least `A'Length` items |
| `Out_Std` | `Cx.Real_Array` | unit of `Out_Buf` | Standard uncertainty of each result | At least `A'Length` items |
| `Scratch` | `Cx.Complex_Array` | none | Work space | At least the scratch length of the call |
| `Status` | `Outcome` | none | Result of the call | `Ok` is True on success |

**Result:** `Out_Buf` holds the result. `Out_Std` holds its standard uncertainty.

**Errors:** The errors of the plain call, and `Invalid_Input` or `Length` named `std_dev`, `out_std` or `out_var`. Cause: a bad uncertainty or a short buffer. Fix: give `Std_Dev` with 1 or `A'Length` items that are not negative.

**Example:**

```ada
Unc.Spherical_Bessel_U (Samples, Sigma, 1.0, Dln, Offset, Bias, Result, Std, Scratch, Status);
```

```text
spherical_bessel_u(1) = 2.390300 +- 0.021344
```

**Method:** As `Fht_U`, with the spherical kernel.

### `Ispherical_Bessel_U`

**In plain words:** It computes `Ispherical_Bessel` and the standard uncertainty of each output.

**Call:** `procedure Ispherical_Bessel_U (A : Cx.Real_Array; Std_Dev : Cx.Real_Array; L, Dln, Offset, Bias : Real; Out_Buf, Out_Std : in out Cx.Real_Array; Scratch : in out Cx.Complex_Array; Status : out Outcome)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `A` | `Cx.Real_Array` | unit of the function | Samples on the log grid | Not empty; finite |
| `Std_Dev` | `Cx.Real_Array` | unit of `A` | Standard uncertainty of each sample | Not negative; 1 item or `A'Length` items |
| `L` | `Real` | none | Order of the spherical Bessel function | Finite |
| `Dln` | `Real` | natural log | Grid step | Above 0; finite |
| `Offset` | `Real` | natural log | Offset between the two grids | Finite |
| `Bias` | `Real` | none | Power-law bias | Finite |
| `Out_Buf` | `Cx.Real_Array` | unit of the result | Result | At least `A'Length` items |
| `Out_Std` | `Cx.Real_Array` | unit of `Out_Buf` | Standard uncertainty of each result | At least `A'Length` items |
| `Scratch` | `Cx.Complex_Array` | none | Work space | At least the scratch length of the call |
| `Status` | `Outcome` | none | Result of the call | `Ok` is True on success |

**Result:** `Out_Buf` holds the result. `Out_Std` holds its standard uncertainty.

**Errors:** The errors of the plain call, and `Invalid_Input` or `Length` named `std_dev`, `out_std` or `out_var`. Cause: a bad uncertainty or a short buffer. Fix: give `Std_Dev` with 1 or `A'Length` items that are not negative.

**Example:**

```ada
Unc.Ispherical_Bessel_U (Samples, Sigma, 1.0, Dln, Offset, Bias, Result, Std, Scratch, Status);
```

```text
ispherical_bessel_u(1) = 0.403795 +- 0.005204
```

**Method:** As `Fht_U`, with the inverse spherical kernel.

### `Mellin_U`

**In plain words:** It computes `Mellin` and the variances of each value.

**Call:** `procedure Mellin_U (A, Std_Dev : Cx.Real_Array; Dln, C : Real; Out_Buf : in out Cx.Complex_Array; Out_Var : in out Variance_Array; Scratch : in out Cx.Complex_Array; Status : out Outcome)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `A` | `Cx.Real_Array` | unit of the function | Samples on the log grid | Not empty; finite |
| `Std_Dev` | `Cx.Real_Array` | unit of `A` | Standard uncertainty of each sample | Not negative; 1 item or `A'Length` items |
| `Dln` | `Real` | natural log | Grid step | Above 0; finite |
| `C` | `Real` | none | Real part of the Mellin line | Finite |
| `Out_Buf` | `Cx.Complex_Array` | unit of the function | Result | At least `A'Length` items |
| `Out_Var` | `Variance_Array` | unit squared | `Var_Re`, `Var_Im` and `Cov` of each value | At least `A'Length` items |
| `Scratch` | `Cx.Complex_Array` | none | Work space | At least the scratch length of the call |
| `Status` | `Outcome` | none | Result of the call | `Ok` is True on success |

**Result:** `Out_Buf` holds the values. `Out_Var` holds the variance of the real part, of the imaginary part, and their covariance.

**Errors:** The errors of `Mellin`, and `Invalid_Input` or `Length` named `std_dev` or `out_var`. Fix: give a valid `Std_Dev`.

**Example:**

```ada
Unc.Mellin_U (Samples, Sigma, Dln, 1.0, Values, Vars, Scratch, Status);
```

```text
mellin_u(1) variance of re = 0.000090
```

**Method:** Weights std^2 exp (2 c u) and their Fourier sum give the variances. A negative variance is cut to 0.

### `Amplitude_Phase_Std`

**In plain words:** It gives the uncertainty of the amplitude and of the phase of a complex value.

**Call:** `procedure Amplitude_Phase_Std (Re, Im, Var_Re, Var_Im, Cov : Real; Amplitude, Phase : out Real; Status : out Outcome)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `Re`, `Im` | `Real` | any | The value | Finite; not zero within its uncertainty |
| `Var_Re`, `Var_Im` | `Real` | unit squared | Variances | Not negative |
| `Cov` | `Real` | unit squared | Covariance | Finite |
| `Amplitude` | `Real` | unit of `Re` | Uncertainty of the amplitude | Set on success |
| `Phase` | `Real` | radians | Uncertainty of the phase | Set on success |
| `Status` | `Outcome` | none | Result of the call | `Ok` is True on success |

**Result:** `Amplitude` and `Phase`. Both are 0 on an error.

**Errors:** `Invalid_Input` named `y`. Cause: a value is not finite, a variance is negative, or the value is zero within its uncertainty. Fix: check the inputs.

**Example:**

```ada
Unc.Amplitude_Phase_Std (Values (1).Re, Values (1).Im, Vars (1).Var_Re, Vars (1).Var_Im, Vars (1).Cov, Amp, Phase, Status);
```

```text
amplitude_phase_std = 0.009473 0.000000
```

**Method:** First-order propagation through the amplitude and the phase of the value.

## Errors

A call does not raise an exception for a bad input. It sets `Status`. `Status.Ok` is False and `Status.Failure` holds the error. There are four kinds of error (`Error_Kind`).

| Kind | Fields | Text (Rust `Display`) |
| --- | --- | --- |
| `Invalid_Input` | `Input_Name`, `Input_Reason` | `<name>: <reason>` |
| `Length` | `Length_Name`, `Expected`, `Found` | `<name>: length <found>, expected <expected>` |
| `Overflow` | `Function_Name` | `<function>: the value does not fit` |
| `Write` | none | `the writer reported an error` |

Read a name with `Ricemath_Fftlog.To_String (Status.Failure.Input_Name)`. The error case of the example gives this line:

```text
error: invalid input center, must be finite and positive
```

## Number types

Each unit is generic over `type Real is digits <>`. Use `Float` or `Long_Float`. A value is computed in `Long_Float` and rounded once to `Real`. The package `Ogata` uses `Long_Float` only. Units are in the tables above.

## Accuracy

The Ada functions take the steps of the Rust code. But the functions of the Ada runtime are not the libm algorithms. So an Ada result can differ from the Rust result in the last bits. The Ada tests hold every result within the tolerance of each fixture row. These are the same bounds as the Rust tests. The build uses `-ffp-contract=off`, so no product is fused into an FMA.

## Release notes

Parts 1 to 5 of the Ada port are done: every public Rust function has an Ada port, and this page, its example and its Alire text are checked by a test. The crate is not published yet.

## Help

Open an issue in the repository.

## Technical notes

The tests replay the fixture files of `tests/fixtures/`. The Ada steps of `tools/gate.sh` run these commands: `gprbuild` with warnings as errors, `gnatformat --check`, `gnatcheck`, `gnatprove` at level 2, and the AUnit tests. A test keeps the section Example equal to `ada/examples/ricemath_fftlog_example.adb` and its output.

## Example

The code below is the file `ada/examples/ricemath_fftlog_example.adb`. The function `Run` returns the printed lines. A test keeps it equal to this page.

```ada
with Ada.Characters.Latin_1;
with Ada.Long_Float_Text_IO;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ricemath_Fftlog.Coefficient;
with Ricemath_Fftlog.Complex_Types;
with Ricemath_Fftlog.Float_Ops;
with Ricemath_Fftlog.Gamma;
with Ricemath_Fftlog.Grid;
with Ricemath_Fftlog.Mellin;
with Ricemath_Fftlog.Ogata;
with Ricemath_Fftlog.Spherical;
with Ricemath_Fftlog.Transform;
with Ricemath_Fftlog.Uncertainty;

package body Ricemath_Fftlog_Example is
   package Cx is new Ricemath_Fftlog.Complex_Types (Long_Float);
   package Ops is new Ricemath_Fftlog.Float_Ops (Long_Float);
   package Gam is new Ricemath_Fftlog.Gamma (Long_Float, Cx, Ops);
   package Gr is new Ricemath_Fftlog.Grid (Long_Float, Cx, Ops);
   package Tr is new Ricemath_Fftlog.Transform (Long_Float, Cx, Ops);
   package Co is new Ricemath_Fftlog.Coefficient (Long_Float, Cx, Ops);
   package Mel is new Ricemath_Fftlog.Mellin (Long_Float, Cx, Ops, Tr);
   package Sph is new Ricemath_Fftlog.Spherical (Long_Float, Cx, Ops, Tr);
   package Unc is new
     Ricemath_Fftlog.Uncertainty (Long_Float, Cx, Ops, Tr, Co, Mel, Sph);

   use type Ricemath_Fftlog.Error_Kind;

   N       : constant := 8;
   Dln     : constant Long_Float := 0.25;
   Mu      : constant Long_Float := 0.0;
   Bias    : constant Long_Float := 0.0;
   Text    : Ada.Strings.Unbounded.Unbounded_String;
   Offset  : Long_Float := 0.0;
   Points  : Cx.Real_Array (1 .. N) := [others => 1.0];
   Samples : Cx.Real_Array (1 .. N) := [others => 0.0];
   Sigma   : constant Cx.Real_Array (1 .. N) := [others => 0.01];
   Scratch : Cx.Complex_Array (1 .. 64) := [others => Cx.Zero];

   function Fmt (X : Long_Float) return String is
      Buffer : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, X, Aft => 6, Exp => 0);
      return Ada.Strings.Fixed.Trim (Buffer, Ada.Strings.Both);
   end Fmt;

   procedure Say (Line : String) is
   begin
      Ada.Strings.Unbounded.Append (Text, Line & Ada.Characters.Latin_1.LF);
   end Say;

   function Count (L : Tr.Length_Result) return String
   is (if L.Present then Ricemath_Fftlog.Image (L.Count) else "none");

   --  True when Status is Ok; else say the error of the call Name.
   function Good
     (Name : String; Status : Ricemath_Fftlog.Outcome) return Boolean is
   begin
      if Status.Ok then
         return True;
      end if;
      Say
        (Name
         & ": error "
         & Ricemath_Fftlog.Error_Kind'Image (Status.Failure.Kind));
      return False;
   end Good;

   procedure Basic is
      Value  : Cx.Complex := Cx.Zero;
      Status : Ricemath_Fftlog.Outcome;
      Center : Long_Float := 0.0;
      Line   : Ada.Strings.Unbounded.Unbounded_String;
   begin
      Gam.Ln_Gamma (Cx.New_Complex (0.25, 0.125), Value, Status);
      if Good ("ln_gamma", Status) then
         Say ("ln_gamma = " & Fmt (Value.Re) & " " & Fmt (Value.Im) & "i");
      end if;
      Gr.Log_Grid (1.0, Dln, Points, Status);
      if Good ("log_grid", Status) then
         for P of Points (1 .. 3) loop
            Ada.Strings.Unbounded.Append (Line, " " & Fmt (P));
         end loop;
         Say
           ("log_grid first three =" & Ada.Strings.Unbounded.To_String (Line));
      end if;
      Gr.Reciprocal_Center (1.0, 0.5, Center, Status);
      if Good ("reciprocal_center", Status) then
         Say ("reciprocal_center = " & Fmt (Center));
      end if;
      Co.Low_Ringing_Offset (Mu, Bias, Dln, 0.0, Offset, Status);
      if Good ("low_ringing_offset", Status) then
         Say ("low_ringing_offset = " & Fmt (Offset));
      end if;
      Say ("fht_scratch_len = " & Count (Tr.Fht_Scratch_Len (N)));
      Say ("mellin_scratch_len = " & Count (Mel.Scratch_Len (N)));
      Say ("fht_u_scratch_len = " & Count (Unc.Fht_U_Scratch_Len (N)));
   end Basic;

   procedure Hankel is
      Status : Ricemath_Fftlog.Outcome;
      Result : Cx.Real_Array (1 .. N) := [others => 0.0];
      Back   : Cx.Real_Array (1 .. N) := [others => 0.0];
      Coef   : Cx.Complex_Array (1 .. N / 2 + 1) := [others => Cx.Zero];
   begin
      for J in Samples'Range loop
         Samples (J) := Ops.Exp (-0.5 * Points (J) * Points (J));
      end loop;
      Co.Coefficients (Mu, Bias, N, Dln, Offset, Coef, Status);
      if Good ("coefficients", Status) then
         Say
           ("coefficients(1) = "
            & Fmt (Coef (1).Re)
            & " "
            & Fmt (Coef (1).Im)
            & "i");
      end if;
      Tr.Fht (Samples, Mu, Dln, Offset, Bias, Result, Scratch, Status);
      if Good ("fht", Status) then
         Say ("fht(1) = " & Fmt (Result (1)));
         Tr.Ifht (Result, Mu, Dln, Offset, Bias, Back, Scratch, Status);
         if Good ("ifht", Status) then
            Say ("ifht(1) = " & Fmt (Back (1)));
         end if;
      end if;
      Sph.Spherical_Bessel
        (Samples, 1.0, Dln, Offset, Bias, Result, Scratch, Status);
      if Good ("spherical_bessel", Status) then
         Say ("spherical_bessel(1) = " & Fmt (Result (1)));
         Sph.Ispherical_Bessel
           (Result, 1.0, Dln, Offset, Bias, Back, Scratch, Status);
         if Good ("ispherical_bessel", Status) then
            Say ("ispherical_bessel(1) = " & Fmt (Back (1)));
         end if;
      end if;
   end Hankel;

   function Gauss (X : Long_Float) return Long_Float
   is (Ops.Exp (-0.5 * X * X));

   procedure Mellin_And_Ogata is
      procedure Gauss_Ogata is new Ricemath_Fftlog.Ogata.Hankel_Ogata (Gauss);
      Status : Ricemath_Fftlog.Outcome;
      Values : Cx.Complex_Array (1 .. N) := [others => Cx.Zero];
      Back   : Cx.Real_Array (1 .. N) := [others => 0.0];
      Value  : Long_Float;
      Guess  : Long_Float;
   begin
      Mel.Mellin (Samples, Dln, 1.0, Values, Scratch, Status);
      if Good ("mellin", Status) then
         Say
           ("mellin(1) = "
            & Fmt (Values (1).Re)
            & " "
            & Fmt (Values (1).Im)
            & "i");
         Mel.Inverse_Mellin (Values, Dln, 1.0, Back, Scratch, Status);
         if Good ("inverse_mellin", Status) then
            Say ("inverse_mellin(1) = " & Fmt (Back (1)));
         end if;
      end if;
      Gauss_Ogata (0, 1.0, 100, 0.005, Value, Guess, Status);
      if Good ("hankel_ogata", Status) then
         Say ("hankel_ogata = " & Fmt (Value) & " estimate " & Fmt (Guess));
      end if;
      Say
        ("bessel_j(0, 1.0) = "
         & Fmt (Ricemath_Fftlog.Ogata.Bessel_J (0, 1.0)));
   end Mellin_And_Ogata;

   procedure Uncertainty is
      Status : Ricemath_Fftlog.Outcome;
      Result : Cx.Real_Array (1 .. N) := [others => 0.0];
      Std    : Cx.Real_Array (1 .. N) := [others => 0.0];
      Values : Cx.Complex_Array (1 .. N) := [others => Cx.Zero];
      Vars   : Unc.Variance_Array (1 .. N) :=
        [others => (Var_Re => 0.0, Var_Im => 0.0, Cov => 0.0)];
      Amp    : Long_Float;
      Phase  : Long_Float;
   begin
      Unc.Fht_U
        (Samples, Sigma, Mu, Dln, Offset, Bias, Result, Std, Scratch, Status);
      if Good ("fht_u", Status) then
         Say ("fht_u(1) = " & Fmt (Result (1)) & " +- " & Fmt (Std (1)));
      end if;
      Unc.Ifht_U
        (Samples, Sigma, Mu, Dln, Offset, Bias, Result, Std, Scratch, Status);
      if Good ("ifht_u", Status) then
         Say ("ifht_u(1) = " & Fmt (Result (1)) & " +- " & Fmt (Std (1)));
      end if;
      Unc.Spherical_Bessel_U
        (Samples, Sigma, 1.0, Dln, Offset, Bias, Result, Std, Scratch, Status);
      if Good ("spherical_bessel_u", Status) then
         Say
           ("spherical_bessel_u(1) = "
            & Fmt (Result (1))
            & " +- "
            & Fmt (Std (1)));
      end if;
      Unc.Ispherical_Bessel_U
        (Samples, Sigma, 1.0, Dln, Offset, Bias, Result, Std, Scratch, Status);
      if Good ("ispherical_bessel_u", Status) then
         Say
           ("ispherical_bessel_u(1) = "
            & Fmt (Result (1))
            & " +- "
            & Fmt (Std (1)));
      end if;
      Unc.Mellin_U (Samples, Sigma, Dln, 1.0, Values, Vars, Scratch, Status);
      if Good ("mellin_u", Status) then
         Say ("mellin_u(1) variance of re = " & Fmt (Vars (1).Var_Re));
         Unc.Amplitude_Phase_Std
           (Values (1).Re,
            Values (1).Im,
            Vars (1).Var_Re,
            Vars (1).Var_Im,
            Vars (1).Cov,
            Amp,
            Phase,
            Status);
         if Good ("amplitude_phase_std", Status) then
            Say ("amplitude_phase_std = " & Fmt (Amp) & " " & Fmt (Phase));
         end if;
      end if;
   end Uncertainty;

   procedure Error_Case is
      Status : Ricemath_Fftlog.Outcome;
      Bad    : Cx.Real_Array (1 .. 3) := [others => 1.0];
   begin
      Gr.Log_Grid (-1.0, Dln, Bad, Status);
      if not Status.Ok
        and then Status.Failure.Kind = Ricemath_Fftlog.Invalid_Input
      then
         Say
           ("error: invalid input "
            & Ricemath_Fftlog.To_String (Status.Failure.Input_Name)
            & ", "
            & Ricemath_Fftlog.To_String (Status.Failure.Input_Reason));
      end if;
   end Error_Case;

   function Run return String is
   begin
      Text := Ada.Strings.Unbounded.Null_Unbounded_String;
      Basic;
      Hankel;
      Mellin_And_Ogata;
      Uncertainty;
      Error_Case;
      return Ada.Strings.Unbounded.To_String (Text);
   end Run;

end Ricemath_Fftlog_Example;
```

The program prints these lines:

<!-- expected output of ada/examples/ricemath_fftlog_example.adb -->
```text
ln_gamma = 1.167125 -0.491649i
log_grid first three = 0.416862 0.535261 0.687289
reciprocal_center = 1.648721
low_ringing_offset = 0.032081
fht_scratch_len = 13
mellin_scratch_len = 8
fht_u_scratch_len = 16
coefficients(1) = 1.000000 0.000000i
fht(1) = 0.182225
ifht(1) = 0.916781
spherical_bessel(1) = 2.390300
ispherical_bessel(1) = 0.916781
mellin(1) = 0.887239 0.000000i
inverse_mellin(1) = 0.916781
hankel_ogata = 0.606531 estimate 0.000000
bessel_j(0, 1.0) = 0.765198
fht_u(1) = 0.182225 +- 0.010000
ifht_u(1) = 0.182225 +- 0.010000
spherical_bessel_u(1) = 2.390300 +- 0.021344
ispherical_bessel_u(1) = 0.403795 +- 0.005204
mellin_u(1) variance of re = 0.000090
amplitude_phase_std = 0.009473 0.000000
error: invalid input center, must be finite and positive

```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fftlog/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fftlog/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
