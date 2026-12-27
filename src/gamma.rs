//! The logarithm of the gamma function of a complex number in the right half-plane.

use crate::{Complex, Error, Float};

/// `B(2k) / (2k (2k - 1))` for k = 1 to 7: the coefficients of Stirling's series.
const SERIES: [(f64, f64); 7] = [
    (1.0, 12.0),
    (-1.0, 360.0),
    (1.0, 1260.0),
    (-1.0, 1680.0),
    (1.0, 1188.0),
    (-691.0, 360_360.0),
    (1.0, 156.0),
];

/// The principal logarithm of `z`, which is not 0.
fn ln<T: Float>(z: Complex<T>) -> Complex<T> {
    Complex::new(z.re.hypot(z.im).ln(), z.im.atan2(z.re))
}

/// Give the logarithm of the gamma function of a complex number. Use it when the gamma function
/// itself would be too large to hold.
///
/// The logarithm of the gamma function of `z`, with a real part greater than 0. The imaginary
/// part is the continuous one: it is 0 on the real axis and is not reduced to `-pi..=pi`.
///
/// The method: the recurrence `ln gamma(z) = ln gamma(z + 1) - ln z` until the size of `z` is
/// at least 10, then Stirling's series.
///
/// # How it fits
///
/// Use [`coefficients`](crate::coefficients) and [`low_ringing_offset`](crate::low_ringing_offset), which call it. The method is the recurrence and
/// the [Stirling series](https://en.wikipedia.org/wiki/Stirling%27s_approximation).
///
/// # Errors
/// [`Error::InvalidInput`] when the real part is not greater than 0, or a part is above 1e6 in
/// size or is not a number.
///
/// # Examples
/// ```
/// use ricemath_fftlog::{Complex, ln_gamma};
/// let y = ln_gamma(Complex::new(5.0_f64, 0.0))?;
/// assert!((y.re - 24.0_f64.ln()).abs() < 1e-14);
/// assert_eq!(y.im, 0.0);
/// # Ok::<(), ricemath_fftlog::Error>(())
/// ```
///
/// # References
///
/// - The algorithm is described in `wiki-stirling` (Wikipedia contributors 2026); not read.
/// - Incomplete: no read source for the Stirling series coefficients; no derivation.
/// - Method: `docs/methods/gamma.md#ln_gamma`.
pub fn ln_gamma<T: Float>(z: Complex<T>) -> Result<Complex<T>, Error> {
    let most = T::from_f64(1e6);
    if !(z.re > T::ZERO && z.re <= most && z.im >= -most && z.im <= most) {
        return Err(Error::InvalidInput {
            name: "z",
            reason: "must have a real part above 0 and parts of at most 1e6 in size",
        });
    }
    let mut z = z;
    let mut shift = Complex::ZERO;
    while z.re.hypot(z.im) < T::from_f64(10.0) {
        shift = shift + ln(z);
        z.re = z.re + T::ONE;
    }
    let square = z.re * z.re + z.im * z.im;
    let inverse = Complex::new(z.re / square, -z.im / square);
    let step = inverse * inverse;
    let mut power = inverse;
    let mut series = Complex::ZERO;
    for (over, under) in SERIES {
        let c = T::from_f64(over / under);
        series = series + Complex::new(power.re * c, power.im * c);
        power = power * step;
    }
    let half = T::from_f64(0.5);
    let constant = T::from_f64(0.918_938_533_204_672_8);
    let main = Complex::new(z.re - half, z.im) * ln(z) - z;
    Ok(main + series + Complex::new(constant, T::ZERO) - shift)
}

/// A two-part number: the value is `hi + lo`, with `lo` at most half a step of `hi`.
pub(crate) type Dd = (f64, f64);

/// `ln 2` as two parts.
pub(crate) const LN2_DD: Dd = (core::f64::consts::LN_2, 2.319_046_813_846_299_6e-17);
/// `2 pi` as two parts.
pub(crate) const TWO_PI_DD: Dd = (core::f64::consts::TAU, 2.449_293_598_294_706_4e-16);

/// `(1/2) ln(2 pi)` as two parts.
const HALF_LN_2PI_DD: Dd = (0.918_938_533_204_672_8, -3.878_294_158_067_241_4e-17);

/// Sum of two numbers with the exact rounding error.
fn two_sum(a: f64, b: f64) -> Dd {
    let s = a + b;
    let bb = s - a;
    (s, (a - (s - bb)) + (b - bb))
}

