//! Batch calls: one call for a whole table of rows.
//!
//! Each `<name>_batch` function takes one slice for each input and writes into a result slice of
//! the caller. It does not allocate. The plain function is the definition: each result has the
//! same bits as the plain call for that row.

use crate::{Complex, Error, ln_gamma, low_ringing_offset, reciprocal_center};

/// The first row that failed, and the error of the plain function for that row.
pub type RowFault = Option<(usize, Error)>;

fn same_len(name: &'static str, expected: usize, found: usize) -> Result<(), Error> {
    if expected == found {
        Ok(())
    } else {
        Err(Error::Length {
            name,
            expected,
            found,
        })
    }
}

/// Take the first fault; a failed row gets NaN.
fn note(fault: &mut RowFault, index: usize, error: Error) -> f64 {
    if fault.is_none() {
        *fault = Some((index, error));
    }
    f64::NAN
}

/// Compute [`ln_gamma`] for each row `(re[i], im[i])`.
///
/// A row with an invalid input gets NaN in both result slices. The call returns the first such
/// index with the error of [`ln_gamma`].
///
/// # Errors
/// [`Error::Length`] when a slice length differs from `re.len()`; then nothing is written.
///
/// # Examples
/// ```
/// use ricemath_fftlog::batch::ln_gamma_batch;
/// let (mut a, mut b) = ([0.0; 2], [0.0; 2]);
/// let fault = ln_gamma_batch(&[1.0, -1.0], &[0.0, 0.0], &mut a, &mut b)?;
/// assert_eq!(a[0], 0.0);
/// assert!(a[1].is_nan());
/// assert_eq!(fault.map(|f| f.0), Some(1));
/// # Ok::<(), ricemath_fftlog::Error>(())
/// ```
///
/// # References
///
/// - A definition; see the method page.
/// - Method: `docs/methods/batch.md#ln_gamma_batch`.
pub fn ln_gamma_batch(
    re: &[f64],
    im: &[f64],
    out_re: &mut [f64],
    out_im: &mut [f64],
) -> Result<RowFault, Error> {
    same_len("im", re.len(), im.len())?;
    same_len("out_re", re.len(), out_re.len())?;
    same_len("out_im", re.len(), out_im.len())?;
    let mut fault = None;
    for (i, ((r, m), (o_re, o_im))) in re
        .iter()
        .zip(im)
        .zip(out_re.iter_mut().zip(out_im.iter_mut()))
        .enumerate()
    {
        match ln_gamma(Complex::new(*r, *m)) {
            Ok(v) => {
                *o_re = v.re;
                *o_im = v.im;
            }
            Err(e) => {
                *o_re = note(&mut fault, i, e);
                *o_im = f64::NAN;
            }
        }
    }
    Ok(fault)
}

/// Compute [`reciprocal_center`] for each row `(center[i], offset[i])`.
///
/// A row with an invalid input gets NaN. The call returns the first such index with the error of
/// [`reciprocal_center`].
///
/// # Errors
/// [`Error::Length`] when a slice length differs from `center.len()`; then nothing is written.
///
/// # Examples
/// ```
/// use ricemath_fftlog::batch::reciprocal_center_batch;
/// let mut out = [0.0; 2];
/// let fault = reciprocal_center_batch(&[2.0, 0.0], &[0.0, 0.0], &mut out)?;
/// assert_eq!(out[0], 0.5);
/// assert!(out[1].is_nan());
/// assert_eq!(fault.map(|f| f.0), Some(1));
/// # Ok::<(), ricemath_fftlog::Error>(())
/// ```
///
/// # References
///
/// - A definition; see the method page.
/// - Method: `docs/methods/batch.md#reciprocal_center_batch`.
pub fn reciprocal_center_batch(
    center: &[f64],
    offset: &[f64],
    out: &mut [f64],
) -> Result<RowFault, Error> {
    same_len("offset", center.len(), offset.len())?;
    same_len("out", center.len(), out.len())?;
    let mut fault = None;
    for (i, ((c, o), slot)) in center.iter().zip(offset).zip(out.iter_mut()).enumerate() {
        *slot = match reciprocal_center(*c, *o) {
            Ok(v) => v,
            Err(e) => note(&mut fault, i, e),
        };
    }
    Ok(fault)
}

/// Compute [`low_ringing_offset`] for each row `(mu[i], bias[i], dln[i], initial[i])`.
///
/// A row with an invalid input gets NaN. The call returns the first such index with the error of
/// [`low_ringing_offset`].
///
/// # Errors
/// [`Error::Length`] when a slice length differs from `mu.len()`; then nothing is written.
///
/// # Examples
/// ```
/// use ricemath_fftlog::batch::low_ringing_offset_batch;
/// let mut out = [0.0; 1];
/// let fault = low_ringing_offset_batch(&[0.0], &[0.0], &[0.25], &[0.0], &mut out)?;
/// assert!(fault.is_none());
/// assert!(out[0].abs() <= 0.125);
/// # Ok::<(), ricemath_fftlog::Error>(())
/// ```
///
/// # References
///
/// - A definition; see the method page.
/// - Method: `docs/methods/batch.md#low_ringing_offset_batch`.
pub fn low_ringing_offset_batch(
    mu: &[f64],
    bias: &[f64],
    dln: &[f64],
    initial: &[f64],
    out: &mut [f64],
) -> Result<RowFault, Error> {
    let n = mu.len();
    same_len("bias", n, bias.len())?;
    same_len("dln", n, dln.len())?;
    same_len("initial", n, initial.len())?;
    same_len("out", n, out.len())?;
    let mut fault = None;
    for (i, slot) in out.iter_mut().enumerate() {
        let row = (mu.get(i), bias.get(i), dln.get(i), initial.get(i));
        *slot = match row {
            (Some(m), Some(b), Some(d), Some(s)) => match low_ringing_offset(*m, *b, *d, *s) {
                Ok(v) => v,
                Err(e) => note(&mut fault, i, e),
            },
            _ => f64::NAN,
        };
    }
    Ok(fault)
}
