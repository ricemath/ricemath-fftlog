//! Uncertainty of the transforms: exact variances of linear maps.
//!
//! Each sample has an independent standard uncertainty `std_dev`. Each transform is
//! linear, `y = A x`, so `var(y_k) = sum_j (A_kj std_dev_j)^2` exactly. The kernel
//! of the logarithmic transforms depends only on the difference of the grid
//! positions, so the sum is one circular convolution with the squared kernel.

use crate::mellin::{phase, prepare, signed_index};
use crate::transform::{invalid, length, overflow, weighted};
use crate::{
    Complex, Error, Float, coefficients, fft, fht, ifht, ispherical_bessel, mellin,
    spherical_bessel,
};

/// Tell how big the work buffer of the `_u` transforms must be.
///
/// Return the number of `Complex<T>` scratch items of the `_u` transforms for length `n`.
///
/// It is `2 n` plus the work length of the private FFT. It is never less than
/// [`crate::fht_scratch_len`]. Returns `None` for zero or on overflow.
///
/// # How it fits
///
/// Use it with [`fht_u`](crate::fht_u), [`ifht_u`](crate::ifht_u), [`spherical_bessel_u`](crate::spherical_bessel_u) and [`ispherical_bessel_u`](crate::ispherical_bessel_u).
/// [`mellin_u`](crate::mellin_u) takes [`mellin_scratch_len`](crate::mellin_scratch_len).
///
/// # Examples
/// ```
/// use ricemath_fftlog::fht_u_scratch_len;
/// assert_eq!(fht_u_scratch_len(8), Some(16));
/// assert_eq!(fht_u_scratch_len(0), None);
/// ```
///
/// # References
///
/// - A definition; see the method page.
/// - Method: `docs/methods/uncertainty.md#fht_u_scratch_len`.
#[must_use]
pub fn fht_u_scratch_len(n: usize) -> Option<usize> {
    n.checked_mul(2)?.checked_add(fft::work_len(n)?)
}

/// Check `std_dev`: one value for all samples, or one for each; finite and not negative.
fn check_sigma<T: Float>(sigma: &[T], n: usize) -> Result<(), Error> {
    if sigma.len() != 1 && sigma.len() != n {
        return Err(Error::Length {
            name: "std_dev",
            expected: n,
            found: sigma.len(),
        });
    }
    if sigma.iter().any(|s| !s.is_finite() || *s < T::ZERO) {
        return Err(invalid("std_dev", "must be finite and not negative"));
    }
    Ok(())
}

/// The squared uncertainty of sample `i`, as a value of type `T`.
fn square<T: Float>(sigma: &[T], i: usize) -> Result<T, Error> {
    let s = sigma
        .get(i)
        .or_else(|| sigma.first())
        .ok_or_else(overflow)?
        .to_f64();
    Ok(T::from_f64(s * s))
}

/// The square root of a variance that rounding can make slightly negative.
fn deviation<T: Float>(v: T) -> T {
    if v > T::ZERO {
        T::from_f64(libm::sqrt(v.to_f64()))
    } else {
        T::ZERO
    }
}

/// Fill `h` with the transform of the squared circular kernel of the coefficients.
fn squared_kernel<T: Float>(
    h: &mut [Complex<T>],
    work: &mut [Complex<T>],
    [mu, bias, dln, offset]: [T; 4],
    inverse: bool,
) -> Result<(), Error> {
    let n = h.len();
    let half = n / 2 + 1;
    coefficients(
        mu,
        bias,
        n,
        dln,
        offset,
        h.get_mut(..half).ok_or_else(overflow)?,
    )?;
    if n % 2 == 0 {
        h.get_mut(half - 1).ok_or_else(overflow)?.im = T::ZERO;
    }
    if inverse
        && h.get(..half)
            .ok_or_else(overflow)?
            .iter()
            .any(|c| c.re == T::ZERO && c.im == T::ZERO)
    {
        return Err(invalid("offset", "must give nonzero inverse coefficients"));
    }
    for j in half..n {
        let m = *h.get(n - j).ok_or_else(overflow)?;
        *h.get_mut(j).ok_or_else(overflow)? = Complex::new(m.re, -m.im);
    }
    if inverse {
        for c in h.iter_mut() {
            let amplitude = c.re.hypot(c.im);
            *c = Complex::new(
                (c.re / amplitude) / amplitude,
                -(c.im / amplitude) / amplitude,
            );
        }
    }
    fft::transform(h, work, true).ok_or_else(overflow)?;
    for c in h.iter_mut() {
        *c = Complex::new(c.re * c.re, T::ZERO);
    }
    fft::transform(h, work, false).ok_or_else(overflow)?;
    Ok(())
}

