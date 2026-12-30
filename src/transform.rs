//! Forward and inverse logarithmic Hankel transforms.

use crate::{Complex, Error, Float, coefficients, fft};

/// Tell how big the work buffer of [`fht`](crate::fht) must be. Call it before you reserve the buffer.
///
/// Return the number of `Complex<T>` scratch items for a transform of length `n`.
///
/// Radix two needs `n + n / 2 + 1` items. Other lengths also need twice the
/// smallest power of two at least `2 n - 1`, for Bluestein convolution.
/// Returns `None` for zero or if the size calculation overflows.
///
/// # How it fits
///
/// Give the buffer to [`fht`](crate::fht), [`ifht`](crate::ifht) or [`spherical_bessel`](crate::spherical_bessel). The `_u` functions need
/// [`fht_u_scratch_len`](crate::fht_u_scratch_len). The Mellin functions need [`mellin_scratch_len`](crate::mellin_scratch_len). Other lengths use the
/// [Bluestein method](https://en.wikipedia.org/wiki/Chirp_Z-transform).
///
/// # Examples
/// ```
/// use ricemath_fftlog::fht_scratch_len;
/// assert_eq!(fht_scratch_len(8), Some(13));
/// assert_eq!(fht_scratch_len(0), None);
/// ```
///
/// # References
///
/// - A definition; see the method page.
/// - Method: `docs/methods/transform.md#fht_scratch_len`.
#[must_use]
pub fn fht_scratch_len(n: usize) -> Option<usize> {
    n.checked_add(n / 2 + 1)?.checked_add(fft::work_len(n)?)
}

/// A named input error.
pub(crate) fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// Internal size or arithmetic failure.
pub(crate) fn overflow() -> Error {
    Error::Overflow {
        function: "fht/ifht",
    }
}

/// Check a slice length.
pub(crate) fn length(name: &'static str, found: usize, expected: usize) -> Result<(), Error> {
    if found < expected {
        Err(Error::Length {
            name,
            expected,
            found,
        })
    } else {
        Ok(())
    }
}

/// Apply bias factors in f64 before rounding to the output type.
pub(crate) fn weighted<T: Float>(value: T, exponent: f64) -> Result<T, Error> {
    let weight = libm::exp(exponent);
    if !weight.is_finite() {
        return Err(invalid("bias", "must give finite weights"));
    }
    let result = T::from_f64(value.to_f64() * weight);
    if !result.is_finite() {
        return Err(overflow());
    }
    Ok(result)
}

/// Shared transform, with parameters in the order mu, dln, offset, bias.
pub(crate) fn run<T: Float>(
    a: &[T],
    parameters: [T; 4],
    shape: [f64; 2],
    out: &mut [T],
    scratch: &mut [Complex<T>],
    inverse: bool,
) -> Result<(), Error> {
    let [mu, dln, offset, bias] = parameters;
    let n = a.len();
    if n == 0 || a.iter().any(|v| !v.is_finite()) {
        return Err(invalid("a", "must be nonempty and contain finite values"));
    }
    length("out", out.len(), n)?;
    let needed = fht_scratch_len(n).ok_or_else(overflow)?;
    length("scratch", scratch.len(), needed)?;
    let scratch = scratch.get_mut(..needed).ok_or_else(overflow)?;
    let (c, rest) = scratch
        .split_at_mut_checked(n / 2 + 1)
        .ok_or_else(overflow)?;
    coefficients(mu, bias, n, dln, offset, c)?;
    if n % 2 == 0 {
        let last = c.last_mut().ok_or_else(overflow)?;
        last.im = T::ZERO;
    }
    if inverse && c.iter().any(|v| v.re == T::ZERO && v.im == T::ZERO) {
        return Err(invalid("offset", "must give nonzero inverse coefficients"));
    }
    let (data, work) = rest.split_at_mut_checked(n).ok_or_else(overflow)?;
    let center = (fft::size_float(n) - 1.0) / 2.0;
    let [tilt, log_scale] = shape;
    let q = bias.to_f64() + tilt;
    let spacing = dln.to_f64();
    let shift = offset.to_f64();
    let mut index = 0.0;
    for (v, input) in data.iter_mut().zip(a) {
        let x = (index - center) * spacing;
        let exponent = if inverse {
            q * (x + shift) - log_scale
        } else {
            -q * x
        };
        *v = Complex::new(weighted(*input, exponent)?, T::ZERO);
        index += 1.0;
    }
    if inverse {
        data.reverse();
    }
    fft::transform(data, work, false).ok_or_else(overflow)?;
    for (j, v) in data.iter_mut().enumerate() {
        let frequency = if j <= n / 2 { j } else { n - j };
        let mut coefficient = *c.get(frequency).ok_or_else(overflow)?;
        if j > n / 2 {
            coefficient.im = -coefficient.im;
        }
        if inverse {
            // Scale before division so that a squared coefficient cannot overflow.
            let amplitude = coefficient.re.hypot(coefficient.im);
            let re = coefficient.re / amplitude;
            let im = coefficient.im / amplitude;
            *v = Complex::new(
                (v.re * re + v.im * im) / amplitude,
                (v.im * re - v.re * im) / amplitude,
            );
        } else {
            *v = *v * coefficient;
        }
    }
    fft::transform(data, work, true).ok_or_else(overflow)?;
    if !inverse {
        data.reverse();
    }
    index = 0.0;
    for v in data.iter_mut() {
        let x = (index - center) * spacing;
        let exponent = if inverse {
            q * x
        } else {
            -q * (x + shift) + log_scale
        };
        v.re = weighted(v.re, exponent)?;
        index += 1.0;
    }
    for (v, result) in out.iter_mut().zip(data) {
        *v = result.re;
    }
    Ok(())
}

