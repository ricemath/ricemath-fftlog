# Perl binding of ricemath-fftlog

**Languages:** [Rust](https://github.com/ricemath/ricemath-fftlog/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-fftlog/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-fftlog/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-fftlog/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-fftlog/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-fftlog/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-fftlog/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-fftlog/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-fftlog/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-fftlog/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-fftlog/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-fftlog/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-fftlog/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-fftlog/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-fftlog/blob/main/blood/README.md)

This module turns function values on a logarithmic grid into values on a partner grid. It uses the Hankel transform and the FFTLog method. It also gives the Mellin transform, the Hankel integral for one value of `k`, the standard uncertainty of each output, and the logarithm of the gamma function of a complex number.

It is a Perl binding of the C library of the `capi/` folder. The module is `Math::RiceMath::Fftlog`. It uses FFI::Platypus.

## Install

Install version 0.1.0 with this command:

```sh
cpanm Math::RiceMath::Fftlog
```

If the registry does not have this version, build it from the source:

1. Install Perl 5.20 or newer, and the Perl module `FFI::Platypus` 2.00 or newer.
2. Build the C library from the repository root: `cargo build --release -p ricemath-fftlog-capi`.
3. Set `RICEMATH_FFTLOG_LIB` to the path of the library. If you do not set it, the module looks for `target/release/libricemath_fftlog_capi.so` (`.dylib` on macOS).
4. Add `perl/lib` to the module path: `perl -Iperl/lib your_script.pl`.

## Quick start

The example below finds ln gamma of a complex number, and it catches one error. Its output is in the section Example.

```perl
use Math::RiceMath::Fftlog qw(ln_gamma);
my $w = ln_gamma( { re => 0.25, im => 0.125 } );
printf "ln gamma = %.10g %+.10gi\n", $w->{re}, $w->{im};
my $ok = eval { ln_gamma( { re => -1.0, im => 0.0 } ); 1 };
print 'error: ', $@->reason, "\n" if !$ok;
```

## Functions

Each function has a twin with the suffix `_f32` for single precision, for example `fht_f32`. `hankel_ogata` has no twin. A number is a Perl number. A complex value is a hash ref with the keys `re` and `im`. An output or work array is an array ref. Its length is the buffer length. The function fills an output array ref and gives it back. For a work array only the length counts. Use `:all` to import every name.

| Perl name | Use |
| --- | --- |
| `ln_gamma` | Logarithm of the gamma function |
| `coefficients` | Coefficients of the transform |
| `low_ringing_offset` | Offset with little ringing |
| `log_grid` | Logarithmic grid |
| `reciprocal_center` | Centre of the partner grid |
| `fht_scratch_len` | Work length for `fht` |
| `fht` | Hankel transform |
| `ifht` | Inverse Hankel transform |
| `mellin_scratch_len` | Work length for `mellin` |
| `mellin` | Mellin transform |
| `inverse_mellin` | Inverse Mellin transform |
| `spherical_bessel` | Spherical Bessel transform |
| `ispherical_bessel` | Inverse spherical Bessel transform |
| `fht_u_scratch_len` | Work length for the `_u` functions |
| `fht_u` | Hankel transform with uncertainty |
| `ifht_u` | Inverse Hankel transform with uncertainty |
| `spherical_bessel_u` | Spherical transform with uncertainty |
| `ispherical_bessel_u` | Inverse spherical transform with uncertainty |
| `mellin_u` | Mellin transform with uncertainty |
| `amplitude_phase_std` | Uncertainty of amplitude and phase |
| `hankel_ogata` | Hankel integral for one k |

The single precision names are: `ln_gamma_f32`, `coefficients_f32`, `low_ringing_offset_f32`, `log_grid_f32`, `reciprocal_center_f32`, `fht_scratch_len_f32`, `fht_f32`, `ifht_f32`, `mellin_scratch_len_f32`, `mellin_f32`, `inverse_mellin_f32`, `spherical_bessel_f32`, `ispherical_bessel_f32`, `fht_u_scratch_len_f32`, `fht_u_f32`, `ifht_u_f32`, `spherical_bessel_u_f32`, `ispherical_bessel_u_f32`, `mellin_u_f32`, `amplitude_phase_std_f32`.

### `ln_gamma`

**In plain words:** It gives the logarithm of the gamma function of a complex number.

**Call:** `my $w = ln_gamma($z);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `z` | hash ref {re, im} | none | The argument | Real part above 0; parts of at most 1e6 in size |

**Result:** A hash ref with `re` and `im`: ln gamma(z). The imaginary part is the continuous branch.

**Errors:** Invalid: `z` is outside the limits. Fix: give a `z` inside the limits.

**Example:**

```perl
use Math::RiceMath::Fftlog qw(:all);
my $w = ln_gamma({ re => 1.5, im => 0 });
printf "%.10g %.10g\n", $w->{re}, $w->{im};
```

Printed output:

```text
-0.1207822376 0
```

**Method:** The recurrence ln gamma(z) = ln gamma(z + 1) - ln z until |z| is at least 10, then an asymptotic series.

### `coefficients`

**In plain words:** It fills the complex coefficients of the transform.

**Call:** `coefficients( $mu, $bias, $n, $dln, $offset, $out );`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | number | none | Order of the Bessel kernel | Finite |
| `bias` | number | none | Power-law bias | Finite |
| `n` | integer | points | Number of points | At least 1 |
| `dln` | number | natural log | Grid step | Above 0 |
| `offset` | number | natural log | Offset between the grids | Finite |
| `out` | array ref | none | Result | At least `n / 2 + 1` items |

**Result:** `$out` holds `n / 2 + 1` hash refs with `re` and `im`. The function also returns `$out`.

**Errors:** Invalid or Length: an input is outside its limits, or `$out` is too short. Fix: obey the limits.

**Example:**

```perl
use Math::RiceMath::Fftlog qw(:all);
my $out = [ (0) x 5 ];
coefficients( 0.5, 0.0, 8, 0.25, 0.0, $out );
printf "%d %.10g\n", scalar @{$out}, $out->[0]{re};
```

Printed output:

```text
5 1
```

**Method:** Gamma-function ratios from `ln_gamma`, then a phase for the offset.

### `low_ringing_offset`

**In plain words:** It finds the offset that gives little ringing.

**Call:** `my $offset = low_ringing_offset( $mu, $bias, $dln, $initial );`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mu` | number | none | Order of the kernel | Finite |
| `bias` | number | none | Power-law bias | Finite |
| `dln` | number | natural log | Grid step | Above 0 |
| `initial` | number | natural log | Start offset | Finite |

**Result:** The offset, a number.

**Errors:** Invalid: an input is outside its limits. Fix: obey the limits.

**Example:**

```perl
use Math::RiceMath::Fftlog qw(:all);
printf "%.10g\n", low_ringing_offset( 0.5, 0.0, 0.25, 0.0 );
```

Printed output:

```text
0.09378820188
```

**Method:** A root search for the condition of the low-ringing rule.

### `log_grid`

**In plain words:** It fills a logarithmic grid.

**Call:** `log_grid( $center, $dln, $out );`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `center` | number | grid unit | Centre point | Above 0 |
| `dln` | number | natural log | Grid step | Above 0 |
| `out` | array ref | grid unit | Result | At least 1 item |

**Result:** `$out` holds the points. The function also returns `$out`.

**Errors:** Invalid or Length: an input is outside its limits, or `$out` is empty. Fix: obey the limits.

**Example:**

```perl
use Math::RiceMath::Fftlog qw(:all);
my $g = log_grid( 2.0, 0.25, [ (0) x 3 ] );
print join( q{ }, map { sprintf q{%.6f}, $_ } @{$g} ), "\n";
```

Printed output:

```text
1.557602 2.000000 2.568051
```

**Method:** Point j is `center * exp((j - (n - 1) / 2) * dln)`.

### `reciprocal_center`

**In plain words:** It gives the centre of the partner grid.

**Call:** `my $k = reciprocal_center( $center, $offset );`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `center` | number | grid unit | Centre point | Above 0 |
| `offset` | number | natural log | Offset between the grids | Finite |

**Result:** `exp(offset) / center`, a number.

**Errors:** Invalid or Overflow: an input is outside its limits, or the result is not finite and positive. Fix: obey the limits.

**Example:**

```perl
use Math::RiceMath::Fftlog qw(:all);
printf "%.10g\n", reciprocal_center( 2.0, 0.0 );
```

Printed output:

```text
0.5
```

**Method:** `exp(offset) / center`.

### `fht_scratch_len`

**In plain words:** It gives the length of the work array of `fht` and `ifht`.

**Call:** `my $count = fht_scratch_len($n);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | integer | points | Number of points | At least 1 |

**Result:** The number of work items, an integer.

**Errors:** Overflow: `n` is too large. Fix: use a smaller `n`.

**Example:**

```perl
use Math::RiceMath::Fftlog qw(:all);
print fht_scratch_len(8), "\n";
```

Printed output:

```text
13
```

**Method:** The count of complex items that the transform needs.

### `fht`

**In plain words:** It makes the fast Hankel transform of a list of samples.

**Call:** `fht( $a, $mu, $dln, $offset, $bias, $out, $scratch );`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | array ref | function unit | Samples on the log grid | Finite; at least 1 item |
| `mu` | number | none | Order of the Bessel kernel | Finite |
| `dln` | number | natural log | Grid step | Above 0 |
| `offset` | number | natural log | Offset between the grids | Finite |
| `bias` | number | none | Power-law bias | Finite |
| `out` | array ref | function unit | Result | Same length as `a` |
| `scratch` | array ref | none | Work array | Length from `fht_scratch_len` |

**Result:** `$out` holds the transform. The function also returns `$out`.

**Errors:** Invalid, Length or Overflow: an input is outside its limits, or an array has the wrong length. Fix: obey the limits.

**Example:**

```perl
use Math::RiceMath::Fftlog qw(:all);
my $a = [ map { exp( -( $_ / 4 - 1 )**2 ) } 0 .. 7 ];
my $s = [ (0) x fht_scratch_len(8) ];
my $out = [ (0) x 8 ];
fht( $a, 0.5, 0.25, 0.0, 0.0, $out, $s );
printf "%.8g\n", $out->[0];
```

Printed output:

```text
0.52083802
```

**Method:** Circular convolution of the samples with the FFTLog kernel, by a fast Fourier transform.

### `ifht`

**In plain words:** It undoes `fht`.

**Call:** `ifht( $a, $mu, $dln, $offset, $bias, $out, $scratch );`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| (see `fht`) | | | Same as `fht`. | |

**Result:** `$out` holds the inverse transform. The function also returns `$out`.

**Errors:** Invalid, Length or Overflow: as for `fht`. A coefficient must not be zero. Fix: obey the limits.

**Example:**

```perl
use Math::RiceMath::Fftlog qw(:all);
my $a = [ map { exp( -( $_ / 4 - 1 )**2 ) } 0 .. 7 ];
my $s = [ (0) x fht_scratch_len(8) ];
my $out = [ (0) x 8 ];
ifht( $a, 0.5, 0.25, 0.0, 0.0, $out, $s );
printf "%.8g\n", $out->[0];
```

Printed output:

```text
0.54678241
```

**Method:** The same method as `fht`, with the inverse kernel.

### `mellin_scratch_len`

**In plain words:** It gives the length of the work array of `mellin` and `inverse_mellin`.

**Call:** `my $count = mellin_scratch_len($n);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | integer | points | Number of points | At least 1 |

**Result:** The number of work items, an integer.

**Errors:** Overflow: `n` is too large. Fix: use a smaller `n`.

**Example:**

```perl
use Math::RiceMath::Fftlog qw(:all);
print mellin_scratch_len(8), "\n";
```

Printed output:

```text
8
```

**Method:** The count of complex items that the transform needs.

### `mellin`

**In plain words:** It makes the Mellin sum of real samples.

**Call:** `mellin( $a, $dln, $c, $out, $scratch );`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | array ref | function unit | Real samples | Finite; at least 1 item |
| `dln` | number | natural log | Grid step | Above 0 |
| `c` | number | none | Real part of the Mellin variable | Finite |
| `out` | array ref | none | Result | Same length as `a` |
| `scratch` | array ref | none | Work array | Length from `mellin_scratch_len` |

**Result:** `$out` holds hash refs with `re` and `im`.

**Errors:** Invalid, Length or Overflow: an input is outside its limits, or an array has the wrong length. Fix: obey the limits.

**Example:**

```perl
use Math::RiceMath::Fftlog qw(:all);
my $a = [ map { exp( -( $_ / 4 - 1 )**2 ) } 0 .. 7 ];
my $o = [ (0) x 8 ];
mellin( $a, 0.25, 1.0, $o, [ (0) x mellin_scratch_len(8) ] );
printf "%.8g %.8g\n", $o->[0]{re}, $o->[0]{im};
```

Printed output:

```text
1.786111 0
```

**Method:** A discrete Fourier sum of the weighted samples.

### `inverse_mellin`

**In plain words:** It undoes `mellin`.

**Call:** `inverse_mellin( $m, $dln, $c, $out, $scratch );`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | array ref | none | Complex samples (hash refs) | Finite; at least 1 item |
| `dln` | number | natural log | Grid step | Above 0 |
| `c` | number | none | Real part of the Mellin variable | Finite |
| `out` | array ref | function unit | Result | Same length as `m` |
| `scratch` | array ref | none | Work array | Length from `mellin_scratch_len` |

**Result:** `$out` holds real numbers.

**Errors:** Invalid, Length or Overflow: as for `mellin`. Fix: obey the limits.

**Example:**

```perl
use Math::RiceMath::Fftlog qw(:all);
my $m = [ map { { re => 1 / ( $_ + 1 ), im => 0 } } 0 .. 7 ];
my $o = [ (0) x 8 ];
inverse_mellin( $m, 0.25, 1.0, $o, [ (0) x mellin_scratch_len(8) ] );
printf "%.8g\n", $o->[0];
```

Printed output:

```text
0.71947233
```

**Method:** The inverse of the discrete Fourier sum of `mellin`.

### `spherical_bessel`

**In plain words:** It makes the spherical Bessel transform of order `l`.

**Call:** `spherical_bessel( $a, $l, $dln, $offset, $bias, $out, $scratch );`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | array ref | function unit | Samples | Finite; at least 1 item |
| `l` | number | none | Order of the transform | Finite |
| `dln` | number | natural log | Grid step | Above 0 |
| `offset` | number | natural log | Offset between the grids | Finite |
| `bias` | number | none | Power-law bias | Finite |
| `out` | array ref | function unit | Result | Same length as `a` |
| `scratch` | array ref | none | Work array | Length from `fht_scratch_len` |

**Result:** `$out` holds the transform.

**Errors:** Invalid, Length or Overflow: as for `fht`. Fix: obey the limits.

**Example:**

```perl
use Math::RiceMath::Fftlog qw(:all);
my $a = [ map { exp( -( $_ / 4 - 1 )**2 ) } 0 .. 7 ];
my $s = [ (0) x fht_scratch_len(8) ];
my $out = [ (0) x 8 ];
spherical_bessel( $a, 1.0, 0.25, 0.0, 0.0, $out, $s );
printf "%.8g\n", $out->[0];
```

Printed output:

```text
1.8709096
```

**Method:** `fht` with order `l + 1/2` and the matching power of the grid.

### `ispherical_bessel`

**In plain words:** It undoes `spherical_bessel`.

**Call:** `ispherical_bessel( $a, $l, $dln, $offset, $bias, $out, $scratch );`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| (see `fht`) | | | Same as `spherical_bessel`. | |

**Result:** `$out` holds the inverse transform.

**Errors:** Invalid, Length or Overflow: as for `fht`. Fix: obey the limits.

**Example:**

```perl
use Math::RiceMath::Fftlog qw(:all);
my $a = [ map { exp( -( $_ / 4 - 1 )**2 ) } 0 .. 7 ];
my $s = [ (0) x fht_scratch_len(8) ];
my $out = [ (0) x 8 ];
ispherical_bessel( $a, 1.0, 0.25, 0.0, 0.0, $out, $s );
printf "%.8g\n", $out->[0];
```

Printed output:

```text
0.24068739
```

**Method:** `ifht` with order `l + 1/2` and the matching power of the grid.

### `fht_u_scratch_len`

**In plain words:** It gives the length of the work array of the functions with uncertainty.

**Call:** `my $count = fht_u_scratch_len($n);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | integer | points | Number of points | At least 1 |

**Result:** The number of work items, an integer.

**Errors:** Overflow: `n` is too large. Fix: use a smaller `n`.

**Example:**

```perl
use Math::RiceMath::Fftlog qw(:all);
print fht_u_scratch_len(8), "\n";
```

Printed output:

```text
16
```

**Method:** The count of complex items that the transform needs.

### `fht_u`

**In plain words:** It makes `fht` and the standard uncertainty of each output.

**Call:** `fht_u( $a, $std_dev, [ $mu, $dln, $offset, $bias ], $out, $out_std, $scratch );`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | array ref | function unit | Samples | Finite; at least 1 item |
| `std_dev` | array ref | function unit | Standard uncertainty | One item, or one item for each sample; at least 0 |
| `parameters` | array ref | mixed | `mu`, `dln`, `offset`, `bias` | As for `fht` |
| `out` | array ref | function unit | Result | Same length as `a` |
| `out_std` | array ref | function unit | Output uncertainty | Same length as `a` |
| `scratch` | array ref | none | Work array | Length from `fht_u_scratch_len` |

**Result:** `$out` and `$out_std` hold the transform and its uncertainty.

**Errors:** Invalid, Length or Overflow: an input is outside its limits, or an array has the wrong length. Fix: obey the limits.

**Example:**

```perl
use Math::RiceMath::Fftlog qw(:all);
my $a = [ map { exp( -( $_ / 4 - 1 )**2 ) } 0 .. 7 ];
my ( $o, $e ) = ( [ (0) x 8 ], [ (0) x 8 ] );
fht_u( $a, [0.01], [ 0.5, 0.25, 0.0, 0.0 ], $o, $e, [ (0) x fht_u_scratch_len(8) ] );
printf "%.8g %.8g\n", $o->[0], $e->[0];
```

Printed output:

```text
0.52083802 0.0094512614
```

**Method:** First-order propagation of the input uncertainty through the linear transform.

### `ifht_u`

**In plain words:** It makes `ifht` and the standard uncertainty of each output.

**Call:** `ifht_u( $a, $std_dev, \@parameters, $out, $out_std, $scratch );`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| (see `fht`) | | | Same as `fht_u`. | |

**Result:** `$out` and `$out_std` hold the inverse transform and its uncertainty.

**Errors:** Invalid, Length or Overflow: as for `fht_u`. Fix: obey the limits.

**Example:**

```perl
use Math::RiceMath::Fftlog qw(:all);
my $a = [ map { exp( -( $_ / 4 - 1 )**2 ) } 0 .. 7 ];
my ( $o, $e ) = ( [ (0) x 8 ], [ (0) x 8 ] );
ifht_u( $a, [0.01], [ 0.5, 0.25, 0.0, 0.0 ], $o, $e, [ (0) x fht_u_scratch_len(8) ] );
printf "%.8g %.8g\n", $o->[0], $e->[0];
```

Printed output:

```text
0.54678241 0.013154982
```

**Method:** As for `fht_u`, with the inverse kernel.

### `spherical_bessel_u`

**In plain words:** It makes `spherical_bessel` and the standard uncertainty of each output.

**Call:** `spherical_bessel_u( $a, $std_dev, \@parameters, $out, $out_std, $scratch );`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| (see `fht`) | | | Same as `fht_u`. The first parameter is `l`. | |

**Result:** `$out` and `$out_std` hold the transform and its uncertainty.

**Errors:** Invalid, Length or Overflow: as for `fht_u`. Fix: obey the limits.

**Example:**

```perl
use Math::RiceMath::Fftlog qw(:all);
my $a = [ map { exp( -( $_ / 4 - 1 )**2 ) } 0 .. 7 ];
my ( $o, $e ) = ( [ (0) x 8 ], [ (0) x 8 ] );
spherical_bessel_u( $a, [0.01], [ 1.0, 0.25, 0.0, 0.0 ], $o, $e, [ (0) x fht_u_scratch_len(8) ] );
printf "%.8g %.8g\n", $o->[0], $e->[0];
```

Printed output:

```text
1.8709096 0.023454084
```

**Method:** As for `fht_u`.

### `ispherical_bessel_u`

**In plain words:** It makes `ispherical_bessel` and the standard uncertainty of each output.

**Call:** `ispherical_bessel_u( $a, $std_dev, \@parameters, $out, $out_std, $scratch );`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| (see `fht`) | | | Same as `fht_u`. The first parameter is `l`. | |

**Result:** `$out` and `$out_std` hold the inverse transform and its uncertainty.

**Errors:** Invalid, Length or Overflow: as for `fht_u`. Fix: obey the limits.

**Example:**

```perl
use Math::RiceMath::Fftlog qw(:all);
my $a = [ map { exp( -( $_ / 4 - 1 )**2 ) } 0 .. 7 ];
my ( $o, $e ) = ( [ (0) x 8 ], [ (0) x 8 ] );
ispherical_bessel_u( $a, [0.01], [ 1.0, 0.25, 0.0, 0.0 ], $o, $e, [ (0) x fht_u_scratch_len(8) ] );
printf "%.8g %.8g\n", $o->[0], $e->[0];
```

Printed output:

```text
0.24068739 0.0048865241
```

**Method:** As for `fht_u`.

### `mellin_u`

**In plain words:** It makes `mellin` and the variance of each output.

**Call:** `mellin_u( $a, $std_dev, $dln, $c, $out, $out_var, $scratch );`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | array ref | function unit | Real samples | Finite; at least 1 item |
| `std_dev` | array ref | function unit | Standard uncertainty | One item, or one item for each sample |
| `dln` | number | natural log | Grid step | Above 0 |
| `c` | number | none | Real part of the Mellin variable | Finite |
| `out` | array ref | none | Result | Same length as `a` |
| `out_var` | array ref | none | Variance triples | 3 items for each sample |
| `scratch` | array ref | none | Work array | Length from `fht_u_scratch_len` |

**Result:** `$out` holds hash refs. `$out_var` holds the variance of the real part, the variance of the imaginary part and their covariance for each sample.

**Errors:** Invalid, Length or Overflow: as for `fht_u`. Fix: obey the limits.

**Example:**

```perl
use Math::RiceMath::Fftlog qw(:all);
my $a = [ map { exp( -( $_ / 4 - 1 )**2 ) } 0 .. 7 ];
my ( $o, $v ) = ( [ (0) x 8 ], [ (0) x 24 ] );
mellin_u( $a, [0.01], 0.25, 1.0, $o, $v, [ (0) x fht_u_scratch_len(8) ] );
printf "%.8g %.8g\n", $o->[0]{re}, $v->[0];
```

Printed output:

```text
1.786111 8.9733857e-05
```

**Method:** First-order propagation through the discrete Fourier sum.

### `amplitude_phase_std`

**In plain words:** It turns the variance of a complex number into the uncertainty of its amplitude and phase.

**Call:** `my $pair = amplitude_phase_std( $re, $im, $var_re, $var_im, $cov );`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `re` | number | none | Real part | Finite |
| `im` | number | none | Imaginary part | Finite |
| `var_re` | number | none | Variance of the real part | At least 0 |
| `var_im` | number | none | Variance of the imaginary part | At least 0 |
| `cov` | number | none | Covariance | Finite |

**Result:** An array ref: the standard uncertainty of the amplitude, then of the phase.

**Errors:** Invalid: an input is outside its limits. Fix: obey the limits.

**Example:**

```perl
use Math::RiceMath::Fftlog qw(:all);
my $p = amplitude_phase_std( 3.0, 4.0, 0.01, 0.01, 0.0 );
printf "%.10g %.10g\n", @{$p};
```

Printed output:

```text
0.1 0.02
```

**Method:** First-order propagation from the real and imaginary parts.

### `hankel_ogata`

**In plain words:** It finds the Hankel integral of a function for one value of `k`.

**Call:** `my $pair = hankel_ogata( $f, $nu, $k, $n, $h );`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `f` | code ref | function unit | The function; it gets one node and gives a number | Must not die |
| `nu` | integer | none | Order of the Bessel kernel | Within the C library range |
| `k` | number | reciprocal grid unit | Wave number | Above 0 |
| `n` | integer | nodes | Number of nodes | At least 1 |
| `h` | number | none | Step | Above 0 |

**Result:** An array ref: the integral, then the estimate of the truncation error. There is no `_f32` form.

**Errors:** Invalid, Overflow: an input is outside its limits. A `die` in `$f` is caught, the node is NaN, and the same exception is thrown again after the C call. Fix: obey the limits; make `$f` not die.

**Example:**

```perl
use Math::RiceMath::Fftlog qw(:all);
my $r = hankel_ogata( sub { my ($x) = @_;
return exp( -$x * $x ) }, 0, 1.0, 40, 0.05 );
printf "%.8g\n", $r->[0];
```

Printed output:

```text
0.39135269
```

**Method:** Ogata quadrature with zeros of the Bessel function.

## Errors

A C status that is not zero throws an object. Its class is a subclass of `Math::RiceMath::Fftlog::Error`. Catch it with `eval` and test it with `->isa`.

| Class | Meaning |
| --- | --- |
| `Math::RiceMath::Fftlog::Error::Invalid` | An input is outside its limits |
| `Math::RiceMath::Fftlog::Error::Length` | An array has the wrong length |
| `Math::RiceMath::Fftlog::Error::Overflow` | The value does not fit |
| `Math::RiceMath::Fftlog::Error::Null` | A pointer is null |
| `Math::RiceMath::Fftlog::Error::Internal` | An internal fault of the C library |
| `Math::RiceMath::Fftlog::Error::LibraryNotFound` | The C library file is missing |

The object has the methods `status`, `kind`, `kind_name`, `field` and `reason`. In a string, it gives the message.

## Number types

A Perl number is a double. The plain names use `double` in C. The `_f32` names use `float`. A size or count is a non-negative integer.

## Accuracy

The C library gives the same bits as the Rust core. The tests replay every fixture row and compare the bits, the status codes and the detail fields.

## Release notes

Version 0.1.0 is the first version.

## Help

Open an issue in the repository.

## Technical notes

The Perl steps of `tools/gate.sh` run `perl -c`, `podchecker`, `perlcritic` with `perl/.perlcriticrc`, `perltidy` with `perl/.perltidyrc`, and `prove -r perl/t`. A lint exception has this form: `## no critic (Policy::Name) -- reason`. The test `perl/t/20-docs.t` keeps this page equal to the example. The test `perl/t/21-dist.t` builds the dist in a temporary copy.

## Example

The code below is the file `perl/examples/example.pl`. A test keeps it equal to this page.

```perl
package main;

use strict;
use warnings;
use Math::RiceMath::Fftlog qw(
    ln_gamma log_grid low_ringing_offset reciprocal_center fht_scratch_len amplitude_phase_std
);

my $g = ln_gamma( { re => 0.25, im => 0.125 } );
printf "ln gamma = %.10g %+.10gi\n", $g->{re}, $g->{im};

my $grid = log_grid( 2.0, 0.25, [ (0) x 5 ] );
print 'grid = ', join( q{ }, map { sprintf '%.6f', $_ } @{$grid} ), "\n";

my $offset = low_ringing_offset( 0.5, 0.0, 0.25, 0.0 );
printf "low ringing offset = %.10g\n", $offset;
printf "reciprocal center = %.10g\n",  reciprocal_center( 2.0, $offset );
print 'scratch length for 8 samples = ', fht_scratch_len(8), "\n";

my $pair = amplitude_phase_std( 3.0, 4.0, 0.01, 0.01, 0.0 );
printf "amplitude and phase std = %.10g %.10g\n", @{$pair};

my $ok = eval { ln_gamma( { re => -1.0, im => 0.0 } ); 1 };
if ( !$ok && ref $@ && $@->isa('Math::RiceMath::Fftlog::Error') ) {
    printf "is invalid input: %s\n",
        $@->isa('Math::RiceMath::Fftlog::Error::Invalid') ? 'true' : 'false';
    print 'field = ', $@->field, ', reason = ', $@->reason, "\n";
}

1;
```

<!-- expected output of perl/examples/example.pl -->
```text
ln gamma = 1.167124745 -0.4916492092i
grid = 1.213061 1.557602 2.000000 2.568051 3.297443
low ringing offset = 0.09378820188
reciprocal center = 0.5491635488
scratch length for 8 samples = 13
amplitude and phase std = 0.1 0.02
is invalid input: true
field = z, reason = must have a real part above 0 and parts of at most 1e6 in size
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-fftlog/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-fftlog/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