/// One circular convolution of the squared kernel with the squared input uncertainty.
fn variance<T: Float>(
    a: &[T],
    sigma: &[T],
    parameters: [T; 4],
    shape: [f64; 2],
    out_std: &mut [T],
    scratch: &mut [Complex<T>],
    inverse: bool,
) -> Result<(), Error> {
    let [mu, dln, offset, bias] = parameters;
    let n = a.len();
    if n == 0 || a.iter().any(|v| !v.is_finite()) {
        return Err(invalid("a", "must be nonempty and contain finite values"));
    }
    check_sigma(sigma, n)?;
    length("out_std", out_std.len(), n)?;
    let needed = fht_u_scratch_len(n).ok_or_else(overflow)?;
    length("scratch", scratch.len(), needed)?;
    let scratch = scratch.get_mut(..needed).ok_or_else(overflow)?;
    let (h, rest) = scratch.split_at_mut_checked(n).ok_or_else(overflow)?;
    let (v, work) = rest.split_at_mut_checked(n).ok_or_else(overflow)?;
    squared_kernel(h, work, [mu, bias, dln, offset], inverse)?;
    let [tilt, log_scale] = shape;
    let q = bias.to_f64() + tilt;
    let size = fft::size_float(n);
    let center = (size - 1.0) / 2.0;
    let spacing = dln.to_f64();
    let shift = offset.to_f64();
    let mut index = 0.0;
    for (j, slot) in v.iter_mut().enumerate() {
        let source = if inverse { n - 1 - j } else { j };
        let position = if inverse { size - 1.0 - index } else { index };
        let x = (position - center) * spacing;
        let exponent = if inverse {
            q * (x + shift) - log_scale
        } else {
            -q * x
        };
        *slot = Complex::new(weighted(square(sigma, source)?, 2.0 * exponent)?, T::ZERO);
        index += 1.0;
    }
    fft::transform(v, work, false).ok_or_else(overflow)?;
    for (s, kernel) in v.iter_mut().zip(h.iter()) {
        *s = *s * *kernel;
    }
    fft::transform(v, work, true).ok_or_else(overflow)?;
    index = 0.0;
    for (k, slot) in out_std.iter_mut().take(n).enumerate() {
        let x = (index - center) * spacing;
        let exponent = if inverse {
            q * x
        } else {
            -q * (x + shift) + log_scale
        };
        let source = if inverse { k } else { n - 1 - k };
        let sum = v.get(source).ok_or_else(overflow)?.re;
        let sum = if sum > T::ZERO { sum } else { T::ZERO };
        *slot = deviation(weighted(sum, 2.0 * exponent)?);
        index += 1.0;
    }
    Ok(())
}

/// Compute [`fht`](crate::fht) and also the standard uncertainty of each output. Use it when your samples have
/// error bars.
///
/// `parameters` is `[mu, dln, offset, bias]`. `std_dev` has one value for all samples,
/// or one for each sample, in the unit of the sample. The errors of the samples are
/// independent. `out` has the same bits as the output of [`fht`]. The result `out_std`
/// is exact: `var(y_k) = sum_j (A_kj std_dev_j)^2`, found with one circular convolution
/// of the squared kernel; a `std_dev` of zeros gives zeros. `scratch` needs
/// [`fht_u_scratch_len`] items. An invalid input leaves `out` and `out_std` unchanged.
///
/// # How it fits
///
/// It adds an uncertainty to [`fht`](crate::fht). The inverse is [`ifht_u`](crate::ifht_u). The spherical versions are
/// [`spherical_bessel_u`](crate::spherical_bessel_u) and [`ispherical_bessel_u`](crate::ispherical_bessel_u). See [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
/// The rules of [`fht`] apply. A `std_dev` that is negative or not finite gives
/// [`Error::InvalidInput`] naming `std_dev`; one of the wrong length gives [`Error::Length`]
/// naming `std_dev`. [`Error::Length`] names `out_std` if shorter than `a`.
///
/// # Examples
/// ```
/// use ricemath_fftlog::{Complex, fht_u, fht_u_scratch_len};
/// let mut out = [0.0; 8];
/// let mut std = [0.0; 8];
/// let mut scratch = [Complex::ZERO; 16];
/// assert_eq!(fht_u_scratch_len(8), Some(scratch.len()));
/// fht_u(&[1.0_f64; 8], &[0.1], [0.0, 0.25, 0.0, 0.0], &mut out, &mut std, &mut scratch)?;
/// assert!(std.iter().all(|v| *v > 0.0));
/// # Ok::<(), ricemath_fftlog::Error>(())
/// ```
///
/// # References
///
/// - See also `wiki-uncertainty` (Wikipedia contributors 2026); not read.
/// - Incomplete: squared-kernel step not derived; depends on fht, a gap.
/// - Method: `docs/methods/uncertainty.md#fht_u`.
pub fn fht_u<T: Float>(
    a: &[T],
    std_dev: &[T],
    parameters: [T; 4],
    out: &mut [T],
    out_std: &mut [T],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    length("out", out.len(), a.len())?;
    variance(a, std_dev, parameters, [0.0, 0.0], out_std, scratch, false)?;
    let [mu, dln, offset, bias] = parameters;
    fht(a, mu, dln, offset, bias, out, scratch)
}

