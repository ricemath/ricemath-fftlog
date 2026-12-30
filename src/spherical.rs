//! Spherical Bessel transform on a logarithmic grid.

use core::f64::consts::FRAC_PI_2;

use crate::transform::run;
use crate::{Complex, Error, Float};

/// The weight exponent shift and the log of the constant of the relation to `J`.
///
/// From `j_l(x) = sqrt(pi / (2 x)) J_(l+1/2)(x)`: the input carries `r^(-1/2)`
/// and the output carries `k^(-1/2) sqrt(pi / 2)`.
pub(crate) fn shape() -> [f64; 2] {
    [0.5, 0.5 * libm::log(FRAC_PI_2)]
}

/// The order of the Bessel function that the relation uses, `l + 1/2`.
pub(crate) fn order<T: Float>(l: T) -> T {
    T::from_f64(l.to_f64() + 0.5)
}

/// Compute a Hankel-type transform with a spherical kernel on a logarithmic grid. Use it for
/// problems with spherical symmetry in three dimensions.
///
/// `A(k) = k integral a(r) j_l(k r) dr`, the rule of [`crate::fht`] with the kernel
/// `j_l`. The grid is `r_j = exp(x_j)` and `k_j = exp(x_j + offset)`, with
/// `x_j = (j - (n - 1) / 2) dln`. The bias weights are those of [`crate::fht`] for
/// the order `l + 1/2`; the factor `r^(-1/2)` of the relation
/// `j_l(x) = sqrt(pi / (2 x)) J_(l+1/2)(x)` is applied on the input, and
/// `sqrt(pi / 2) k^(-1/2)` on the output.
/// For `a(r) = r^(l+2) exp(-r^2 / 2)` the exact result is
/// `sqrt(pi / 2) k^(l+1) exp(-k^2 / 2)`.
///
/// # How it fits
///
/// It is the spherical sibling of [`fht`](crate::fht). Undo it with [`ispherical_bessel`](crate::ispherical_bessel).
/// [`spherical_bessel_u`](crate::spherical_bessel_u) adds an uncertainty. See [spherical Bessel
/// functions](https://en.wikipedia.org/wiki/Bessel_function).
///
/// # Errors
/// The rules of [`crate::fht`] apply, with `l + 1/2` as the order `mu`.
///
/// # Examples
/// ```
/// use ricemath_fftlog::{Complex, fht_scratch_len, spherical_bessel};
/// let mut out = [0.0; 8];
/// let mut scratch = [Complex::ZERO; 13];
/// assert_eq!(fht_scratch_len(8), Some(scratch.len()));
/// spherical_bessel(&[1.0_f64; 8], 0.0, 0.25, 0.0, 0.0, &mut out, &mut scratch)?;
/// assert!(out.iter().all(|v| v.is_finite()));
/// # Ok::<(), ricemath_fftlog::Error>(())
/// ```
///
/// # References
///
/// - See also `talman1978` (Talman 1978); not read.
/// - Derived in the method page from stated starting equations.
/// - Method: `docs/methods/spherical.md#spherical_bessel`.
pub fn spherical_bessel<T: Float>(
    a: &[T],
    l: T,
    dln: T,
    offset: T,
    bias: T,
    out: &mut [T],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    run(
        a,
        [order(l), dln, offset, bias],
        shape(),
        out,
        scratch,
        false,
    )
}

/// Undo [`spherical_bessel`](crate::spherical_bessel): go from the transformed values back to the samples. Use the same grid
/// and bias as for the forward call.
///
/// # How it fits
///
/// It pairs with [`spherical_bessel`](crate::spherical_bessel), as [`ifht`](crate::ifht) pairs with [`fht`](crate::fht). [`ispherical_bessel_u`](crate::ispherical_bessel_u) adds
/// an uncertainty.
///
/// # Errors
/// The rules of [`crate::ifht`] apply, with `l + 1/2` as the order `mu`.
///
/// # Examples
/// ```
/// use ricemath_fftlog::{Complex, ispherical_bessel, spherical_bessel};
/// let a = [1.0_f64, 2.0, 3.0];
/// let mut out = [0.0; 3];
/// let mut back = [0.0; 3];
/// let mut scratch = [Complex::ZERO; 21];
/// spherical_bessel(&a, 1.0, 0.25, 0.0, 0.0, &mut out, &mut scratch)?;
/// ispherical_bessel(&out, 1.0, 0.25, 0.0, 0.0, &mut back, &mut scratch)?;
/// assert!(back.iter().zip(a).all(|(v, a)| (*v - a).abs() < 1e-12));
/// # Ok::<(), ricemath_fftlog::Error>(())
/// ```
///
/// # References
///
/// - See also `talman1978` (Talman 1978); not read.
/// - Derived in the method page from stated starting equations.
/// - Method: `docs/methods/spherical.md#ispherical_bessel`.
pub fn ispherical_bessel<T: Float>(
    a: &[T],
    l: T,
    dln: T,
    offset: T,
    bias: T,
    out: &mut [T],
    scratch: &mut [Complex<T>],
) -> Result<(), Error> {
    run(
        a,
        [order(l), dln, offset, bias],
        shape(),
        out,
        scratch,
        true,
    )
}

#[rustfmt::skip]
#[path = "generated/spherical.rs"]
mod forms;
pub use forms::*;
