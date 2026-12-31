//! The Hankel integral at one point by the rule of Ogata (2005).

use core::f64::consts::PI;

use crate::Error;
use crate::transform::invalid;

/// The first zero of `J_nu` above `start`, found from a point after the previous zero.
fn next_zero(nu: i32, start: f64) -> Option<f64> {
    let mut lo = start;
    let mut f_lo = libm::jn(nu, lo);
    for _ in 0..16 {
        let hi = lo + 1.0;
        let f_hi = libm::jn(nu, hi);
        if f_lo * f_hi <= 0.0 {
            let (mut a, mut b, mut fa) = (lo, hi, f_lo);
            for _ in 0..64 {
                let mid = f64::midpoint(a, b);
                let fm = libm::jn(nu, mid);
                if fa * fm <= 0.0 {
                    b = mid;
                } else {
                    a = mid;
                    fa = fm;
                }
            }
            return Some(f64::midpoint(a, b));
        }
        lo = hi;
        f_lo = f_hi;
    }
    None
}

/// The map `psi(t) = t tanh((pi / 2) sinh t)` and its derivative.
fn psi(t: f64) -> (f64, f64) {
    let a = PI * libm::sinh(t);
    if a > 300.0 {
        return (t, 1.0);
    }
    let value = t * libm::tanh(0.5 * a);
    let slope = (PI * t * libm::cosh(t) + libm::sinh(a)) / (1.0 + libm::cosh(a));
    (value, slope)
}

/// Compute the Hankel integral for one value of `k`. Use it when `k` is not on a log grid, or when
/// you need one value only.
///
/// Compute `integral_0^inf f(x) J_nu(k x) x dx` with the double-exponential rule of Ogata.
///
/// With `y = k x` the integral is `k^-2 integral g(y) J_nu(y) dy` for `g(y) = y f(y / k)`.
/// The rule is `pi sum_(m=1)^n w_m g(pi psi(h xi_m) / h) J_nu(pi psi(h xi_m) / h) psi'(h xi_m)`,
/// with `psi(t) = t tanh((pi / 2) sinh t)`, `xi_m = j_(nu,m) / pi` for the zeros `j_(nu,m)` of
/// `J_nu`, and `w_m = Y_nu(j_(nu,m)) / J_(nu+1)(j_(nu,m))`. The step `h` is small (for
/// example `0.005`); `n` terms are summed (for example `1000` to `3000`).
/// The order `nu` is a non-negative integer here: the Bessel functions come from `libm`.
/// The error estimate is the absolute difference between the sum of `n` terms and
/// the sum of the first `n / 2` terms. It is an estimate, not a bound.
/// The function `f` must return finite values for `x > 0`. It runs in `f64`.
///
/// # How it fits
///
/// It is the single-point alternative to [`fht`](crate::fht). See `docs/spectral-methods.md` for measured
/// errors. The method is a [double-exponential
/// rule](https://en.wikipedia.org/wiki/Tanh-sinh_quadrature) of Ogata.
///
/// # Errors
/// [`Error::InvalidInput`] names `nu` (negative or above 1000), `k` (not finite and positive), `n` (zero)
/// or `h` (not finite and positive), or `f` if it returns a value that is not finite.
/// [`Error::Overflow`] reports a result that does not fit.
///
/// # Examples
/// ```
/// use ricemath_fftlog::hankel_ogata;
/// // The integral of exp(-x^2 / 2) J_0(k x) x dx is exp(-k^2 / 2).
/// let (value, error) = hankel_ogata(|x| (-0.5 * x * x).exp(), 0, 1.0, 2000, 0.005)?;
/// assert!((value - (-0.5_f64).exp()).abs() < 1e-6);
/// assert!(error < 1e-5);
/// # Ok::<(), ricemath_fftlog::Error>(())
/// ```
///
/// # References
///
/// - The formula is published in `ogata2005` (Ogata 2005); not read.
/// - See also `wiki-tanh-sinh` (Wikipedia contributors 2026); not read.
/// - Incomplete: Ogata 2005 not read (read: none); no derivation.
/// - Method: `docs/methods/ogata.md#hankel_ogata`.
pub fn hankel_ogata<F: Fn(f64) -> f64>(
    f: F,
    nu: i32,
    k: f64,
    n: usize,
    h: f64,
) -> Result<(f64, f64), Error> {
    if nu < 0 {
        return Err(invalid("nu", "must be a non-negative integer"));
    }
    if nu > 1000 {
        // A larger order has no zero in the search range, and `libm::jn` needs time in proportion to `nu`.
        return Err(invalid("nu", "must be at most 1000"));
    }
    if !(k.is_finite() && k > 0.0) {
        return Err(invalid("k", "must be finite and positive"));
    }
    if n == 0 {
        return Err(invalid("n", "must be at least 1"));
    }
    if !(h.is_finite() && h > 0.0) {
        return Err(invalid("h", "must be finite and positive"));
    }
    let overflow = Error::Overflow {
        function: "hankel_ogata",
    };
    let half = n / 2;
    let mut sum = 0.0;
    let mut half_sum = 0.0;
    let mut zero = f64::from(nu).max(0.5);
    for m in 1..=n {
        let start = if m == 1 { zero } else { zero + 1.0 };
        zero = next_zero(nu, start).ok_or(overflow)?;
        let xi = zero / PI;
        let weight = libm::yn(nu, zero) / libm::jn(nu + 1, zero);
        let (p, slope) = psi(h * xi);
        let y = PI * p / h;
        let fx = f(y / k);
        if !fx.is_finite() {
            return Err(invalid("f", "must return finite values"));
        }
        sum += PI * weight * fx * y * libm::jn(nu, y) * slope;
        if m == half {
            half_sum = sum;
        }
    }
    let scale = 1.0 / (k * k);
    let value = sum * scale;
    if !value.is_finite() {
        return Err(overflow);
    }
    let error = if half == 0 {
        value.abs()
    } else {
        (value - half_sum * scale).abs()
    };
    Ok((value, error))
}

#[rustfmt::skip]
#[path = "generated/ogata.rs"]
mod forms;
pub use forms::*;