/// Compute [`ifht`](crate::ifht) and also the standard uncertainty of each output.
///
/// The rules are those of [`fht_u`], for the inverse transform.
///
/// # How it fits
///
/// It pairs with [`fht_u`](crate::fht_u), as [`ifht`](crate::ifht) pairs with [`fht`](crate::fht).
///
/// # Errors
/// The rules of [`ifht`] and [`fht_u`] apply.
///
/// # Examples
/// ```
/// use ricemath_fftlog::{Complex, ifht_u};
/// let mut out = [0.0; 4];
/// let mut std = [0.0; 4];
/// let mut scratch = [Complex::ZERO; 8];
/// ifht_u(&[1.0_f64; 4], &[0.1], [0.5, 0.25, 0.0, 0.0], &mut out, &mut std, &mut scratch)?;
/// assert!(std.iter().all(|v| *v > 0.0));
/// # Ok::<(), ricemath_fftlog::Error>(())
/// ```
///
/// # References
///
/// - See also `wiki-uncertainty` (Wikipedia contributors 2026); not read.
/// - Incomplete: squared-kernel step not derived; depends on ifht, a gap.
/// - Method: `docs/methods/uncertainty.md#ifht_u`.
pub fn ifht_u<T: Float>(
    a: &[T],
    std_dev: &[T],
    parameters: [T; 4],
    out: &mut [T],
    out_std: &mut [T],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    length("out", out.len(), a.len())?;
    variance(a, std_dev, parameters, [0.0, 0.0], out_std, scratch, true)?;
    let [mu, dln, offset, bias] = parameters;
    ifht(a, mu, dln, offset, bias, out, scratch)
}

/// Compute [`spherical_bessel`](crate::spherical_bessel) and also the standard uncertainty of each output.
///
/// `parameters` is `[l, dln, offset, bias]`. The rules are those of [`fht_u`].
///
/// # How it fits
///
/// It is the spherical sibling of [`fht_u`](crate::fht_u). The inverse is [`ispherical_bessel_u`](crate::ispherical_bessel_u).
///
/// # Errors
/// The rules of [`spherical_bessel`] and [`fht_u`] apply.
///
/// # Examples
/// ```
/// use ricemath_fftlog::{Complex, spherical_bessel_u};
/// let mut out = [0.0; 4];
/// let mut std = [0.0; 4];
/// let mut scratch = [Complex::ZERO; 8];
/// let p = [1.0_f64, 0.25, 0.0, 0.0];
/// spherical_bessel_u(&[1.0_f64; 4], &[0.1], p, &mut out, &mut std, &mut scratch)?;
/// assert!(std.iter().all(|v| *v > 0.0));
/// # Ok::<(), ricemath_fftlog::Error>(())
/// ```
///
/// # References
///
/// - See also `wiki-uncertainty` (Wikipedia contributors 2026); not read.
/// - Incomplete: squared-kernel step not derived; depends on fht, a gap.
/// - Method: `docs/methods/uncertainty.md#spherical_bessel_u`.
pub fn spherical_bessel_u<T: Float>(
    a: &[T],
    std_dev: &[T],
    parameters: [T; 4],
    out: &mut [T],
    out_std: &mut [T],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    let [l, dln, offset, bias] = parameters;
    let order = crate::spherical::order(l);
    let shape = crate::spherical::shape();
    let p = [order, dln, offset, bias];
    length("out", out.len(), a.len())?;
    variance(a, std_dev, p, shape, out_std, scratch, false)?;
    spherical_bessel(a, l, dln, offset, bias, out, scratch)
}

