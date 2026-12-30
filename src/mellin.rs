//! Mellin transform on a logarithmic grid.

use core::f64::consts::PI;

use crate::transform::{invalid, length, overflow, weighted};
use crate::{Complex, Error, Float, fft};

/// Tell how big the work buffer of the Mellin functions must be.
///
/// Return the number of `Complex<T>` scratch items of the Mellin functions for length `n`.
///
/// It is `n` plus the work length of the private FFT. Returns `None` for zero or on overflow.
///
/// # How it fits
///
/// Give the buffer to [`mellin`](crate::mellin), [`inverse_mellin`](crate::inverse_mellin) or [`mellin_u`](crate::mellin_u). The Hankel functions use
/// [`fht_scratch_len`](crate::fht_scratch_len).
///
/// # Examples
/// ```
/// use ricemath_fftlog::mellin_scratch_len;
/// assert_eq!(mellin_scratch_len(8), Some(8));
/// assert_eq!(mellin_scratch_len(0), None);
/// ```
///
/// # References
///
/// - A definition; see the method page.
/// - Method: `docs/methods/mellin.md#mellin_scratch_len`.
#[must_use]
pub fn mellin_scratch_len(n: usize) -> Option<usize> {
    n.checked_add(fft::work_len(n)?)
}

/// The signed index of the frequency of output `m`: `m` up to `n / 2`, then `m - n`.
pub(crate) fn signed_index(m: usize, n: usize) -> f64 {
    if m > n / 2 {
        -fft::size_float(n - m)
    } else {
        fft::size_float(m)
    }
}

/// `cos` and `sin` of `sign * pi * (m (n - 1) / n)`, reduced modulo `2 pi` first.
pub(crate) fn phase<T: Float>(m: f64, n: f64, sign: f64) -> Complex<T> {
    let turns = libm::remainder(m * (n - 1.0) / n, 2.0);
    let angle = sign * PI * turns;
    Complex::new(T::from_f64(libm::cos(angle)), T::from_f64(libm::sin(angle)))
}

/// Check the shared arguments and return the scratch items.
pub(crate) fn prepare<T: Float>(
    samples: usize,
    dln: T,
    c: T,
    scratch: &mut [Complex<T>],
) -> Result<&mut [Complex<T>], Error> {
    if !(dln.is_finite() && dln > T::ZERO) {
        return Err(invalid("dln", "must be finite and positive"));
    }
    if !c.is_finite() {
        return Err(invalid("c", "must be finite"));
    }
    let needed = mellin_scratch_len(samples).ok_or_else(overflow)?;
    length("scratch", scratch.len(), needed)?;
    scratch.get_mut(..needed).ok_or_else(overflow)
}

/// Compute the Mellin transform of samples on a logarithmic grid, on the line with real part `c` in
/// the complex plane.
///
/// Compute the Mellin transform on the line with real part `c`.
///
/// `M(c + i t) = integral a(x) x^(c - 1) dx` for `x = exp(u)`, that is
/// `integral a(exp u) exp(c u) exp(i t u) du`, as the sum
/// `dln sum_j a_j exp(c u_j) exp(i t_m u_j)` with `u_j = (j - (n - 1) / 2) dln`
/// and `t_m = 2 pi m / (n dln)`. The output `out[m]` is in Fourier order:
/// for `m > n / 2` the index is `m - n`, so `t_m` is negative, and for real
/// `a` the value is the conjugate of the value at the mirrored index `n - m`. For a smooth `a` that
/// decays at both ends the sum is accurate beyond the rule of the trapezoid.
/// `scratch` needs [`mellin_scratch_len`] items. An error can leave `out` changed.
///
/// # How it fits
///
/// Undo it with [`inverse_mellin`](crate::inverse_mellin). Get the buffer size from [`mellin_scratch_len`](crate::mellin_scratch_len). For
/// uncertainties, use [`mellin_u`](crate::mellin_u). See the [Mellin
/// transform](https://en.wikipedia.org/wiki/Mellin_transform).
///
/// # Errors
/// `a` must be nonempty and finite; `dln` finite and positive; `c` finite.
/// [`Error::Length`] names `out` or `scratch` if too short.
/// [`Error::Overflow`] reports a weight `exp(c u)` or a result that does not fit.
///
/// # Examples
/// ```
/// use ricemath_fftlog::{Complex, mellin};
/// let mut out = [Complex::ZERO; 4];
/// let mut scratch = [Complex::ZERO; 4];
/// mellin(&[1.0_f64, 2.0, 3.0, 4.0], 0.5, 0.0, &mut out, &mut scratch)?;
/// assert!((out[0].re - 5.0).abs() < 1e-12);
/// # Ok::<(), ricemath_fftlog::Error>(())
/// ```
///
/// # References
///
/// - Derived in the method page from stated starting equations.
/// - Method: `docs/methods/mellin.md#mellin`.
pub fn mellin<T: Float>(
    a: &[T],
    dln: T,
    c: T,
    out: &mut [Complex<T>],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    let n = a.len();
    if n == 0 || a.iter().any(|v| !v.is_finite()) {
        return Err(invalid("a", "must be nonempty and contain finite values"));
    }
    length("out", out.len(), n)?;
    let scratch = prepare(n, dln, c, scratch)?;
    let (_, work) = scratch.split_at_mut_checked(n).ok_or_else(overflow)?;
    let data = out.get_mut(..n).ok_or_else(overflow)?;
    let size = fft::size_float(n);
    let center = (size - 1.0) / 2.0;
    let mut index = 0.0;
    for (v, input) in data.iter_mut().zip(a) {
        let u = (index - center) * dln.to_f64();
        *v = Complex::new(weighted(*input, c.to_f64() * u)?, T::ZERO);
        index += 1.0;
    }
    fft::transform(data, work, true).ok_or_else(overflow)?;
    let scale = size * dln.to_f64();
    for (m, v) in data.iter_mut().enumerate() {
        let rotated = *v * phase(signed_index(m, n), size, -1.0);
        let re = T::from_f64(rotated.re.to_f64() * scale);
        let im = T::from_f64(rotated.im.to_f64() * scale);
        if !(re.is_finite() && im.is_finite()) {
            return Err(overflow());
        }
        *v = Complex::new(re, im);
    }
    Ok(())
}

