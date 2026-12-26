//! `FFTLog` coefficients and the offset that makes the Nyquist coefficient real.

use core::f64::consts::{LN_2, PI, TAU};

use crate::{Complex, Error, Float, ln_gamma};

/// An error for an argument that breaks its rule.
fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// Check the real parts of both gamma arguments.
fn real_parts(mu: f64, bias: f64) -> Result<(f64, f64), Error> {
    if !mu.is_finite() {
        return Err(invalid("mu", "must be finite"));
    }
    let up = (mu + 1.0 + bias) / 2.0;
    let down = (mu + 1.0 - bias) / 2.0;
    if !(bias.is_finite() && up > 0.0 && down > 0.0 && up <= 1e6 && down <= 1e6) {
        return Err(invalid(
            "bias",
            "must be finite and give gamma real parts above 0 and at most 1e6",
        ));
    }
    Ok((up, down))
}

/// Check the grid spacing against the largest required frequency.
fn spacing(dln: f64) -> Result<(), Error> {
    if !(dln.is_finite() && dln > 0.0) {
        return Err(invalid("dln", "must be finite and above 0"));
    }
    Ok(())
}

/// Convert a slice size without an integer cast that can lose bits before rounding.
fn size_float(n: usize) -> f64 {
    n.to_le_bytes()
        .iter()
        .rev()
        .fold(0.0, |value, byte| value * 256.0 + f64::from(*byte))
}

/// The logarithm of U(bias + i y) without the `y ln 2` part of the phase.
fn log_u(up: f64, down: f64, bias: f64, y: f64) -> Result<Complex<f64>, Error> {
    let numerator = ln_gamma(Complex::new(up, y / 2.0))?;
    let denominator = ln_gamma(Complex::new(down, -y / 2.0))?;
    Ok(Complex::new(
        bias * LN_2 + numerator.re - denominator.re,
        numerator.im - denominator.im,
    ))
}

/// Sum two numbers as a rounded sum and its exact error.
fn two_sum(a: f64, b: f64) -> (f64, f64) {
    let s = a + b;
    let bb = s - a;
    (s, (a - (s - bb)) + (b - bb))
}

/// Multiply two numbers as a rounded product and its exact error.
fn two_prod(a: f64, b: f64) -> (f64, f64) {
    let p = a * b;
    (p, libm::fma(a, b, -p))
}

/// The low part of 2 pi after `TAU` (the next 53 bits).
const TAU_LOW: f64 = 2.449_293_598_294_706_4e-16;

/// The phase `im - y offset + y ln 2` reduced near zero by multiples of 2 pi, with the rounding
/// errors of the large terms kept.
fn reduced_phase(value_im: f64, y: f64, offset: f64) -> f64 {
    let (p_hi, p_lo) = two_prod(y, offset);
    let (l_hi, l_lo) = two_prod(y, LN_2);
    let (s1, e1) = two_sum(value_im, -p_hi);
    let (s2, e2) = two_sum(s1, l_hi);
    let low = e1 + e2 + l_lo - p_lo;
    let r = libm::remainder(s2, TAU);
    let k = libm::rint((s2 - r) / TAU);
    r + (low - k * TAU_LOW)
}