/// Compute the Hankel transform of a list of values on a logarithmic grid, for all `k` at once. Use
/// it when you have many samples of a smooth function.
///
/// Uses the `scipy.fft.fht` convention `A(k) = k integral a(r) J_mu(k r) dr`.
/// Grid centers obey `k_c r_c = exp(offset)`; spacing is `dln` for both grids.
/// Bias weights are part of the transform: the input uses `exp(-bias x)`
/// and the output uses `exp(-bias (x + offset))`, where `x = (j-(n-1)/2) dln`.
/// For even `n`, only the real part of the Nyquist coefficient is used.
/// On the 256-point Gaussian fixtures at offset zero, for `0.1 < k < 5`,
/// the maximum absolute errors for orders 0 and 1 are below `1.51e-6` and
/// `3.1e-10` in f64, and below `1.50e-6` and `7.4e-8` in f32.
/// Extra output and scratch items stay unchanged. Errors leave `out` unchanged.
///
/// # How it fits
///
/// Make the grids with [`log_grid`](crate::log_grid) and [`reciprocal_center`](crate::reciprocal_center). Pick the offset with
/// [`low_ringing_offset`](crate::low_ringing_offset). Undo the transform with [`ifht`](crate::ifht). For one `k`, use [`hankel_ogata`](crate::hankel_ogata). For
/// an uncertainty, use [`fht_u`](crate::fht_u). The method is `FFTLog`: a [fast Fourier
/// transform](https://en.wikipedia.org/wiki/Fast_Fourier_transform) on the log grid. The kernel is
/// a [Bessel function](https://en.wikipedia.org/wiki/Bessel_function). See the [Hankel
/// transform](https://en.wikipedia.org/wiki/Hankel_transform).
///
/// # Errors
/// Input `a` must be nonempty and finite. Parameters must satisfy [`coefficients`].
/// [`Error::InvalidInput`] names an invalid argument, including `bias` if a
/// weight is not finite. [`Error::Length`] names `out` or `scratch` if
/// shorter than `a.len()` or [`fht_scratch_len`], respectively.
/// [`Error::Overflow`] reports a size, coefficient, or arithmetic result that
/// does not fit.
///
/// # Examples
/// ```
/// use ricemath_fftlog::{Complex, fht, fht_scratch_len};
/// let mut out = [0.0; 8];
/// let mut scratch = [Complex::ZERO; 13];
/// assert_eq!(fht_scratch_len(8), Some(scratch.len()));
/// fht(&[1.0_f64; 8], 0.0, 0.25, 0.0, 0.0, &mut out, &mut scratch)?;
/// assert!(out.iter().all(|v| (*v - 1.0).abs() < 1e-14));
/// # Ok::<(), ricemath_fftlog::Error>(())
/// ```
///
/// # References
///
/// - The algorithm is described in `talman1978` (Talman 1978); not read.
/// - The algorithm is described in `hamilton2000` (Hamilton 2000); not read.
/// - The constants are published in `scipy-fht` (scipy developers 2026); not read.
/// - See also `wiki-chirp-z` (Wikipedia contributors 2026); not read.
/// - Incomplete: Talman 1978 and Hamilton 2000 not read (read: none); no derivation.
/// - Method: `docs/methods/transform.md#fht`.
pub fn fht<T: Float>(
    a: &[T],
    mu: T,
    dln: T,
    offset: T,
    bias: T,
    out: &mut [T],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    run(a, [mu, dln, offset, bias], [0.0, 0.0], out, scratch, false)
}

/// Undo [`fht`](crate::fht): go from the transformed values back to the original samples. Use the same grid and
/// bias parameters as for [`fht`](crate::fht).
///
/// Reverses the bias weights, divides by the Fourier coefficients, and applies
/// the inverse Fourier normalization. The real Nyquist coefficient is used for
/// even lengths. Extra output and scratch items stay unchanged.
///
/// # How it fits
///
/// It takes the output of [`fht`](crate::fht) and returns its input. [`ifht_u`](crate::ifht_u) adds an uncertainty.
///
/// # Errors
/// The input, parameter, length, and overflow rules are those of [`fht`].
/// A zero coefficient gives [`Error::InvalidInput`] naming `offset`.
/// Errors leave `out` unchanged.
///
/// # Examples
/// ```
/// use ricemath_fftlog::{Complex, fht, ifht};
/// let a = [1.0_f64, 2.0, 3.0];
/// let mut out = [0.0; 3];
/// let mut back = [0.0; 3];
/// let mut scratch = [Complex::ZERO; 21];
/// fht(&a, 0.5, 0.25, 0.0, 0.0, &mut out, &mut scratch)?;
/// ifht(&out, 0.5, 0.25, 0.0, 0.0, &mut back, &mut scratch)?;
/// assert!(back.iter().zip(a).all(|(v, a)| (*v - a).abs() < 1e-12));
/// # Ok::<(), ricemath_fftlog::Error>(())
/// ```
///
/// # References
///
/// - The algorithm is described in `talman1978` (Talman 1978); not read.
/// - The algorithm is described in `hamilton2000` (Hamilton 2000); not read.
/// - Incomplete: Talman 1978 and Hamilton 2000 not read (read: none); no derivation.
/// - Method: `docs/methods/transform.md#ifht`.
pub fn ifht<T: Float>(
    a: &[T],
    mu: T,
    dln: T,
    offset: T,
    bias: T,
    out: &mut [T],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    run(a, [mu, dln, offset, bias], [0.0, 0.0], out, scratch, true)
}

#[rustfmt::skip]
#[path = "generated/transform.rs"]
mod forms;
pub use forms::*;