/// Undo [`mellin`](crate::mellin): go from the transform values back to the samples. Use the same grid and `c` as
/// for the forward call.
///
/// The input is in the order of the output of [`mellin`]. The result is the real
/// part: the input of a real function is conjugate symmetric, so the imaginary part
/// is rounding error. `scratch` needs [`mellin_scratch_len`] items.
///
/// # How it fits
///
/// It pairs with [`mellin`](crate::mellin) and needs the same `dln` and `c`.
///
/// # Errors
/// The rules of [`mellin`] apply. A non-finite input gives [`Error::InvalidInput`] naming `m`.
///
/// # Examples
/// ```
/// use ricemath_fftlog::{Complex, inverse_mellin, mellin};
/// let a = [1.0_f64, 2.0, 3.0];
/// let mut m = [Complex::ZERO; 3];
/// let mut back = [0.0; 3];
/// let mut scratch = [Complex::ZERO; 3 + 16];
/// mellin(&a, 0.5, 0.3, &mut m, &mut scratch)?;
/// inverse_mellin(&m, 0.5, 0.3, &mut back, &mut scratch)?;
/// assert!(back.iter().zip(a).all(|(v, a)| (*v - a).abs() < 1e-12));
/// # Ok::<(), ricemath_fftlog::Error>(())
/// ```
///
/// # References
///
/// - Derived in the method page from stated starting equations.
/// - Method: `docs/methods/mellin.md#inverse_mellin`.
pub fn inverse_mellin<T: Float>(
    m: &[Complex<T>],
    dln: T,
    c: T,
    out: &mut [T],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    let n = m.len();
    if n == 0 || m.iter().any(|v| !(v.re.is_finite() && v.im.is_finite())) {
        return Err(invalid("m", "must be nonempty and contain finite values"));
    }
    length("out", out.len(), n)?;
    let scratch = prepare(n, dln, c, scratch)?;
    let (data, work) = scratch.split_at_mut_checked(n).ok_or_else(overflow)?;
    let size = fft::size_float(n);
    let center = (size - 1.0) / 2.0;
    for (i, (v, input)) in data.iter_mut().zip(m).enumerate() {
        *v = *input * phase(signed_index(i, n), size, 1.0);
    }
    fft::transform(data, work, false).ok_or_else(overflow)?;
    let scale = 1.0 / (size * dln.to_f64());
    let mut index = 0.0;
    for (o, v) in out.iter_mut().zip(data.iter()) {
        let u = (index - center) * dln.to_f64();
        let g = T::from_f64(v.re.to_f64() * scale);
        *o = weighted(g, -c.to_f64() * u)?;
        index += 1.0;
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/mellin.rs"]
mod forms;
pub use forms::*;