/// Compute [`ispherical_bessel`](crate::ispherical_bessel) and also the standard uncertainty of each output.
///
/// The rules are those of [`spherical_bessel_u`], for the inverse transform.
///
/// # How it fits
///
/// It pairs with [`spherical_bessel_u`](crate::spherical_bessel_u).
///
/// # Errors
/// The rules of [`ispherical_bessel`] and [`fht_u`] apply.
///
/// # Examples
/// ```
/// use ricemath_fftlog::{Complex, ispherical_bessel_u};
/// let mut out = [0.0; 4];
/// let mut std = [0.0; 4];
/// let mut scratch = [Complex::ZERO; 8];
/// let p = [1.0_f64, 0.25, 0.0, 0.0];
/// ispherical_bessel_u(&[1.0_f64; 4], &[0.1], p, &mut out, &mut std, &mut scratch)?;
/// assert!(std.iter().all(|v| *v > 0.0));
/// # Ok::<(), ricemath_fftlog::Error>(())
/// ```
///
/// # References
///
/// - See also `wiki-uncertainty` (Wikipedia contributors 2026); not read.
/// - Incomplete: squared-kernel step not derived; depends on ifht, a gap.
/// - Method: `docs/methods/uncertainty.md#ispherical_bessel_u`.
pub fn ispherical_bessel_u<T: Float>(
    a: &[T],
    std_dev: &[T],
    parameters: [T; 4],
    out: &mut [T],
    out_std: &mut [T],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    let [l, dln, offset, bias] = parameters;
    let order = crate::spherical::order(l);
    let shape = crate::spherical::shape();
    let p = [order, dln, offset, bias];
    length("out", out.len(), a.len())?;
    variance(a, std_dev, p, shape, out_std, scratch, true)?;
    ispherical_bessel(a, l, dln, offset, bias, out, scratch)
}

/// Compute [`mellin`](crate::mellin) and also the variances of each complex output. Use it when your samples have
/// error bars.
///
/// `out_var[m]` is `[var(Re y), var(Im y), cov(Re y, Im y)]` for `out[m]`. `std_dev` has one
/// value for all samples or one for each; the samples are real and independent. With
/// `phi = t_m u_j`, `var(Re y) = dln^2 sum_j (g_j s_j)^2 cos^2 phi`, and so on; the
/// squares are a transform at twice the frequency, so one FFT gives all outputs. The
/// values `out` have the same bits as [`mellin`]. `scratch` needs
/// [`crate::mellin_scratch_len`] items.
///
/// # How it fits
///
/// It adds an uncertainty to [`mellin`](crate::mellin). Pass its output to [`amplitude_phase_std`](crate::amplitude_phase_std) to get an
/// uncertainty of amplitude and phase.
///
/// # Errors
/// The rules of [`mellin`] apply. A `std_dev` that is negative or not finite gives
/// [`Error::InvalidInput`] naming `std_dev`; one of the wrong length gives [`Error::Length`]
/// naming `std_dev`. [`Error::Length`] names `out_var` if shorter than `a`.
///
/// # Examples
/// ```
/// use ricemath_fftlog::{Complex, mellin_u};
/// let mut out = [Complex::ZERO; 4];
/// let mut var = [[0.0; 3]; 4];
/// let mut scratch = [Complex::ZERO; 4];
/// mellin_u(&[1.0_f64; 4], &[0.1], 0.5, 0.0, &mut out, &mut var, &mut scratch)?;
/// assert!((var[0][0] - 4.0 * 0.01 * 0.25).abs() < 1e-12);
/// # Ok::<(), ricemath_fftlog::Error>(())
/// ```
///
/// # References
///
/// - See also `wiki-uncertainty` (Wikipedia contributors 2026); not read.
/// - Derived in the method page from stated starting equations.
/// - Method: `docs/methods/uncertainty.md#mellin_u`.
pub fn mellin_u<T: Float>(
    a: &[T],
    std_dev: &[T],
    dln: T,
    c: T,
    out: &mut [Complex<T>],
    out_var: &mut [[T; 3]],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    let n = a.len();
    if n == 0 || a.iter().any(|v| !v.is_finite()) {
        return Err(invalid("a", "must be nonempty and contain finite values"));
    }
    check_sigma(std_dev, n)?;
    length("out_var", out_var.len(), n)?;
    mellin(a, dln, c, out, scratch)?;
    let scratch = prepare(n, dln, c, scratch)?;
    let (v, work) = scratch.split_at_mut_checked(n).ok_or_else(overflow)?;
    let size = fft::size_float(n);
    let center = (size - 1.0) / 2.0;
    let mut index = 0.0;
    for (j, slot) in v.iter_mut().enumerate() {
        let u = (index - center) * dln.to_f64();
        let weight = 2.0 * c.to_f64() * u;
        *slot = Complex::new(weighted(square(std_dev, j)?, weight)?, T::ZERO);
        index += 1.0;
    }
    fft::transform(v, work, true).ok_or_else(overflow)?;
    let total = v.first().ok_or_else(overflow)?.re.to_f64() * size;
    let half_square = 0.5 * dln.to_f64() * dln.to_f64();
    for (m, slot) in out_var.iter_mut().take(n).enumerate() {
        let k = (2 * m) % n;
        let raw = *v.get(k).ok_or_else(overflow)?;
        let rotated = raw * phase(2.0 * signed_index(m, n), size, -1.0);
        let (re, im) = (rotated.re.to_f64() * size, rotated.im.to_f64() * size);
        let var_re = (half_square * (total + re)).max(0.0);
        let var_im = (half_square * (total - re)).max(0.0);
        *slot = [
            T::from_f64(var_re),
            T::from_f64(var_im),
            T::from_f64(half_square * im),
        ];
    }
    Ok(())
}