/// Sum when `|a| >= |b|`, or `a` is 0.
fn quick(a: f64, b: f64) -> Dd {
    let s = a + b;
    (s, b - (s - a))
}

/// Product of two numbers with the exact rounding error.
fn two_prod(a: f64, b: f64) -> Dd {
    let p = a * b;
    (p, libm::fma(a, b, -p))
}

/// The negative of a two-part number.
pub(crate) fn dd_neg(a: Dd) -> Dd {
    (-a.0, -a.1)
}

/// The sum of two two-part numbers.
pub(crate) fn dd_add(a: Dd, b: Dd) -> Dd {
    let (s, e) = two_sum(a.0, b.0);
    let (t, f) = two_sum(a.1, b.1);
    let (s, e) = quick(s, e + t);
    quick(s, e + f)
}

/// The difference of two two-part numbers.
pub(crate) fn dd_sub(a: Dd, b: Dd) -> Dd {
    dd_add(a, dd_neg(b))
}

/// The product of two two-part numbers.
pub(crate) fn dd_mul(a: Dd, b: Dd) -> Dd {
    let (p, e) = two_prod(a.0, b.0);
    quick(p, e + (a.0 * b.1 + a.1 * b.0))
}

/// The product of a two-part number and an `f64`.
pub(crate) fn dd_mulf(a: Dd, b: f64) -> Dd {
    let (p, e) = two_prod(a.0, b);
    quick(p, e + a.1 * b)
}

/// The quotient of a two-part number and an `f64`.
fn dd_divf(a: Dd, b: f64) -> Dd {
    let q1 = a.0 / b;
    let r = dd_sub(a, two_prod(q1, b));
    quick(q1, r.0 / b)
}

/// The quotient of two two-part numbers.
pub(crate) fn dd_div(a: Dd, b: Dd) -> Dd {
    let q1 = a.0 / b.0;
    let r = dd_sub(a, dd_mulf(b, q1));
    let q2 = r.0 / b.0;
    let r = dd_sub(r, dd_mulf(b, q2));
    let q3 = r.0 / b.0;
    let (s, e) = quick(q1, q2);
    quick(s, e + q3)
}

/// `exp(t)` as two parts, for `t` of at most 700 in size.
fn dd_exp(t: f64) -> Dd {
    let mut k = libm::round(t / LN2_DD.0);
    let r = dd_sub((t, 0.0), dd_mulf(LN2_DD, k));
    let mut sum = (1.0, 0.0);
    let mut term = (1.0, 0.0);
    let mut n = 1.0;
    while n < 60.0 {
        term = dd_divf(dd_mul(term, r), n);
        sum = dd_add(sum, term);
        if term.0.abs() < 1e-36 {
            break;
        }
        n += 1.0;
    }
    while k > 0.5 {
        sum = (sum.0 * 2.0, sum.1 * 2.0);
        k -= 1.0;
    }
    while k < -0.5 {
        sum = (sum.0 * 0.5, sum.1 * 0.5);
        k += 1.0;
    }
    sum
}

/// Sine and cosine of an `f64` of at most 4 in size, each as two parts.
fn dd_sincos(t: f64) -> (Dd, Dd) {
    let mut sin = (0.0, 0.0);
    let mut cos = (0.0, 0.0);
    let mut term = (1.0, 0.0);
    let mut n = 0.0;
    while n < 80.0 {
        let phase = n % 4.0;
        if phase < 0.5 {
            cos = dd_add(cos, term);
        } else if phase < 1.5 {
            sin = dd_add(sin, term);
        } else if phase < 2.5 {
            cos = dd_sub(cos, term);
        } else {
            sin = dd_sub(sin, term);
        }
        n += 1.0;
        term = dd_divf(dd_mulf(term, t), n);
        if term.0.abs() < 1e-36 && n > 2.0 {
            break;
        }
    }
    (sin, cos)
}

/// The angle of the vector `(x, y)` with `x` above 0 or `y` not 0, as two parts: the rounded angle
/// plus the small angle between the vector and the direction of the rounded angle.
pub(crate) fn dd_arg(x: Dd, y: Dd) -> Dd {
    let t = libm::atan2(y.0, x.0);
    let (s, c) = dd_sincos(t);
    let a = dd_add(dd_mul(x, c), dd_mul(y, s));
    let b = dd_sub(dd_mul(y, c), dd_mul(x, s));
    dd_add((t, 0.0), dd_div(b, a))
}

