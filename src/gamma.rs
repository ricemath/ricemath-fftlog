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