/// Turn the variances of a complex output into the uncertainty of its size (amplitude) and of its
/// angle (phase).
///
/// Inputs are the output `re + i im` and its variances `var_re`, `var_im` and covariance
/// `cov`, to first order. At an output that is zero within its uncertainty, that is
/// `re^2 + im^2 <= var_re + var_im`, the phase has no meaning and the function returns an error.
///
/// # How it fits
///
/// Feed it the `out` and `out_var` items of [`mellin_u`](crate::mellin_u). See [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
/// [`Error::InvalidInput`] names `y` if the output is zero within its uncertainty, or if an
/// input is not finite or a variance is negative.
///
/// # Examples
/// ```
/// use ricemath_fftlog::amplitude_phase_std;
/// let (amplitude, phase) = amplitude_phase_std(3.0_f64, 4.0, 0.01, 0.01, 0.0)?;
/// assert!((amplitude - 0.1).abs() < 1e-12);
/// assert!((phase - 0.02).abs() < 1e-12);
/// assert!(amplitude_phase_std(0.01_f64, 0.0, 0.01, 0.01, 0.0).is_err());
/// # Ok::<(), ricemath_fftlog::Error>(())
/// ```
///
/// # References
///
/// - See also `wiki-uncertainty` (Wikipedia contributors 2026); not read.
/// - Derived in the method page from stated starting equations.
/// - Method: `docs/methods/uncertainty.md#amplitude_phase_std`.
pub fn amplitude_phase_std<T: Float>(
    re: T,
    im: T,
    var_re: T,
    var_im: T,
    cov: T,
) -> Result<(T, T), Error> {
    let [x, y, vr, vi, c] = [re, im, var_re, var_im, cov].map(Float::to_f64);
    if ![x, y, vr, vi, c].iter().all(|v| v.is_finite()) || vr < 0.0 || vi < 0.0 {
        return Err(invalid(
            "y",
            "needs finite values and nonnegative variances",
        ));
    }
    let r2 = x * x + y * y;
    if r2 <= vr + vi {
        return Err(invalid("y", "is zero within its uncertainty"));
    }
    let amplitude = (x * x * vr + y * y * vi + 2.0 * x * y * c) / r2;
    let phase = (y * y * vr + x * x * vi - 2.0 * x * y * c) / (r2 * r2);
    Ok((
        T::from_f64(libm::sqrt(amplitude.max(0.0))),
        T::from_f64(libm::sqrt(phase.max(0.0))),
    ))
}

#[rustfmt::skip]
#[path = "generated/uncertainty.rs"]
mod forms;
pub use forms::*;
