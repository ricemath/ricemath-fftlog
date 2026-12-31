//! The logarithmic grid and its partner grid.

use crate::{Error, Float, fft};
use num_core::measured::{Measured, Uncertain};

/// A named input error.
fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// The grid point at position `x` (in steps from the middle), rounded once to `T`.
fn point<T: Float>(center: f64, step: f64, x: f64) -> Result<T, Error> {
    let v = {
        // Split x * step into a rounded part and its exact error, so that a large
        // exponent does not lose digits.
        let hi = x * step;
        let lo = libm::fma(x, step, -hi);
        T::from_f64(center * libm::exp(hi) * (1.0 + lo))
    };
    if v.is_finite() && v > T::ZERO {
        Ok(v)
    } else {
        Err(Error::Overflow {
            function: "log_grid",
        })
    }
}

/// Make a logarithmic grid: points whose neighbours have a constant ratio. Use it for the input
/// points `r` of a transform.
///
/// Write a logarithmic grid of `out.len()` points around `center`.
///
/// Point `j` is `center * exp((j - (n - 1) / 2) * dln)` with `n = out.len()`.
/// The neighbours have the ratio `exp(dln)`. Each point is computed in `f64`
/// and rounded once to `T`. For an odd `n`, the middle point is `center`.
/// Use the grid as `r` for [`fht`](crate::fht). Its partner grid has the
/// center [`reciprocal_center`].
///
/// # How it fits
///
/// The partner grid has the center from [`reciprocal_center`](crate::reciprocal_center). See [logarithmic
/// scale](https://en.wikipedia.org/wiki/Logarithmic_scale).
///
/// # Errors
/// [`Error::InvalidInput`] names `center` if it is not finite and positive,
/// and `dln` if it is not finite and positive. [`Error::Length`] names `out`
/// if it is empty. [`Error::Overflow`] reports a point that is not finite
/// and positive in `T`. An error leaves `out` unchanged.
///
/// # Examples
/// ```
/// use ricemath_fftlog::log_grid;
/// let mut r = [0.0_f64; 3];
/// log_grid(2.0, 0.5, &mut r)?;
/// assert!((r[1] - 2.0).abs() < 1e-15);
/// assert!((r[2] / r[1] - 0.5_f64.exp()).abs() < 1e-14);
/// # Ok::<(), ricemath_fftlog::Error>(())
/// ```
///
/// # References
///
/// - A definition; see the method page.
/// - Method: `docs/methods/grid.md#log_grid`.
pub fn log_grid<T: Float>(center: T, dln: T, out: &mut [T]) -> Result<(), Error> {
    if !(center.is_finite() && center > T::ZERO) {
        return Err(invalid("center", "must be finite and positive"));
    }
    if !(dln.is_finite() && dln > T::ZERO) {
        return Err(invalid("dln", "must be finite and positive"));
    }
    if out.is_empty() {
        return Err(Error::Length {
            name: "out",
            expected: 1,
            found: 0,
        });
    }
    let center = center.to_f64();
    let step = dln.to_f64();
    let half = (fft::size_float(out.len()) - 1.0) / 2.0;
    // The grid is monotone: when both ends fit, all points fit.
    point::<T>(center, step, -half)?;
    point::<T>(center, step, half)?;
    let mut x = -half;
    for v in out.iter_mut() {
        *v = point(center, step, x)?;
        x += 1.0;
    }
    Ok(())
}

/// Give the center of the partner grid `k` when you know the center of the grid `r`. Use it after
/// [`log_grid`](crate::log_grid).
///
/// Return the center `exp(offset) / center` of the partner grid.
///
/// A grid with the center `center` and the offset `offset` has the partner
/// grid with this center: the product of the two centers is `exp(offset)`.
/// The value is computed in `f64` and rounded once to `T`.
///
/// # How it fits
///
/// The `offset` can come from [`low_ringing_offset`](crate::low_ringing_offset). The result is the `center` of a second call
/// to [`log_grid`](crate::log_grid).
///
/// # Errors
/// [`Error::InvalidInput`] names `center` if it is not finite and positive,
/// and `offset` if it is not finite. [`Error::Overflow`] reports a result
/// that is not finite and positive in `T`.
///
/// # Examples
/// ```
/// use ricemath_fftlog::reciprocal_center;
/// let k = reciprocal_center(2.0_f64, 0.0)?;
/// assert!((k - 0.5).abs() < 1e-15);
/// # Ok::<(), ricemath_fftlog::Error>(())
/// ```
///
/// # References
///
/// - A definition; see the method page.
/// - Method: `docs/methods/grid.md#reciprocal_center`.
pub fn reciprocal_center<T: Float>(center: T, offset: T) -> Result<T, Error> {
    if !(center.is_finite() && center > T::ZERO) {
        return Err(invalid("center", "must be finite and positive"));
    }
    if !offset.is_finite() {
        return Err(invalid("offset", "must be finite"));
    }
    let v = T::from_f64(libm::exp(offset.to_f64()) / center.to_f64());
    if v.is_finite() && v > T::ZERO {
        Ok(v)
    } else {
        Err(Error::Overflow {
            function: "reciprocal_center",
        })
    }
}

/// Return the center of the partner grid with its standard deviation.
///
/// The value is the result of [`reciprocal_center`] for the two input values, bit for bit. The
/// standard deviation is the first-order rule for independent inputs: `v = exp(offset) / center`, so
/// `d v / d offset = v` and `d v / d center = -v / center`.
///
/// # Errors
/// The errors of [`reciprocal_center`], for the values of the inputs.
/// [`Error::Overflow`] means the standard deviation is not finite.
///
/// # Examples
/// ```
/// use num_core::measured::Measured;
/// use ricemath_fftlog::reciprocal_center_u;
/// let k = reciprocal_center_u(Measured::new(2.0, 0.02)?, Measured::exact(0.0))?;
/// assert_eq!(k.value, 0.5);
/// assert!((k.std_dev - 0.005).abs() < 1e-15);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # References
///
/// - Propagation of uncertainty, first order; see the method page.
/// - Method: `docs/methods/grid.md#reciprocal_center`.
pub fn reciprocal_center_u(
    center: Measured<f64>,
    offset: Measured<f64>,
) -> Result<Uncertain<f64>, Error> {
    let value = reciprocal_center(center.value(), offset.value())?;
    let by_center = value / center.value() * center.std_dev();
    let by_offset = value * offset.std_dev();
    let std_dev = libm::hypot(by_center, by_offset);
    if !std_dev.is_finite() {
        return Err(Error::Overflow {
            function: "reciprocal_center_u",
        });
    }
    Ok(Uncertain {
        value,
        std_dev,
        warning: None,
    })
}

#[rustfmt::skip]
#[path = "generated/grid.rs"]
mod forms;
pub use forms::*;