/// Fill a buffer with the numbers that the transform multiplies in. You rarely call it yourself,
/// because [`fht`](crate::fht) does it. Call it to inspect the numbers.
///
/// Fill the first `n / 2 + 1` items with the `FFTLog` coefficients.
///
/// For `y = 2 pi m / (n dln)`, each item is
/// `2^(bias + i y) gamma((mu + 1 + bias + i y)/2)` divided by
/// `gamma((mu + 1 - bias - i y)/2)`, times `exp(-i y offset)`.
/// The gamma ratio uses [`ln_gamma`]. Computation uses `f64`, then rounds to `T`.
/// Extra items of `out` stay unchanged.
///
/// # How it fits
///
/// [`fht`](crate::fht) and [`ifht`](crate::ifht) call this function. Pick `offset` with [`low_ringing_offset`](crate::low_ringing_offset). The numbers
/// come from [`ln_gamma`](crate::ln_gamma). On a log grid the Hankel transform is a
/// [convolution](https://en.wikipedia.org/wiki/Convolution), so an FFT turns it into a product with
/// these numbers.
///
/// # Errors
/// [`Error::InvalidInput`] names `mu` or `offset` if it is not finite; `bias` if
/// either gamma real part is outside `(0, 1e6]`; `n` if it is zero; or `dln`
/// if it is not finite and positive or a gamma imaginary part exceeds 1e6.
/// A phase product that does not fit gives an input error for `offset`.
/// [`Error::Length`] names `out` if it has fewer than `n / 2 + 1` items.
/// These input and length errors leave `out` unchanged.
/// [`Error::Overflow`] means a coefficient does not fit in `T`; earlier items
/// can then have been written.
///
/// # Examples
/// ```
/// use ricemath_fftlog::{Complex, coefficients};
/// let mut out = [Complex::ZERO; 5];
/// coefficients(0.0_f64, 0.0, 8, 0.25, 0.0, &mut out)?;
/// assert_eq!(out[0], Complex::new(1.0, 0.0));
/// assert!((out[1].re.hypot(out[1].im) - 1.0).abs() < 1e-14);
/// # Ok::<(), ricemath_fftlog::Error>(())
/// ```
///
/// # References
///
/// - The formula is published in `talman1978` (Talman 1978); not read.
/// - The formula is published in `hamilton2000` (Hamilton 2000); not read.
/// - See also `wiki-convolution` (Wikipedia contributors 2026); not read.
/// - Incomplete: Talman 1978 and Hamilton 2000 not read (read: none); no derivation.
/// - Method: `docs/methods/coefficient.md#coefficients`.
pub fn coefficients<T: Float>(
    mu: T,
    bias: T,
    n: usize,
    dln: T,
    offset: T,
    out: &mut [Complex<T>],
) -> Result<(), Error> {
    let (up, down) = real_parts(mu.to_f64(), bias.to_f64())?;
    spacing(dln.to_f64())?;
    if n == 0 {
        return Err(invalid("n", "must be above 0"));
    }
    let required = n / 2 + 1;
    if out.len() < required {
        return Err(Error::Length {
            name: "out",
            expected: required,
            found: out.len(),
        });
    }
    let size = size_float(n);
    let frequency = TAU / dln.to_f64();
    let max_y = (size_float(n / 2) / size) * frequency;
    if !max_y.is_finite() || max_y / 2.0 > 1e6 {
        return Err(invalid(
            "dln",
            "must give gamma imaginary parts of at most 1e6",
        ));
    }
    let offset = offset.to_f64();
    if !offset.is_finite() || !(max_y * offset).is_finite() {
        return Err(invalid(
            "offset",
            "must be finite and give a finite phase product",
        ));
    }
    let mut m = 0.0;
    for item in out.iter_mut().take(required) {
        let y = (m / size) * frequency;
        let value = log_u(up, down, bias.to_f64(), y)?;
        let amplitude = libm::exp(value.re);
        let phase = reduced_phase(value.im, y, offset);
        let re = T::from_f64(amplitude * libm::cos(phase));
        let im = T::from_f64(amplitude * libm::sin(phase));
        if !re.is_finite() || !im.is_finite() {
            return Err(Error::Overflow {
                function: "coefficients",
            });
        }
        *item = Complex::new(re, im);
        m += 1.0;
    }
    Ok(())
}

/// Find the best offset between the two grids, so that the transform has little ringing at the grid
/// ends.
///
/// Return the low-ringing offset nearest to `initial`.
///
/// At `y = pi / dln`, choose `offset` so that
/// `Im(log U(bias + i y)) - y offset` is an integer multiple of pi.
/// Valid offsets are spaced by `dln`; the result is within `dln / 2` of
/// `initial`, apart from rounding. An exact tie uses an even multiple of `dln`.
/// Computation uses `f64`, then rounds to `T`.
///
/// # How it fits
///
/// Pass the result as `offset` to [`fht`](crate::fht), [`coefficients`](crate::coefficients) and [`reciprocal_center`](crate::reciprocal_center). It uses
/// [`ln_gamma`](crate::ln_gamma). See also [ringing](https://en.wikipedia.org/wiki/Ringing_(signal)).
///
/// # Errors
/// [`Error::InvalidInput`] names `mu` if it is not finite; `bias` if either
/// gamma real part is outside `(0, 1e6]`; `dln` if it is not finite and positive
/// or `pi / (2 dln)` exceeds 1e6; or `initial` if it or `initial / dln` is not finite.
/// [`Error::Overflow`] means the result does not fit in `T`.
///
/// # Examples
/// ```
/// use ricemath_fftlog::{Complex, coefficients, low_ringing_offset};
/// let offset = low_ringing_offset(0.0_f64, 0.0, 0.25, 0.0)?;
/// assert!(offset.abs() <= 0.125);
/// let mut out = [Complex::ZERO; 5];
/// coefficients(0.0, 0.0, 8, 0.25, offset, &mut out)?;
/// assert!(out[4].im.abs() < 1e-13);
/// # Ok::<(), ricemath_fftlog::Error>(())
/// ```
///
/// # References
///
/// - The formula is published in `talman1978` (Talman 1978); not read.
/// - The formula is published in `hamilton2000` (Hamilton 2000); not read.
/// - Incomplete: Talman 1978 and Hamilton 2000 not read (read: none); no derivation.
/// - Method: `docs/methods/coefficient.md#low_ringing_offset`.
pub fn low_ringing_offset<T: Float>(mu: T, bias: T, dln: T, initial: T) -> Result<T, Error> {
    let (up, down) = real_parts(mu.to_f64(), bias.to_f64())?;
    let dln = dln.to_f64();
    spacing(dln)?;
    let y = PI / dln;
    if !y.is_finite() || y / 2.0 > 1e6 {
        return Err(invalid(
            "dln",
            "must give gamma imaginary parts of at most 1e6",
        ));
    }
    let initial = initial.to_f64();
    if !initial.is_finite() || !(initial / dln).is_finite() {
        return Err(invalid(
            "initial",
            "must be finite and give a finite initial / dln",
        ));
    }
    let phase = log_u(up, down, bias.to_f64(), y)?.im + y * LN_2;
    let base = phase / y;
    let result = T::from_f64(initial + libm::remainder(base - initial, dln));
    if !result.is_finite() {
        return Err(Error::Overflow {
            function: "low_ringing_offset",
        });
    }
    Ok(result)
}