/// The natural logarithm of the size of the vector `(x, y)`, as two parts: the rounded value plus
/// half the relative rest of the squared size after `exp` of the rounded value.
fn dd_ln_abs(x: Dd, y: Dd) -> Dd {
    let s = dd_add(dd_mul(x, x), dd_mul(y, y));
    let l0 = 0.5 * libm::log(s.0);
    let e = dd_exp(l0);
    let e2 = dd_mul(e, e);
    let rest = dd_sub(s, e2);
    let delta = rest.0 / e2.0;
    two_sum(l0, 0.5 * delta)
}

/// Check the range of [`ln_gamma`] on the two-part argument.
fn check_range(x: Dd, y: Dd) -> Result<(), Error> {
    ln_gamma(Complex::new(x.0, y.0)).map(|_| ())
}

/// The logarithm of the gamma function with the imaginary part as two `f64`, for `x + i y` with
/// `x` and `y` given as two parts. The real part has two parts too, because its
/// error is multiplied by the size of the imaginary part. The error of the imaginary part is at most `1e-17 (1 + |im|)`.
///
/// The derivation is in `docs/methods/gamma.md#ln_gamma_split`.
pub(crate) fn ln_gamma_split(x: Dd, y: Dd) -> Result<(Dd, Dd), Error> {
    check_range(x, y)?;
    let mut zx = x;
    let zy = y;
    let mut prod = ((1.0, 0.0), (0.0, 0.0));
    let mut guess = 0.0;
    let mut steps = false;
    while libm::hypot(zx.0, zy.0) < 14.0 {
        let (pr, pi) = prod;
        prod = (
            dd_sub(dd_mul(pr, zx), dd_mul(pi, zy)),
            dd_add(dd_mul(pr, zy), dd_mul(pi, zx)),
        );
        guess += libm::atan2(zy.0, zx.0);
        zx = dd_add(zx, (1.0, 0.0));
        steps = true;
    }
    let (shift_re, shift) = if steps {
        let arg = dd_arg(prod.0, prod.1);
        let turns = libm::round((guess - arg.0) / TWO_PI_DD.0);
        (
            dd_ln_abs(prod.0, prod.1),
            dd_add(arg, dd_mulf(TWO_PI_DD, turns)),
        )
    } else {
        ((0.0, 0.0), (0.0, 0.0))
    };
    let theta = dd_arg(zx, zy);
    let l = dd_ln_abs(zx, zy);
    let xh = dd_sub(zx, (0.5, 0.0));
    let main = dd_sub(dd_add(dd_mul(xh, theta), dd_mul(zy, l)), zy);
    let main_re = dd_sub(dd_sub(dd_mul(xh, l), dd_mul(zy, theta)), zx);
    let (hx, hy) = (zx.0, zy.0);
    let square = hx * hx + hy * hy;
    let (ire, iim) = (hx / square, -hy / square);
    let (sre, sim) = (ire * ire - iim * iim, 2.0 * ire * iim);
    let (mut pre, mut pim) = (ire, iim);
    let mut series = 0.0;
    let mut series_re = 0.0;
    for (over, under) in SERIES {
        series += pim * (over / under);
        series_re += pre * (over / under);
        let next = (pre * sre - pim * sim, pre * sim + pim * sre);
        pre = next.0;
        pim = next.1;
    }
    let re = dd_sub(
        dd_add(dd_add(main_re, (series_re, 0.0)), HALF_LN_2PI_DD),
        shift_re,
    );
    Ok((re, dd_sub(dd_add(main, (series, 0.0)), shift)))
}

#[cfg(test)]
mod tests {
    use super::{Dd, dd_sub, ln_gamma_split};

    /// The 40 mpmath points: the two parts agree with the 60-digit oracle.
    #[test]
    fn split_matches_mpmath_oracle() {
        let text = include_str!("../tests/sverif/generated/gamma_split.tsv");
        let mut count = 0;
        for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
            let mut f = [0.0_f64; 4];
            for (slot, v) in f.iter_mut().zip(line.split('\t')) {
                *slot = v.parse().unwrap();
            }
            let (_, im) = ln_gamma_split((f[0], 0.0), (f[1], 0.0)).unwrap();
            let want: Dd = (f[2], f[3]);
            let diff = dd_sub(im, want);
            let err = diff.0.abs();
            assert!(
                err <= 1e-17 * (1.0 + want.0.abs()),
                "x {} y {} err {err:e}",
                f[0],
                f[1]
            );
            count += 1;
        }
        assert_eq!(count, 40);
    }
}
