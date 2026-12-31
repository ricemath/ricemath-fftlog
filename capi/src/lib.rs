//! C interface with caller-owned buffers.
//!
//! # Example
//! ```
//! use ricemath_fftlog_capi::rm_fftlog_fht_scratch_len;
//! let mut n = 0;
//! // SAFETY: n is a live, exclusive output and the optional detail is null.
//! let status = unsafe { rm_fftlog_fht_scratch_len(8, &mut n, core::ptr::null_mut()) };
//! assert_eq!(status, 0);
//! assert!(n > 8);
//! ```

use core::panic::AssertUnwindSafe;
use core::{ptr, slice};
use ricemath_fftlog::{self as math, Complex, Error, Float};
use std::panic::catch_unwind;

#[rustfmt::skip]
mod generated;
pub use generated::*;

/// Fixed-size error text. Each byte array is UTF-8 with a trailing zero.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Detail {
    /// Zero for success; otherwise the status kind.
    pub kind: i32,
    /// Argument or function name, zero terminated.
    pub argument: [u8; 32],
    /// Input rule, zero terminated.
    pub reason: [u8; 80],
}

fn text<const N: usize>(s: &str) -> [u8; N] {
    let mut bytes = [0; N];
    for (dst, src) in bytes.iter_mut().take(N.saturating_sub(1)).zip(s.bytes()) {
        *dst = src;
    }
    bytes
}

fn fault(kind: i32, name: &str, reason: &str) -> Detail {
    Detail {
        kind,
        argument: text(name),
        reason: text(reason),
    }
}

fn error(e: Error) -> Detail {
    match e {
        Error::InvalidInput { name, reason } => fault(1, name, reason),
        Error::Length { name, .. } => fault(2, name, "buffer is too short"),
        Error::Overflow { function } => fault(3, function, "value does not fit"),
        _ => fault(5, "internal", "unexpected Rust error"),
    }
}

#[derive(Clone, Copy)]
struct Region {
    start: usize,
    end: usize,
}

fn region<T>(p: *const T, len: usize, name: &str) -> Result<Region, Detail> {
    if len == 0 {
        return Ok(Region { start: 0, end: 0 });
    }
    if p.is_null() {
        return Err(fault(4, name, "nonempty buffer is null"));
    }
    let start = p.addr();
    if start & (align_of::<T>() - 1) != 0 {
        return Err(fault(1, name, "pointer is not aligned"));
    }
    let bytes = len
        .checked_mul(size_of::<T>())
        .filter(|n| *n <= isize::MAX.unsigned_abs())
        .ok_or_else(|| fault(2, name, "buffer length is not representable"))?;
    let end = start
        .checked_add(bytes)
        .ok_or_else(|| fault(2, name, "buffer range wraps"))?;
    Ok(Region { start, end })
}

fn disjoint(regions: &[Region]) -> Result<(), Detail> {
    for (i, a) in regions.iter().enumerate() {
        for b in regions.iter().skip(i + 1) {
            if a.start < b.end && b.start < a.end {
                return Err(fault(1, "buffers", "buffers must not overlap"));
            }
        }
    }
    Ok(())
}

unsafe fn input<'a, T>(p: *const T, len: usize) -> &'a [T] {
    let p = if len == 0 {
        ptr::NonNull::<T>::dangling().as_ptr()
    } else {
        p
    };
    // SAFETY: the caller guarantees live storage; region checked length and alignment.
    unsafe { slice::from_raw_parts(p, len) }
}

unsafe fn output<'a, T>(p: *mut T, len: usize) -> &'a mut [T] {
    let p = if len == 0 {
        ptr::NonNull::<T>::dangling().as_ptr()
    } else {
        p
    };
    // SAFETY: the caller guarantees exclusive live storage; ranges were checked.
    unsafe { slice::from_raw_parts_mut(p, len) }
}

unsafe fn finish(detail: *mut Detail, f: impl FnOnce() -> Result<(), Detail>) -> i32 {
    if !detail.is_null() && region(detail, 1, "detail").is_err() {
        return 1;
    }
    let result = catch_unwind(AssertUnwindSafe(f))
        .unwrap_or_else(|_| Err(fault(5, "internal", "Rust panic")));
    let value = match result {
        Ok(()) => fault(0, "", ""),
        Err(value) => value,
    };
    if !detail.is_null() {
        // SAFETY: the caller provides exclusive storage for detail; alignment was checked.
        unsafe {
            detail.write(value);
        }
    }
    value.kind
}
/// Compute the complex natural log of gamma.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// After range checks pass, nonempty buffers must be live and initialized.
/// `detail` must be aligned, exclusive, and disjoint from all other storage.
/// It may be null. Overlapping data buffers are rejected. Work may change on error.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_ln_gamma;
/// let mut out: [ricemath_fftlog::Complex<f64>; 64] = [ricemath_fftlog::Complex::ZERO; 64];
/// // SAFETY: all buffers are live, sized, exclusive, and disjoint.
/// let status = unsafe {
///     rm_fftlog_ln_gamma(ricemath_fftlog::Complex::new(1.0, 0.0), out.as_mut_ptr(), core::ptr::null_mut())
/// };
/// assert_eq!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_ln_gamma(
    z: Complex<f64>,
    out: *mut Complex<f64>,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        region(out, 1, "out")?;
        let value = math::ln_gamma(z).map_err(error)?;
        // SAFETY: out is live and exclusive by contract; its range was checked.
        unsafe {
            out.write(value);
        }
        Ok(())
    };
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe { finish(detail, call) }
}

/// Return exp(offset) / center.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// After range checks pass, nonempty buffers must be live and initialized.
/// `detail` must be aligned, exclusive, and disjoint from all other storage.
/// It may be null. Overlapping data buffers are rejected. Work may change on error.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_reciprocal_center;
/// let mut out: [f64; 64] = [0.0; 64];
/// // SAFETY: all buffers are live, sized, exclusive, and disjoint.
/// let status = unsafe {
///     rm_fftlog_reciprocal_center(2.0, 0.0, out.as_mut_ptr(), core::ptr::null_mut())
/// };
/// assert_eq!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_reciprocal_center(
    center: f64,
    offset: f64,
    out: *mut f64,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        region(out, 1, "out")?;
        let value = math::reciprocal_center(center, offset).map_err(error)?;
        // SAFETY: out is live and exclusive by contract; its range was checked.
        unsafe {
            out.write(value);
        }
        Ok(())
    };
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe { finish(detail, call) }
}

/// Return the nearest low-ringing offset.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// After range checks pass, nonempty buffers must be live and initialized.
/// `detail` must be aligned, exclusive, and disjoint from all other storage.
/// It may be null. Overlapping data buffers are rejected. Work may change on error.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_low_ringing_offset;
/// let mut out: [f64; 64] = [0.0; 64];
/// // SAFETY: all buffers are live, sized, exclusive, and disjoint.
/// let status = unsafe {
///     rm_fftlog_low_ringing_offset(0.0, 0.0, 0.25, 0.0, out.as_mut_ptr(), core::ptr::null_mut())
/// };
/// assert_eq!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_low_ringing_offset(
    mu: f64,
    bias: f64,
    dln: f64,
    initial: f64,
    out: *mut f64,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        region(out, 1, "out")?;
        let value = math::low_ringing_offset(mu, bias, dln, initial).map_err(error)?;
        // SAFETY: out is live and exclusive by contract; its range was checked.
        unsafe {
            out.write(value);
        }
        Ok(())
    };
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe { finish(detail, call) }
}

/// Return the required complex work length.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// After range checks pass, nonempty buffers must be live and initialized.
/// `detail` must be aligned, exclusive, and disjoint from all other storage.
/// It may be null. Overlapping data buffers are rejected. Work may change on error.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_fht_scratch_len;
/// let mut out: [usize; 64] = [0; 64];
/// // SAFETY: all buffers are live, sized, exclusive, and disjoint.
/// let status = unsafe {
///     rm_fftlog_fht_scratch_len(8, out.as_mut_ptr(), core::ptr::null_mut())
/// };
/// assert_eq!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_fht_scratch_len(
    n: usize,
    out: *mut usize,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        region(out, 1, "out")?;
        let value =
            math::fht_scratch_len(n).ok_or_else(|| fault(3, "n", "scratch size does not fit"))?;
        // SAFETY: out is live and exclusive by contract; its range was checked.
        unsafe {
            out.write(value);
        }
        Ok(())
    };
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe { finish(detail, call) }
}

/// Construct a complex number.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// After range checks pass, nonempty buffers must be live and initialized.
/// `detail` must be aligned, exclusive, and disjoint from all other storage.
/// It may be null. Overlapping data buffers are rejected. Work may change on error.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_new;
/// let mut out: [ricemath_fftlog::Complex<f64>; 64] = [ricemath_fftlog::Complex::ZERO; 64];
/// // SAFETY: all buffers are live, sized, exclusive, and disjoint.
/// let status = unsafe {
///     rm_fftlog_new(1.0, 0.0, out.as_mut_ptr(), core::ptr::null_mut())
/// };
/// assert_eq!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_new(
    re: f64,
    im: f64,
    out: *mut Complex<f64>,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        region(out, 1, "out")?;
        let value = Complex::new(re, im);
        // SAFETY: out is live and exclusive by contract; its range was checked.
        unsafe {
            out.write(value);
        }
        Ok(())
    };
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe { finish(detail, call) }
}

/// Apply the `Float::from_f64` rule, including IEEE nonfinite results.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// After range checks pass, nonempty buffers must be live and initialized.
/// `detail` must be aligned, exclusive, and disjoint from all other storage.
/// It may be null. Overlapping data buffers are rejected. Work may change on error.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_from_f64;
/// let mut out: [f64; 64] = [0.0; 64];
/// // SAFETY: all buffers are live, sized, exclusive, and disjoint.
/// let status = unsafe {
///     rm_fftlog_from_f64(1.0, out.as_mut_ptr(), core::ptr::null_mut())
/// };
/// assert_eq!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_from_f64(v: f64, out: *mut f64, detail: *mut Detail) -> i32 {
    let call = || {
        region(out, 1, "out")?;
        let value = <f64 as Float>::from_f64(v);
        // SAFETY: out is live and exclusive by contract; its range was checked.
        unsafe {
            out.write(value);
        }
        Ok(())
    };
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe { finish(detail, call) }
}

/// Apply the `Float::to_f64` rule, including IEEE nonfinite results.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// After range checks pass, nonempty buffers must be live and initialized.
/// `detail` must be aligned, exclusive, and disjoint from all other storage.
/// It may be null. Overlapping data buffers are rejected. Work may change on error.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_to_f64;
/// let mut out: [f64; 64] = [0.0; 64];
/// // SAFETY: all buffers are live, sized, exclusive, and disjoint.
/// let status = unsafe {
///     rm_fftlog_to_f64(1.0, out.as_mut_ptr(), core::ptr::null_mut())
/// };
/// assert_eq!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_to_f64(v: f64, out: *mut f64, detail: *mut Detail) -> i32 {
    let call = || {
        region(out, 1, "out")?;
        let value = Float::to_f64(v);
        // SAFETY: out is live and exclusive by contract; its range was checked.
        unsafe {
            out.write(value);
        }
        Ok(())
    };
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe { finish(detail, call) }
}

/// Apply the `Float::is_finite` rule, including IEEE nonfinite results.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// After range checks pass, nonempty buffers must be live and initialized.
/// `detail` must be aligned, exclusive, and disjoint from all other storage.
/// It may be null. Overlapping data buffers are rejected. Work may change on error.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_is_finite;
/// let mut out: [i32; 64] = [0; 64];
/// // SAFETY: all buffers are live, sized, exclusive, and disjoint.
/// let status = unsafe {
///     rm_fftlog_is_finite(1.0, out.as_mut_ptr(), core::ptr::null_mut())
/// };
/// assert_eq!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_is_finite(v: f64, out: *mut i32, detail: *mut Detail) -> i32 {
    let call = || {
        region(out, 1, "out")?;
        let value = i32::from(Float::is_finite(v));
        // SAFETY: out is live and exclusive by contract; its range was checked.
        unsafe {
            out.write(value);
        }
        Ok(())
    };
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe { finish(detail, call) }
}

/// Apply the `Float::ln` rule, including IEEE nonfinite results.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// After range checks pass, nonempty buffers must be live and initialized.
/// `detail` must be aligned, exclusive, and disjoint from all other storage.
/// It may be null. Overlapping data buffers are rejected. Work may change on error.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_ln;
/// let mut out: [f64; 64] = [0.0; 64];
/// // SAFETY: all buffers are live, sized, exclusive, and disjoint.
/// let status = unsafe {
///     rm_fftlog_ln(1.0, out.as_mut_ptr(), core::ptr::null_mut())
/// };
/// assert_eq!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_ln(v: f64, out: *mut f64, detail: *mut Detail) -> i32 {
    let call = || {
        region(out, 1, "out")?;
        let value = Float::ln(v);
        // SAFETY: out is live and exclusive by contract; its range was checked.
        unsafe {
            out.write(value);
        }
        Ok(())
    };
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe { finish(detail, call) }
}

/// Apply the `Float::atan2` rule, including IEEE nonfinite results.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// After range checks pass, nonempty buffers must be live and initialized.
/// `detail` must be aligned, exclusive, and disjoint from all other storage.
/// It may be null. Overlapping data buffers are rejected. Work may change on error.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_atan2;
/// let mut out: [f64; 64] = [0.0; 64];
/// // SAFETY: all buffers are live, sized, exclusive, and disjoint.
/// let status = unsafe {
///     rm_fftlog_atan2(1.0, 1.0, out.as_mut_ptr(), core::ptr::null_mut())
/// };
/// assert_eq!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_atan2(
    v: f64,
    x: f64,
    out: *mut f64,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        region(out, 1, "out")?;
        let value = Float::atan2(v, x);
        // SAFETY: out is live and exclusive by contract; its range was checked.
        unsafe {
            out.write(value);
        }
        Ok(())
    };
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe { finish(detail, call) }
}

/// Apply the `Float::hypot` rule, including IEEE nonfinite results.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// After range checks pass, nonempty buffers must be live and initialized.
/// `detail` must be aligned, exclusive, and disjoint from all other storage.
/// It may be null. Overlapping data buffers are rejected. Work may change on error.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_hypot;
/// let mut out: [f64; 64] = [0.0; 64];
/// // SAFETY: all buffers are live, sized, exclusive, and disjoint.
/// let status = unsafe {
///     rm_fftlog_hypot(1.0, 1.0, out.as_mut_ptr(), core::ptr::null_mut())
/// };
/// assert_eq!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_hypot(
    v: f64,
    y: f64,
    out: *mut f64,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        region(out, 1, "out")?;
        let value = Float::hypot(v, y);
        // SAFETY: out is live and exclusive by contract; its range was checked.
        unsafe {
            out.write(value);
        }
        Ok(())
    };
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe { finish(detail, call) }
}

/// Write center * exp((j - (n - 1) / 2) * dln).
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// After range checks pass, nonempty buffers must be live and initialized.
/// `detail` must be aligned, exclusive, and disjoint from all other storage.
/// It may be null. Overlapping data buffers are rejected. Work may change on error.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_log_grid;
/// let mut out: [f64; 64] = [0.0; 64];
/// // SAFETY: all buffers are live, sized, exclusive, and disjoint.
/// let status = unsafe {
///     rm_fftlog_log_grid(2.0, 0.25, out.as_mut_ptr(), 8, core::ptr::null_mut())
/// };
/// assert_eq!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_log_grid(
    center: f64,
    dln: f64,
    out: *mut f64,
    out_len: usize,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        region(out, out_len, "out")?;
        // SAFETY: out is live and exclusive by contract; its range was checked.
        let out = unsafe { output(out, out_len) };
        math::log_grid(center, dln, out).map_err(error)
    };
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe { finish(detail, call) }
}

/// Write n / 2 + 1 coefficients. Work needs at least that many complex items.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// After range checks pass, nonempty buffers must be live and initialized.
/// `detail` must be aligned, exclusive, and disjoint from all other storage.
/// It may be null. Overlapping data buffers are rejected. Work may change on error.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_coefficients;
/// let mut out: [ricemath_fftlog::Complex<f64>; 64] = [ricemath_fftlog::Complex::ZERO; 64];
/// let mut work: [ricemath_fftlog::Complex<f64>; 64] = [ricemath_fftlog::Complex::ZERO; 64];
/// // SAFETY: all buffers are live, sized, exclusive, and disjoint.
/// let status = unsafe {
///     rm_fftlog_coefficients(0.0, 0.0, 8, 0.25, 0.0, out.as_mut_ptr(), 8, work.as_mut_ptr(), 64, core::ptr::null_mut())
/// };
/// assert_eq!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_coefficients(
    mu: f64,
    bias: f64,
    n: usize,
    dln: f64,
    offset: f64,
    out: *mut Complex<f64>,
    out_len: usize,
    work: *mut Complex<f64>,
    work_len: usize,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        disjoint(&[
            region(out, out_len, "out")?,
            region(work, work_len, "work")?,
        ])?;
        let needed = n / 2 + 1;
        if out_len < needed {
            return Err(fault(2, "out", "buffer is too short"));
        }
        if work_len < needed {
            return Err(fault(2, "work", "buffer is too short"));
        }
        // SAFETY: work is live, exclusive, and disjoint from out; its range was checked.
        let work = unsafe { output(work, work_len) };
        math::coefficients(mu, bias, n, dln, offset, work).map_err(error)?;
        // SAFETY: out is live, exclusive, and disjoint from work; its range was checked.
        let out = unsafe { output(out, out_len) };
        for (dst, src) in out.iter_mut().zip(work.iter()).take(needed) {
            *dst = *src;
        }
        Ok(())
    };
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe { finish(detail, call) }
}

/// Compute the forward logarithmic Hankel transform.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// After range checks pass, nonempty buffers must be live and initialized.
/// `detail` must be aligned, exclusive, and disjoint from all other storage.
/// It may be null. Overlapping data buffers are rejected. Work may change on error.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_fht;
/// let a = [1.0_f64; 8];
/// let mut out: [f64; 64] = [0.0; 64];
/// let mut scratch: [ricemath_fftlog::Complex<f64>; 64] = [ricemath_fftlog::Complex::ZERO; 64];
/// // SAFETY: all buffers are live, sized, exclusive, and disjoint.
/// let status = unsafe {
///     rm_fftlog_fht(a.as_ptr(), 8, 0.0, 0.25, 0.0, 0.0, out.as_mut_ptr(), 8, scratch.as_mut_ptr(), 64, core::ptr::null_mut())
/// };
/// assert_eq!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_fht(
    a: *const f64,
    a_len: usize,
    mu: f64,
    dln: f64,
    offset: f64,
    bias: f64,
    out: *mut f64,
    out_len: usize,
    scratch: *mut Complex<f64>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        disjoint(&[
            region(a, a_len, "a")?,
            region(out, out_len, "out")?,
            region(scratch, scratch_len, "scratch")?,
        ])?;
        // SAFETY: a is live and disjoint from mutable buffers; its range was checked.
        let a = unsafe { input(a, a_len) };
        // SAFETY: out is live, exclusive, and disjoint; its range was checked.
        let out = unsafe { output(out, out_len) };
        // SAFETY: scratch is live, exclusive, and disjoint; its range was checked.
        let scratch = unsafe { output(scratch, scratch_len) };
        math::fht(a, mu, dln, offset, bias, out, scratch).map_err(error)
    };
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe { finish(detail, call) }
}

/// Compute the inverse logarithmic Hankel transform.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// After range checks pass, nonempty buffers must be live and initialized.
/// `detail` must be aligned, exclusive, and disjoint from all other storage.
/// It may be null. Overlapping data buffers are rejected. Work may change on error.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_ifht;
/// let a = [1.0_f64; 8];
/// let mut out: [f64; 64] = [0.0; 64];
/// let mut scratch: [ricemath_fftlog::Complex<f64>; 64] = [ricemath_fftlog::Complex::ZERO; 64];
/// // SAFETY: all buffers are live, sized, exclusive, and disjoint.
/// let status = unsafe {
///     rm_fftlog_ifht(a.as_ptr(), 8, 0.0, 0.25, 0.0, 0.0, out.as_mut_ptr(), 8, scratch.as_mut_ptr(), 64, core::ptr::null_mut())
/// };
/// assert_eq!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_ifht(
    a: *const f64,
    a_len: usize,
    mu: f64,
    dln: f64,
    offset: f64,
    bias: f64,
    out: *mut f64,
    out_len: usize,
    scratch: *mut Complex<f64>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        disjoint(&[
            region(a, a_len, "a")?,
            region(out, out_len, "out")?,
            region(scratch, scratch_len, "scratch")?,
        ])?;
        // SAFETY: a is live and disjoint from mutable buffers; its range was checked.
        let a = unsafe { input(a, a_len) };
        // SAFETY: out is live, exclusive, and disjoint; its range was checked.
        let out = unsafe { output(out, out_len) };
        // SAFETY: scratch is live, exclusive, and disjoint; its range was checked.
        let scratch = unsafe { output(scratch, scratch_len) };
        math::ifht(a, mu, dln, offset, bias, out, scratch).map_err(error)
    };
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe { finish(detail, call) }
}

/// Compute the complex natural log of gamma.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// After range checks pass, nonempty buffers must be live and initialized.
/// `detail` must be aligned, exclusive, and disjoint from all other storage.
/// It may be null. Overlapping data buffers are rejected. Work may change on error.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_ln_gamma_f32;
/// let mut out: [ricemath_fftlog::Complex<f32>; 64] = [ricemath_fftlog::Complex::ZERO; 64];
/// // SAFETY: all buffers are live, sized, exclusive, and disjoint.
/// let status = unsafe {
///     rm_fftlog_ln_gamma_f32(ricemath_fftlog::Complex::new(1.0, 0.0), out.as_mut_ptr(), core::ptr::null_mut())
/// };
/// assert_eq!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_ln_gamma_f32(
    z: Complex<f32>,
    out: *mut Complex<f32>,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        region(out, 1, "out")?;
        let value = math::ln_gamma(z).map_err(error)?;
        // SAFETY: out is live and exclusive by contract; its range was checked.
        unsafe {
            out.write(value);
        }
        Ok(())
    };
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe { finish(detail, call) }
}

/// Return exp(offset) / center.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// After range checks pass, nonempty buffers must be live and initialized.
/// `detail` must be aligned, exclusive, and disjoint from all other storage.
/// It may be null. Overlapping data buffers are rejected. Work may change on error.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_reciprocal_center_f32;
/// let mut out: [f32; 64] = [0.0; 64];
/// // SAFETY: all buffers are live, sized, exclusive, and disjoint.
/// let status = unsafe {
///     rm_fftlog_reciprocal_center_f32(2.0, 0.0, out.as_mut_ptr(), core::ptr::null_mut())
/// };
/// assert_eq!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_reciprocal_center_f32(
    center: f32,
    offset: f32,
    out: *mut f32,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        region(out, 1, "out")?;
        let value = math::reciprocal_center(center, offset).map_err(error)?;
        // SAFETY: out is live and exclusive by contract; its range was checked.
        unsafe {
            out.write(value);
        }
        Ok(())
    };
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe { finish(detail, call) }
}

/// Return the nearest low-ringing offset.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// After range checks pass, nonempty buffers must be live and initialized.
/// `detail` must be aligned, exclusive, and disjoint from all other storage.
/// It may be null. Overlapping data buffers are rejected. Work may change on error.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_low_ringing_offset_f32;
/// let mut out: [f32; 64] = [0.0; 64];
/// // SAFETY: all buffers are live, sized, exclusive, and disjoint.
/// let status = unsafe {
///     rm_fftlog_low_ringing_offset_f32(0.0, 0.0, 0.25, 0.0, out.as_mut_ptr(), core::ptr::null_mut())
/// };
/// assert_eq!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_low_ringing_offset_f32(
    mu: f32,
    bias: f32,
    dln: f32,
    initial: f32,
    out: *mut f32,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        region(out, 1, "out")?;
        let value = math::low_ringing_offset(mu, bias, dln, initial).map_err(error)?;
        // SAFETY: out is live and exclusive by contract; its range was checked.
        unsafe {
            out.write(value);
        }
        Ok(())
    };
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe { finish(detail, call) }
}

/// Return the required complex work length.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// After range checks pass, nonempty buffers must be live and initialized.
/// `detail` must be aligned, exclusive, and disjoint from all other storage.
/// It may be null. Overlapping data buffers are rejected. Work may change on error.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_fht_scratch_len_f32;
/// let mut out: [usize; 64] = [0; 64];
/// // SAFETY: all buffers are live, sized, exclusive, and disjoint.
/// let status = unsafe {
///     rm_fftlog_fht_scratch_len_f32(8, out.as_mut_ptr(), core::ptr::null_mut())
/// };
/// assert_eq!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_fht_scratch_len_f32(
    n: usize,
    out: *mut usize,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        region(out, 1, "out")?;
        let value =
            math::fht_scratch_len(n).ok_or_else(|| fault(3, "n", "scratch size does not fit"))?;
        // SAFETY: out is live and exclusive by contract; its range was checked.
        unsafe {
            out.write(value);
        }
        Ok(())
    };
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe { finish(detail, call) }
}

/// Construct a complex number.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// After range checks pass, nonempty buffers must be live and initialized.
/// `detail` must be aligned, exclusive, and disjoint from all other storage.
/// It may be null. Overlapping data buffers are rejected. Work may change on error.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_new_f32;
/// let mut out: [ricemath_fftlog::Complex<f32>; 64] = [ricemath_fftlog::Complex::ZERO; 64];
/// // SAFETY: all buffers are live, sized, exclusive, and disjoint.
/// let status = unsafe {
///     rm_fftlog_new_f32(1.0, 0.0, out.as_mut_ptr(), core::ptr::null_mut())
/// };
/// assert_eq!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_new_f32(
    re: f32,
    im: f32,
    out: *mut Complex<f32>,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        region(out, 1, "out")?;
        let value = Complex::new(re, im);
        // SAFETY: out is live and exclusive by contract; its range was checked.
        unsafe {
            out.write(value);
        }
        Ok(())
    };
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe { finish(detail, call) }
}

/// Apply the `Float::from_f64` rule, including IEEE nonfinite results.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// After range checks pass, nonempty buffers must be live and initialized.
/// `detail` must be aligned, exclusive, and disjoint from all other storage.
/// It may be null. Overlapping data buffers are rejected. Work may change on error.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_from_f64_f32;
/// let mut out: [f32; 64] = [0.0; 64];
/// // SAFETY: all buffers are live, sized, exclusive, and disjoint.
/// let status = unsafe {
///     rm_fftlog_from_f64_f32(1.0, out.as_mut_ptr(), core::ptr::null_mut())
/// };
/// assert_eq!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_from_f64_f32(v: f64, out: *mut f32, detail: *mut Detail) -> i32 {
    let call = || {
        region(out, 1, "out")?;
        let value = <f32 as Float>::from_f64(v);
        // SAFETY: out is live and exclusive by contract; its range was checked.
        unsafe {
            out.write(value);
        }
        Ok(())
    };
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe { finish(detail, call) }
}

/// Apply the `Float::to_f64` rule, including IEEE nonfinite results.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// After range checks pass, nonempty buffers must be live and initialized.
/// `detail` must be aligned, exclusive, and disjoint from all other storage.
/// It may be null. Overlapping data buffers are rejected. Work may change on error.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_to_f64_f32;
/// let mut out: [f64; 64] = [0.0; 64];
/// // SAFETY: all buffers are live, sized, exclusive, and disjoint.
/// let status = unsafe {
///     rm_fftlog_to_f64_f32(1.0, out.as_mut_ptr(), core::ptr::null_mut())
/// };
/// assert_eq!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_to_f64_f32(v: f32, out: *mut f64, detail: *mut Detail) -> i32 {
    let call = || {
        region(out, 1, "out")?;
        let value = Float::to_f64(v);
        // SAFETY: out is live and exclusive by contract; its range was checked.
        unsafe {
            out.write(value);
        }
        Ok(())
    };
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe { finish(detail, call) }
}

/// Apply the `Float::is_finite` rule, including IEEE nonfinite results.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// After range checks pass, nonempty buffers must be live and initialized.
/// `detail` must be aligned, exclusive, and disjoint from all other storage.
/// It may be null. Overlapping data buffers are rejected. Work may change on error.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_is_finite_f32;
/// let mut out: [i32; 64] = [0; 64];
/// // SAFETY: all buffers are live, sized, exclusive, and disjoint.
/// let status = unsafe {
///     rm_fftlog_is_finite_f32(1.0, out.as_mut_ptr(), core::ptr::null_mut())
/// };
/// assert_eq!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_is_finite_f32(
    v: f32,
    out: *mut i32,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        region(out, 1, "out")?;
        let value = i32::from(Float::is_finite(v));
        // SAFETY: out is live and exclusive by contract; its range was checked.
        unsafe {
            out.write(value);
        }
        Ok(())
    };
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe { finish(detail, call) }
}

/// Apply the `Float::ln` rule, including IEEE nonfinite results.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// After range checks pass, nonempty buffers must be live and initialized.
/// `detail` must be aligned, exclusive, and disjoint from all other storage.
/// It may be null. Overlapping data buffers are rejected. Work may change on error.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_ln_f32;
/// let mut out: [f32; 64] = [0.0; 64];
/// // SAFETY: all buffers are live, sized, exclusive, and disjoint.
/// let status = unsafe {
///     rm_fftlog_ln_f32(1.0, out.as_mut_ptr(), core::ptr::null_mut())
/// };
/// assert_eq!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_ln_f32(v: f32, out: *mut f32, detail: *mut Detail) -> i32 {
    let call = || {
        region(out, 1, "out")?;
        let value = Float::ln(v);
        // SAFETY: out is live and exclusive by contract; its range was checked.
        unsafe {
            out.write(value);
        }
        Ok(())
    };
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe { finish(detail, call) }
}

/// Apply the `Float::atan2` rule, including IEEE nonfinite results.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// After range checks pass, nonempty buffers must be live and initialized.
/// `detail` must be aligned, exclusive, and disjoint from all other storage.
/// It may be null. Overlapping data buffers are rejected. Work may change on error.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_atan2_f32;
/// let mut out: [f32; 64] = [0.0; 64];
/// // SAFETY: all buffers are live, sized, exclusive, and disjoint.
/// let status = unsafe {
///     rm_fftlog_atan2_f32(1.0, 1.0, out.as_mut_ptr(), core::ptr::null_mut())
/// };
/// assert_eq!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_atan2_f32(
    v: f32,
    x: f32,
    out: *mut f32,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        region(out, 1, "out")?;
        let value = Float::atan2(v, x);
        // SAFETY: out is live and exclusive by contract; its range was checked.
        unsafe {
            out.write(value);
        }
        Ok(())
    };
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe { finish(detail, call) }
}

/// Apply the `Float::hypot` rule, including IEEE nonfinite results.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// After range checks pass, nonempty buffers must be live and initialized.
/// `detail` must be aligned, exclusive, and disjoint from all other storage.
/// It may be null. Overlapping data buffers are rejected. Work may change on error.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_hypot_f32;
/// let mut out: [f32; 64] = [0.0; 64];
/// // SAFETY: all buffers are live, sized, exclusive, and disjoint.
/// let status = unsafe {
///     rm_fftlog_hypot_f32(1.0, 1.0, out.as_mut_ptr(), core::ptr::null_mut())
/// };
/// assert_eq!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_hypot_f32(
    v: f32,
    y: f32,
    out: *mut f32,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        region(out, 1, "out")?;
        let value = Float::hypot(v, y);
        // SAFETY: out is live and exclusive by contract; its range was checked.
        unsafe {
            out.write(value);
        }
        Ok(())
    };
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe { finish(detail, call) }
}

/// Write center * exp((j - (n - 1) / 2) * dln).
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// After range checks pass, nonempty buffers must be live and initialized.
/// `detail` must be aligned, exclusive, and disjoint from all other storage.
/// It may be null. Overlapping data buffers are rejected. Work may change on error.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_log_grid_f32;
/// let mut out: [f32; 64] = [0.0; 64];
/// // SAFETY: all buffers are live, sized, exclusive, and disjoint.
/// let status = unsafe {
///     rm_fftlog_log_grid_f32(2.0, 0.25, out.as_mut_ptr(), 8, core::ptr::null_mut())
/// };
/// assert_eq!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_log_grid_f32(
    center: f32,
    dln: f32,
    out: *mut f32,
    out_len: usize,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        region(out, out_len, "out")?;
        // SAFETY: out is live and exclusive by contract; its range was checked.
        let out = unsafe { output(out, out_len) };
        math::log_grid(center, dln, out).map_err(error)
    };
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe { finish(detail, call) }
}

/// Write n / 2 + 1 coefficients. Work needs at least that many complex items.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// After range checks pass, nonempty buffers must be live and initialized.
/// `detail` must be aligned, exclusive, and disjoint from all other storage.
/// It may be null. Overlapping data buffers are rejected. Work may change on error.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_coefficients_f32;
/// let mut out: [ricemath_fftlog::Complex<f32>; 64] = [ricemath_fftlog::Complex::ZERO; 64];
/// let mut work: [ricemath_fftlog::Complex<f32>; 64] = [ricemath_fftlog::Complex::ZERO; 64];
/// // SAFETY: all buffers are live, sized, exclusive, and disjoint.
/// let status = unsafe {
///     rm_fftlog_coefficients_f32(0.0, 0.0, 8, 0.25, 0.0, out.as_mut_ptr(), 8, work.as_mut_ptr(), 64, core::ptr::null_mut())
/// };
/// assert_eq!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_coefficients_f32(
    mu: f32,
    bias: f32,
    n: usize,
    dln: f32,
    offset: f32,
    out: *mut Complex<f32>,
    out_len: usize,
    work: *mut Complex<f32>,
    work_len: usize,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        disjoint(&[
            region(out, out_len, "out")?,
            region(work, work_len, "work")?,
        ])?;
        let needed = n / 2 + 1;
        if out_len < needed {
            return Err(fault(2, "out", "buffer is too short"));
        }
        if work_len < needed {
            return Err(fault(2, "work", "buffer is too short"));
        }
        // SAFETY: work is live, exclusive, and disjoint from out; its range was checked.
        let work = unsafe { output(work, work_len) };
        math::coefficients(mu, bias, n, dln, offset, work).map_err(error)?;
        // SAFETY: out is live, exclusive, and disjoint from work; its range was checked.
        let out = unsafe { output(out, out_len) };
        for (dst, src) in out.iter_mut().zip(work.iter()).take(needed) {
            *dst = *src;
        }
        Ok(())
    };
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe { finish(detail, call) }
}

/// Compute the forward logarithmic Hankel transform.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// After range checks pass, nonempty buffers must be live and initialized.
/// `detail` must be aligned, exclusive, and disjoint from all other storage.
/// It may be null. Overlapping data buffers are rejected. Work may change on error.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_fht_f32;
/// let a = [1.0_f32; 8];
/// let mut out: [f32; 64] = [0.0; 64];
/// let mut scratch: [ricemath_fftlog::Complex<f32>; 64] = [ricemath_fftlog::Complex::ZERO; 64];
/// // SAFETY: all buffers are live, sized, exclusive, and disjoint.
/// let status = unsafe {
///     rm_fftlog_fht_f32(a.as_ptr(), 8, 0.0, 0.25, 0.0, 0.0, out.as_mut_ptr(), 8, scratch.as_mut_ptr(), 64, core::ptr::null_mut())
/// };
/// assert_eq!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_fht_f32(
    a: *const f32,
    a_len: usize,
    mu: f32,
    dln: f32,
    offset: f32,
    bias: f32,
    out: *mut f32,
    out_len: usize,
    scratch: *mut Complex<f32>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        disjoint(&[
            region(a, a_len, "a")?,
            region(out, out_len, "out")?,
            region(scratch, scratch_len, "scratch")?,
        ])?;
        // SAFETY: a is live and disjoint from mutable buffers; its range was checked.
        let a = unsafe { input(a, a_len) };
        // SAFETY: out is live, exclusive, and disjoint; its range was checked.
        let out = unsafe { output(out, out_len) };
        // SAFETY: scratch is live, exclusive, and disjoint; its range was checked.
        let scratch = unsafe { output(scratch, scratch_len) };
        math::fht(a, mu, dln, offset, bias, out, scratch).map_err(error)
    };
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe { finish(detail, call) }
}

/// Compute the inverse logarithmic Hankel transform.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// After range checks pass, nonempty buffers must be live and initialized.
/// `detail` must be aligned, exclusive, and disjoint from all other storage.
/// It may be null. Overlapping data buffers are rejected. Work may change on error.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_ifht_f32;
/// let a = [1.0_f32; 8];
/// let mut out: [f32; 64] = [0.0; 64];
/// let mut scratch: [ricemath_fftlog::Complex<f32>; 64] = [ricemath_fftlog::Complex::ZERO; 64];
/// // SAFETY: all buffers are live, sized, exclusive, and disjoint.
/// let status = unsafe {
///     rm_fftlog_ifht_f32(a.as_ptr(), 8, 0.0, 0.25, 0.0, 0.0, out.as_mut_ptr(), 8, scratch.as_mut_ptr(), 64, core::ptr::null_mut())
/// };
/// assert_eq!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_ifht_f32(
    a: *const f32,
    a_len: usize,
    mu: f32,
    dln: f32,
    offset: f32,
    bias: f32,
    out: *mut f32,
    out_len: usize,
    scratch: *mut Complex<f32>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        disjoint(&[
            region(a, a_len, "a")?,
            region(out, out_len, "out")?,
            region(scratch, scratch_len, "scratch")?,
        ])?;
        // SAFETY: a is live and disjoint from mutable buffers; its range was checked.
        let a = unsafe { input(a, a_len) };
        // SAFETY: out is live, exclusive, and disjoint; its range was checked.
        let out = unsafe { output(out, out_len) };
        // SAFETY: scratch is live, exclusive, and disjoint; its range was checked.
        let scratch = unsafe { output(scratch, scratch_len) };
        math::ifht(a, mu, dln, offset, bias, out, scratch).map_err(error)
    };
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe { finish(detail, call) }
}

/// Compute the forward logarithmic Hankel transform.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// After range checks pass, nonempty buffers must be live and initialized.
/// `detail` must be aligned, exclusive, and disjoint from all other storage.
/// It may be null. Overlapping data buffers are rejected. Work may change on error.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_spherical_bessel;
/// let a = [1.0_f64; 8];
/// let mut out: [f64; 64] = [0.0; 64];
/// let mut scratch: [ricemath_fftlog::Complex<f64>; 64] = [ricemath_fftlog::Complex::ZERO; 64];
/// // SAFETY: all buffers are live, sized, exclusive, and disjoint.
/// let status = unsafe {
///     rm_fftlog_spherical_bessel(a.as_ptr(), 8, 0.0, 0.25, 0.0, 0.0, out.as_mut_ptr(), 8, scratch.as_mut_ptr(), 64, core::ptr::null_mut())
/// };
/// assert_eq!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_spherical_bessel(
    a: *const f64,
    a_len: usize,
    mu: f64,
    dln: f64,
    offset: f64,
    bias: f64,
    out: *mut f64,
    out_len: usize,
    scratch: *mut Complex<f64>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        disjoint(&[
            region(a, a_len, "a")?,
            region(out, out_len, "out")?,
            region(scratch, scratch_len, "scratch")?,
        ])?;
        // SAFETY: a is live and disjoint from mutable buffers; its range was checked.
        let a = unsafe { input(a, a_len) };
        // SAFETY: out is live, exclusive, and disjoint; its range was checked.
        let out = unsafe { output(out, out_len) };
        // SAFETY: scratch is live, exclusive, and disjoint; its range was checked.
        let scratch = unsafe { output(scratch, scratch_len) };
        math::spherical_bessel(a, mu, dln, offset, bias, out, scratch).map_err(error)
    };
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe { finish(detail, call) }
}

/// Compute the inverse logarithmic Hankel transform.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// After range checks pass, nonempty buffers must be live and initialized.
/// `detail` must be aligned, exclusive, and disjoint from all other storage.
/// It may be null. Overlapping data buffers are rejected. Work may change on error.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_ispherical_bessel;
/// let a = [1.0_f64; 8];
/// let mut out: [f64; 64] = [0.0; 64];
/// let mut scratch: [ricemath_fftlog::Complex<f64>; 64] = [ricemath_fftlog::Complex::ZERO; 64];
/// // SAFETY: all buffers are live, sized, exclusive, and disjoint.
/// let status = unsafe {
///     rm_fftlog_ispherical_bessel(a.as_ptr(), 8, 0.0, 0.25, 0.0, 0.0, out.as_mut_ptr(), 8, scratch.as_mut_ptr(), 64, core::ptr::null_mut())
/// };
/// assert_eq!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_ispherical_bessel(
    a: *const f64,
    a_len: usize,
    mu: f64,
    dln: f64,
    offset: f64,
    bias: f64,
    out: *mut f64,
    out_len: usize,
    scratch: *mut Complex<f64>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        disjoint(&[
            region(a, a_len, "a")?,
            region(out, out_len, "out")?,
            region(scratch, scratch_len, "scratch")?,
        ])?;
        // SAFETY: a is live and disjoint from mutable buffers; its range was checked.
        let a = unsafe { input(a, a_len) };
        // SAFETY: out is live, exclusive, and disjoint; its range was checked.
        let out = unsafe { output(out, out_len) };
        // SAFETY: scratch is live, exclusive, and disjoint; its range was checked.
        let scratch = unsafe { output(scratch, scratch_len) };
        math::ispherical_bessel(a, mu, dln, offset, bias, out, scratch).map_err(error)
    };
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe { finish(detail, call) }
}

/// Compute the forward logarithmic Hankel transform.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// After range checks pass, nonempty buffers must be live and initialized.
/// `detail` must be aligned, exclusive, and disjoint from all other storage.
/// It may be null. Overlapping data buffers are rejected. Work may change on error.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_spherical_bessel_f32;
/// let a = [1.0_f32; 8];
/// let mut out: [f32; 64] = [0.0; 64];
/// let mut scratch: [ricemath_fftlog::Complex<f32>; 64] = [ricemath_fftlog::Complex::ZERO; 64];
/// // SAFETY: all buffers are live, sized, exclusive, and disjoint.
/// let status = unsafe {
///     rm_fftlog_spherical_bessel_f32(a.as_ptr(), 8, 0.0, 0.25, 0.0, 0.0, out.as_mut_ptr(), 8, scratch.as_mut_ptr(), 64, core::ptr::null_mut())
/// };
/// assert_eq!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_spherical_bessel_f32(
    a: *const f32,
    a_len: usize,
    mu: f32,
    dln: f32,
    offset: f32,
    bias: f32,
    out: *mut f32,
    out_len: usize,
    scratch: *mut Complex<f32>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        disjoint(&[
            region(a, a_len, "a")?,
            region(out, out_len, "out")?,
            region(scratch, scratch_len, "scratch")?,
        ])?;
        // SAFETY: a is live and disjoint from mutable buffers; its range was checked.
        let a = unsafe { input(a, a_len) };
        // SAFETY: out is live, exclusive, and disjoint; its range was checked.
        let out = unsafe { output(out, out_len) };
        // SAFETY: scratch is live, exclusive, and disjoint; its range was checked.
        let scratch = unsafe { output(scratch, scratch_len) };
        math::spherical_bessel(a, mu, dln, offset, bias, out, scratch).map_err(error)
    };
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe { finish(detail, call) }
}

/// Compute the inverse logarithmic Hankel transform.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// After range checks pass, nonempty buffers must be live and initialized.
/// `detail` must be aligned, exclusive, and disjoint from all other storage.
/// It may be null. Overlapping data buffers are rejected. Work may change on error.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_ispherical_bessel_f32;
/// let a = [1.0_f32; 8];
/// let mut out: [f32; 64] = [0.0; 64];
/// let mut scratch: [ricemath_fftlog::Complex<f32>; 64] = [ricemath_fftlog::Complex::ZERO; 64];
/// // SAFETY: all buffers are live, sized, exclusive, and disjoint.
/// let status = unsafe {
///     rm_fftlog_ispherical_bessel_f32(a.as_ptr(), 8, 0.0, 0.25, 0.0, 0.0, out.as_mut_ptr(), 8, scratch.as_mut_ptr(), 64, core::ptr::null_mut())
/// };
/// assert_eq!(status, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_ispherical_bessel_f32(
    a: *const f32,
    a_len: usize,
    mu: f32,
    dln: f32,
    offset: f32,
    bias: f32,
    out: *mut f32,
    out_len: usize,
    scratch: *mut Complex<f32>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        disjoint(&[
            region(a, a_len, "a")?,
            region(out, out_len, "out")?,
            region(scratch, scratch_len, "scratch")?,
        ])?;
        // SAFETY: a is live and disjoint from mutable buffers; its range was checked.
        let a = unsafe { input(a, a_len) };
        // SAFETY: out is live, exclusive, and disjoint; its range was checked.
        let out = unsafe { output(out, out_len) };
        // SAFETY: scratch is live, exclusive, and disjoint; its range was checked.
        let scratch = unsafe { output(scratch, scratch_len) };
        math::ispherical_bessel(a, mu, dln, offset, bias, out, scratch).map_err(error)
    };
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe { finish(detail, call) }
}

/// Apply [`math::mellin_scratch_len`]. See its rule, units and input errors.
///
/// Returns zero on success. Errors are stored in `detail` when it is not null.
/// Output buffers can change on arithmetic overflow. Scratch can change on any error.
///
/// # Safety
/// Nonempty buffers must be live, aligned and disjoint. Output storage is exclusive.
/// `detail` is null or points to exclusive storage disjoint from all buffers.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_mellin_scratch_len;
/// let mut out = 0;
/// // SAFETY: out is live and exclusive; detail is null.
/// assert_eq!(unsafe { rm_fftlog_mellin_scratch_len(8, &mut out, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_mellin_scratch_len(
    n: usize,
    out: *mut usize,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        region(out, 1, "out")?;
        let value = math::mellin_scratch_len(n)
            .ok_or_else(|| fault(3, "n", "scratch size does not fit"))?;
        // SAFETY: out is exclusive and its range was checked.
        unsafe {
            out.write(value);
        }
        Ok(())
    };
    // SAFETY: detail is exclusive or null by the caller contract.
    unsafe { finish(detail, call) }
}

/// Apply [`math::fht_u_scratch_len`]. See its rule, units and input errors.
///
/// Returns zero on success. Errors are stored in `detail` when it is not null.
/// Output buffers can change on arithmetic overflow. Scratch can change on any error.
///
/// # Safety
/// Nonempty buffers must be live, aligned and disjoint. Output storage is exclusive.
/// `detail` is null or points to exclusive storage disjoint from all buffers.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_fht_u_scratch_len;
/// let mut out = 0;
/// // SAFETY: out is live and exclusive; detail is null.
/// assert_eq!(unsafe { rm_fftlog_fht_u_scratch_len(8, &mut out, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_fht_u_scratch_len(
    n: usize,
    out: *mut usize,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        region(out, 1, "out")?;
        let value =
            math::fht_u_scratch_len(n).ok_or_else(|| fault(3, "n", "scratch size does not fit"))?;
        // SAFETY: out is exclusive and its range was checked.
        unsafe {
            out.write(value);
        }
        Ok(())
    };
    // SAFETY: detail is exclusive or null by the caller contract.
    unsafe { finish(detail, call) }
}

/// Apply [`math::fht_u`]. See its rule, units and input errors.
///
/// Returns zero on success. Errors are stored in `detail` when it is not null.
/// Output buffers can change on arithmetic overflow. Scratch can change on any error.
///
/// # Safety
/// Nonempty buffers must be live, aligned and disjoint. Output storage is exclusive.
/// `detail` is null or points to exclusive storage disjoint from all buffers.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_fht_u;
/// // SAFETY: all buffers are empty and detail is null.
/// assert_ne!(unsafe { rm_fftlog_fht_u(core::ptr::null(), 0, core::ptr::null(), 0, 0.0, 0.25, 0.0, 0.0, core::ptr::null_mut(), 0, core::ptr::null_mut(), 0, core::ptr::null_mut(), 0, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_fht_u(
    a: *const f64,
    a_len: usize,
    std_dev: *const f64,
    std_dev_len: usize,
    mu: f64,
    dln: f64,
    offset: f64,
    bias: f64,
    out: *mut f64,
    out_len: usize,
    out_std: *mut f64,
    out_std_len: usize,
    scratch: *mut Complex<f64>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        disjoint(&[
            region(a, a_len, "a")?,
            region(std_dev, std_dev_len, "std_dev")?,
            region(out, out_len, "out")?,
            region(out_std, out_std_len, "out_std")?,
            region(scratch, scratch_len, "scratch")?,
        ])?;
        // SAFETY: a has a checked range and is disjoint from other buffers.
        let a = unsafe { input(a, a_len) };
        // SAFETY: std_dev has a checked range and is disjoint from other buffers.
        let std_dev = unsafe { input(std_dev, std_dev_len) };
        // SAFETY: out has a checked range and is disjoint from other buffers.
        let out = unsafe { output(out, out_len) };
        // SAFETY: out_std has a checked range and is disjoint from other buffers.
        let out_std = unsafe { output(out_std, out_std_len) };
        // SAFETY: scratch has a checked range and is disjoint from other buffers.
        let scratch = unsafe { output(scratch, scratch_len) };
        math::fht_u(a, std_dev, [mu, dln, offset, bias], out, out_std, scratch).map_err(error)
    };
    // SAFETY: detail is exclusive or null by the caller contract.
    unsafe { finish(detail, call) }
}

/// Apply [`math::ifht_u`]. See its rule, units and input errors.
///
/// Returns zero on success. Errors are stored in `detail` when it is not null.
/// Output buffers can change on arithmetic overflow. Scratch can change on any error.
///
/// # Safety
/// Nonempty buffers must be live, aligned and disjoint. Output storage is exclusive.
/// `detail` is null or points to exclusive storage disjoint from all buffers.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_ifht_u;
/// // SAFETY: all buffers are empty and detail is null.
/// assert_ne!(unsafe { rm_fftlog_ifht_u(core::ptr::null(), 0, core::ptr::null(), 0, 0.0, 0.25, 0.0, 0.0, core::ptr::null_mut(), 0, core::ptr::null_mut(), 0, core::ptr::null_mut(), 0, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_ifht_u(
    a: *const f64,
    a_len: usize,
    std_dev: *const f64,
    std_dev_len: usize,
    mu: f64,
    dln: f64,
    offset: f64,
    bias: f64,
    out: *mut f64,
    out_len: usize,
    out_std: *mut f64,
    out_std_len: usize,
    scratch: *mut Complex<f64>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        disjoint(&[
            region(a, a_len, "a")?,
            region(std_dev, std_dev_len, "std_dev")?,
            region(out, out_len, "out")?,
            region(out_std, out_std_len, "out_std")?,
            region(scratch, scratch_len, "scratch")?,
        ])?;
        // SAFETY: a has a checked range and is disjoint from other buffers.
        let a = unsafe { input(a, a_len) };
        // SAFETY: std_dev has a checked range and is disjoint from other buffers.
        let std_dev = unsafe { input(std_dev, std_dev_len) };
        // SAFETY: out has a checked range and is disjoint from other buffers.
        let out = unsafe { output(out, out_len) };
        // SAFETY: out_std has a checked range and is disjoint from other buffers.
        let out_std = unsafe { output(out_std, out_std_len) };
        // SAFETY: scratch has a checked range and is disjoint from other buffers.
        let scratch = unsafe { output(scratch, scratch_len) };
        math::ifht_u(a, std_dev, [mu, dln, offset, bias], out, out_std, scratch).map_err(error)
    };
    // SAFETY: detail is exclusive or null by the caller contract.
    unsafe { finish(detail, call) }
}

/// Apply [`math::spherical_bessel_u`]. See its rule, units and input errors.
///
/// Returns zero on success. Errors are stored in `detail` when it is not null.
/// Output buffers can change on arithmetic overflow. Scratch can change on any error.
///
/// # Safety
/// Nonempty buffers must be live, aligned and disjoint. Output storage is exclusive.
/// `detail` is null or points to exclusive storage disjoint from all buffers.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_spherical_bessel_u;
/// // SAFETY: all buffers are empty and detail is null.
/// assert_ne!(unsafe { rm_fftlog_spherical_bessel_u(core::ptr::null(), 0, core::ptr::null(), 0, 0.0, 0.25, 0.0, 0.0, core::ptr::null_mut(), 0, core::ptr::null_mut(), 0, core::ptr::null_mut(), 0, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_spherical_bessel_u(
    a: *const f64,
    a_len: usize,
    std_dev: *const f64,
    std_dev_len: usize,
    mu: f64,
    dln: f64,
    offset: f64,
    bias: f64,
    out: *mut f64,
    out_len: usize,
    out_std: *mut f64,
    out_std_len: usize,
    scratch: *mut Complex<f64>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        disjoint(&[
            region(a, a_len, "a")?,
            region(std_dev, std_dev_len, "std_dev")?,
            region(out, out_len, "out")?,
            region(out_std, out_std_len, "out_std")?,
            region(scratch, scratch_len, "scratch")?,
        ])?;
        // SAFETY: a has a checked range and is disjoint from other buffers.
        let a = unsafe { input(a, a_len) };
        // SAFETY: std_dev has a checked range and is disjoint from other buffers.
        let std_dev = unsafe { input(std_dev, std_dev_len) };
        // SAFETY: out has a checked range and is disjoint from other buffers.
        let out = unsafe { output(out, out_len) };
        // SAFETY: out_std has a checked range and is disjoint from other buffers.
        let out_std = unsafe { output(out_std, out_std_len) };
        // SAFETY: scratch has a checked range and is disjoint from other buffers.
        let scratch = unsafe { output(scratch, scratch_len) };
        math::spherical_bessel_u(a, std_dev, [mu, dln, offset, bias], out, out_std, scratch)
            .map_err(error)
    };
    // SAFETY: detail is exclusive or null by the caller contract.
    unsafe { finish(detail, call) }
}

/// Apply [`math::ispherical_bessel_u`]. See its rule, units and input errors.
///
/// Returns zero on success. Errors are stored in `detail` when it is not null.
/// Output buffers can change on arithmetic overflow. Scratch can change on any error.
///
/// # Safety
/// Nonempty buffers must be live, aligned and disjoint. Output storage is exclusive.
/// `detail` is null or points to exclusive storage disjoint from all buffers.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_ispherical_bessel_u;
/// // SAFETY: all buffers are empty and detail is null.
/// assert_ne!(unsafe { rm_fftlog_ispherical_bessel_u(core::ptr::null(), 0, core::ptr::null(), 0, 0.0, 0.25, 0.0, 0.0, core::ptr::null_mut(), 0, core::ptr::null_mut(), 0, core::ptr::null_mut(), 0, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_ispherical_bessel_u(
    a: *const f64,
    a_len: usize,
    std_dev: *const f64,
    std_dev_len: usize,
    mu: f64,
    dln: f64,
    offset: f64,
    bias: f64,
    out: *mut f64,
    out_len: usize,
    out_std: *mut f64,
    out_std_len: usize,
    scratch: *mut Complex<f64>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        disjoint(&[
            region(a, a_len, "a")?,
            region(std_dev, std_dev_len, "std_dev")?,
            region(out, out_len, "out")?,
            region(out_std, out_std_len, "out_std")?,
            region(scratch, scratch_len, "scratch")?,
        ])?;
        // SAFETY: a has a checked range and is disjoint from other buffers.
        let a = unsafe { input(a, a_len) };
        // SAFETY: std_dev has a checked range and is disjoint from other buffers.
        let std_dev = unsafe { input(std_dev, std_dev_len) };
        // SAFETY: out has a checked range and is disjoint from other buffers.
        let out = unsafe { output(out, out_len) };
        // SAFETY: out_std has a checked range and is disjoint from other buffers.
        let out_std = unsafe { output(out_std, out_std_len) };
        // SAFETY: scratch has a checked range and is disjoint from other buffers.
        let scratch = unsafe { output(scratch, scratch_len) };
        math::ispherical_bessel_u(a, std_dev, [mu, dln, offset, bias], out, out_std, scratch)
            .map_err(error)
    };
    // SAFETY: detail is exclusive or null by the caller contract.
    unsafe { finish(detail, call) }
}

/// Apply [`math::mellin`]. See its rule, units and input errors.
///
/// Returns zero on success. Errors are stored in `detail` when it is not null.
/// Output buffers can change on arithmetic overflow. Scratch can change on any error.
///
/// # Safety
/// Nonempty buffers must be live, aligned and disjoint. Output storage is exclusive.
/// `detail` is null or points to exclusive storage disjoint from all buffers.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_mellin;
/// // SAFETY: all buffers are empty and detail is null.
/// assert_ne!(unsafe { rm_fftlog_mellin(core::ptr::null(), 0, 0.25, 0.0, core::ptr::null_mut(), 0, core::ptr::null_mut(), 0, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_mellin(
    a: *const f64,
    a_len: usize,
    dln: f64,
    c: f64,
    out: *mut Complex<f64>,
    out_len: usize,
    scratch: *mut Complex<f64>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        disjoint(&[
            region(a, a_len, "a")?,
            region(out, out_len, "out")?,
            region(scratch, scratch_len, "scratch")?,
        ])?;
        // SAFETY: a has a checked range and is disjoint from other buffers.
        let a = unsafe { input(a, a_len) };
        // SAFETY: out has a checked range and is disjoint from other buffers.
        let out = unsafe { output(out, out_len) };
        // SAFETY: scratch has a checked range and is disjoint from other buffers.
        let scratch = unsafe { output(scratch, scratch_len) };
        math::mellin(a, dln, c, out, scratch).map_err(error)
    };
    // SAFETY: detail is exclusive or null by the caller contract.
    unsafe { finish(detail, call) }
}

/// Apply [`math::mellin_u`]. See its rule, units and input errors.
///
/// Returns zero on success. Errors are stored in `detail` when it is not null.
/// Output buffers can change on arithmetic overflow. Scratch can change on any error.
///
/// # Safety
/// Nonempty buffers must be live, aligned and disjoint. Output storage is exclusive.
/// `detail` is null or points to exclusive storage disjoint from all buffers.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_mellin_u;
/// // SAFETY: all buffers are empty and detail is null.
/// assert_ne!(unsafe { rm_fftlog_mellin_u(core::ptr::null(), 0, core::ptr::null(), 0, 0.25, 0.0, core::ptr::null_mut(), 0, core::ptr::null_mut(), 0, core::ptr::null_mut(), 0, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_mellin_u(
    a: *const f64,
    a_len: usize,
    std_dev: *const f64,
    std_dev_len: usize,
    dln: f64,
    c: f64,
    out: *mut Complex<f64>,
    out_len: usize,
    out_std: *mut f64,
    out_std_len: usize,
    scratch: *mut Complex<f64>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        disjoint(&[
            region(a, a_len, "a")?,
            region(std_dev, std_dev_len, "std_dev")?,
            region(out, out_len, "out")?,
            region(out_std, out_std_len, "out_std")?,
            region(scratch, scratch_len, "scratch")?,
        ])?;
        // SAFETY: a has a checked range and is disjoint from other buffers.
        let a = unsafe { input(a, a_len) };
        // SAFETY: std_dev has a checked range and is disjoint from other buffers.
        let std_dev = unsafe { input(std_dev, std_dev_len) };
        // SAFETY: out has a checked range and is disjoint from other buffers.
        let out = unsafe { output(out, out_len) };
        // SAFETY: out_std has a checked range and is disjoint from other buffers.
        let out_std = unsafe { output(out_std, out_std_len) };
        // SAFETY: scratch has a checked range and is disjoint from other buffers.
        let scratch = unsafe { output(scratch, scratch_len) };
        if out_std_len / 3 < a_len {
            return Err(fault(2, "out_std", "needs three items per output"));
        }
        let mut variances = vec![[0.0; 3]; a_len];
        math::mellin_u(a, std_dev, dln, c, out, &mut variances, scratch).map_err(error)?;
        for (dst, src) in out_std
            .iter_mut()
            .zip(variances.iter().flat_map(|v| v.iter().copied()))
        {
            *dst = src;
        }
        Ok(())
    };
    // SAFETY: detail is exclusive or null by the caller contract.
    unsafe { finish(detail, call) }
}

/// Apply [`math::inverse_mellin`]. See its rule, units and input errors.
///
/// Returns zero on success. Errors are stored in `detail` when it is not null.
/// Output buffers can change on arithmetic overflow. Scratch can change on any error.
///
/// # Safety
/// Nonempty buffers must be live, aligned and disjoint. Output storage is exclusive.
/// `detail` is null or points to exclusive storage disjoint from all buffers.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_inverse_mellin;
/// // SAFETY: all buffers are empty and detail is null.
/// assert_ne!(unsafe { rm_fftlog_inverse_mellin(core::ptr::null(), 0, 0.25, 0.0, core::ptr::null_mut(), 0, core::ptr::null_mut(), 0, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_inverse_mellin(
    a: *const Complex<f64>,
    a_len: usize,
    dln: f64,
    c: f64,
    out: *mut f64,
    out_len: usize,
    scratch: *mut Complex<f64>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        disjoint(&[
            region(a, a_len, "a")?,
            region(out, out_len, "out")?,
            region(scratch, scratch_len, "scratch")?,
        ])?;
        // SAFETY: a has a checked range and is disjoint from other buffers.
        let a = unsafe { input(a, a_len) };
        // SAFETY: out has a checked range and is disjoint from other buffers.
        let out = unsafe { output(out, out_len) };
        // SAFETY: scratch has a checked range and is disjoint from other buffers.
        let scratch = unsafe { output(scratch, scratch_len) };
        math::inverse_mellin(a, dln, c, out, scratch).map_err(error)
    };
    // SAFETY: detail is exclusive or null by the caller contract.
    unsafe { finish(detail, call) }
}

/// Apply [`math::amplitude_phase_std`]. See its rule, units and input errors.
///
/// Returns zero on success. Errors are stored in `detail` when it is not null.
/// Output buffers can change on arithmetic overflow. Scratch can change on any error.
///
/// # Safety
/// Nonempty buffers must be live, aligned and disjoint. Output storage is exclusive.
/// `detail` is null or points to exclusive storage disjoint from all buffers.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_amplitude_phase_std;
/// let mut out = [0.0; 2];
/// // SAFETY: out has two items and detail is null.
/// assert_eq!(unsafe { rm_fftlog_amplitude_phase_std(3.0, 4.0, 0.01, 0.01, 0.0, out.as_mut_ptr(), core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_amplitude_phase_std(
    re: f64,
    im: f64,
    var_re: f64,
    var_im: f64,
    cov: f64,
    out: *mut f64,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        disjoint(&[region(out, 2, "out")?])?;
        // SAFETY: out has a checked range and is disjoint from other buffers.
        let out = unsafe { output(out, 2) };
        let (amplitude, phase) =
            math::amplitude_phase_std(re, im, var_re, var_im, cov).map_err(error)?;
        out.copy_from_slice(&[amplitude, phase]);
        Ok(())
    };
    // SAFETY: detail is exclusive or null by the caller contract.
    unsafe { finish(detail, call) }
}

/// Apply [`math::mellin_scratch_len`]. See its rule, units and input errors.
///
/// Returns zero on success. Errors are stored in `detail` when it is not null.
/// Output buffers can change on arithmetic overflow. Scratch can change on any error.
///
/// # Safety
/// Nonempty buffers must be live, aligned and disjoint. Output storage is exclusive.
/// `detail` is null or points to exclusive storage disjoint from all buffers.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_mellin_scratch_len_f32;
/// let mut out = 0;
/// // SAFETY: out is live and exclusive; detail is null.
/// assert_eq!(unsafe { rm_fftlog_mellin_scratch_len_f32(8, &mut out, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_mellin_scratch_len_f32(
    n: usize,
    out: *mut usize,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        region(out, 1, "out")?;
        let value = math::mellin_scratch_len(n)
            .ok_or_else(|| fault(3, "n", "scratch size does not fit"))?;
        // SAFETY: out is exclusive and its range was checked.
        unsafe {
            out.write(value);
        }
        Ok(())
    };
    // SAFETY: detail is exclusive or null by the caller contract.
    unsafe { finish(detail, call) }
}

/// Apply [`math::fht_u_scratch_len`]. See its rule, units and input errors.
///
/// Returns zero on success. Errors are stored in `detail` when it is not null.
/// Output buffers can change on arithmetic overflow. Scratch can change on any error.
///
/// # Safety
/// Nonempty buffers must be live, aligned and disjoint. Output storage is exclusive.
/// `detail` is null or points to exclusive storage disjoint from all buffers.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_fht_u_scratch_len_f32;
/// let mut out = 0;
/// // SAFETY: out is live and exclusive; detail is null.
/// assert_eq!(unsafe { rm_fftlog_fht_u_scratch_len_f32(8, &mut out, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_fht_u_scratch_len_f32(
    n: usize,
    out: *mut usize,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        region(out, 1, "out")?;
        let value =
            math::fht_u_scratch_len(n).ok_or_else(|| fault(3, "n", "scratch size does not fit"))?;
        // SAFETY: out is exclusive and its range was checked.
        unsafe {
            out.write(value);
        }
        Ok(())
    };
    // SAFETY: detail is exclusive or null by the caller contract.
    unsafe { finish(detail, call) }
}

/// Apply [`math::fht_u`]. See its rule, units and input errors.
///
/// Returns zero on success. Errors are stored in `detail` when it is not null.
/// Output buffers can change on arithmetic overflow. Scratch can change on any error.
///
/// # Safety
/// Nonempty buffers must be live, aligned and disjoint. Output storage is exclusive.
/// `detail` is null or points to exclusive storage disjoint from all buffers.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_fht_u_f32;
/// // SAFETY: all buffers are empty and detail is null.
/// assert_ne!(unsafe { rm_fftlog_fht_u_f32(core::ptr::null(), 0, core::ptr::null(), 0, 0.0, 0.25, 0.0, 0.0, core::ptr::null_mut(), 0, core::ptr::null_mut(), 0, core::ptr::null_mut(), 0, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_fht_u_f32(
    a: *const f32,
    a_len: usize,
    std_dev: *const f32,
    std_dev_len: usize,
    mu: f32,
    dln: f32,
    offset: f32,
    bias: f32,
    out: *mut f32,
    out_len: usize,
    out_std: *mut f32,
    out_std_len: usize,
    scratch: *mut Complex<f32>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        disjoint(&[
            region(a, a_len, "a")?,
            region(std_dev, std_dev_len, "std_dev")?,
            region(out, out_len, "out")?,
            region(out_std, out_std_len, "out_std")?,
            region(scratch, scratch_len, "scratch")?,
        ])?;
        // SAFETY: a has a checked range and is disjoint from other buffers.
        let a = unsafe { input(a, a_len) };
        // SAFETY: std_dev has a checked range and is disjoint from other buffers.
        let std_dev = unsafe { input(std_dev, std_dev_len) };
        // SAFETY: out has a checked range and is disjoint from other buffers.
        let out = unsafe { output(out, out_len) };
        // SAFETY: out_std has a checked range and is disjoint from other buffers.
        let out_std = unsafe { output(out_std, out_std_len) };
        // SAFETY: scratch has a checked range and is disjoint from other buffers.
        let scratch = unsafe { output(scratch, scratch_len) };
        math::fht_u(a, std_dev, [mu, dln, offset, bias], out, out_std, scratch).map_err(error)
    };
    // SAFETY: detail is exclusive or null by the caller contract.
    unsafe { finish(detail, call) }
}

/// Apply [`math::ifht_u`]. See its rule, units and input errors.
///
/// Returns zero on success. Errors are stored in `detail` when it is not null.
/// Output buffers can change on arithmetic overflow. Scratch can change on any error.
///
/// # Safety
/// Nonempty buffers must be live, aligned and disjoint. Output storage is exclusive.
/// `detail` is null or points to exclusive storage disjoint from all buffers.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_ifht_u_f32;
/// // SAFETY: all buffers are empty and detail is null.
/// assert_ne!(unsafe { rm_fftlog_ifht_u_f32(core::ptr::null(), 0, core::ptr::null(), 0, 0.0, 0.25, 0.0, 0.0, core::ptr::null_mut(), 0, core::ptr::null_mut(), 0, core::ptr::null_mut(), 0, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_ifht_u_f32(
    a: *const f32,
    a_len: usize,
    std_dev: *const f32,
    std_dev_len: usize,
    mu: f32,
    dln: f32,
    offset: f32,
    bias: f32,
    out: *mut f32,
    out_len: usize,
    out_std: *mut f32,
    out_std_len: usize,
    scratch: *mut Complex<f32>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        disjoint(&[
            region(a, a_len, "a")?,
            region(std_dev, std_dev_len, "std_dev")?,
            region(out, out_len, "out")?,
            region(out_std, out_std_len, "out_std")?,
            region(scratch, scratch_len, "scratch")?,
        ])?;
        // SAFETY: a has a checked range and is disjoint from other buffers.
        let a = unsafe { input(a, a_len) };
        // SAFETY: std_dev has a checked range and is disjoint from other buffers.
        let std_dev = unsafe { input(std_dev, std_dev_len) };
        // SAFETY: out has a checked range and is disjoint from other buffers.
        let out = unsafe { output(out, out_len) };
        // SAFETY: out_std has a checked range and is disjoint from other buffers.
        let out_std = unsafe { output(out_std, out_std_len) };
        // SAFETY: scratch has a checked range and is disjoint from other buffers.
        let scratch = unsafe { output(scratch, scratch_len) };
        math::ifht_u(a, std_dev, [mu, dln, offset, bias], out, out_std, scratch).map_err(error)
    };
    // SAFETY: detail is exclusive or null by the caller contract.
    unsafe { finish(detail, call) }
}

/// Apply [`math::spherical_bessel_u`]. See its rule, units and input errors.
///
/// Returns zero on success. Errors are stored in `detail` when it is not null.
/// Output buffers can change on arithmetic overflow. Scratch can change on any error.
///
/// # Safety
/// Nonempty buffers must be live, aligned and disjoint. Output storage is exclusive.
/// `detail` is null or points to exclusive storage disjoint from all buffers.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_spherical_bessel_u_f32;
/// // SAFETY: all buffers are empty and detail is null.
/// assert_ne!(unsafe { rm_fftlog_spherical_bessel_u_f32(core::ptr::null(), 0, core::ptr::null(), 0, 0.0, 0.25, 0.0, 0.0, core::ptr::null_mut(), 0, core::ptr::null_mut(), 0, core::ptr::null_mut(), 0, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_spherical_bessel_u_f32(
    a: *const f32,
    a_len: usize,
    std_dev: *const f32,
    std_dev_len: usize,
    mu: f32,
    dln: f32,
    offset: f32,
    bias: f32,
    out: *mut f32,
    out_len: usize,
    out_std: *mut f32,
    out_std_len: usize,
    scratch: *mut Complex<f32>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        disjoint(&[
            region(a, a_len, "a")?,
            region(std_dev, std_dev_len, "std_dev")?,
            region(out, out_len, "out")?,
            region(out_std, out_std_len, "out_std")?,
            region(scratch, scratch_len, "scratch")?,
        ])?;
        // SAFETY: a has a checked range and is disjoint from other buffers.
        let a = unsafe { input(a, a_len) };
        // SAFETY: std_dev has a checked range and is disjoint from other buffers.
        let std_dev = unsafe { input(std_dev, std_dev_len) };
        // SAFETY: out has a checked range and is disjoint from other buffers.
        let out = unsafe { output(out, out_len) };
        // SAFETY: out_std has a checked range and is disjoint from other buffers.
        let out_std = unsafe { output(out_std, out_std_len) };
        // SAFETY: scratch has a checked range and is disjoint from other buffers.
        let scratch = unsafe { output(scratch, scratch_len) };
        math::spherical_bessel_u(a, std_dev, [mu, dln, offset, bias], out, out_std, scratch)
            .map_err(error)
    };
    // SAFETY: detail is exclusive or null by the caller contract.
    unsafe { finish(detail, call) }
}

/// Apply [`math::ispherical_bessel_u`]. See its rule, units and input errors.
///
/// Returns zero on success. Errors are stored in `detail` when it is not null.
/// Output buffers can change on arithmetic overflow. Scratch can change on any error.
///
/// # Safety
/// Nonempty buffers must be live, aligned and disjoint. Output storage is exclusive.
/// `detail` is null or points to exclusive storage disjoint from all buffers.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_ispherical_bessel_u_f32;
/// // SAFETY: all buffers are empty and detail is null.
/// assert_ne!(unsafe { rm_fftlog_ispherical_bessel_u_f32(core::ptr::null(), 0, core::ptr::null(), 0, 0.0, 0.25, 0.0, 0.0, core::ptr::null_mut(), 0, core::ptr::null_mut(), 0, core::ptr::null_mut(), 0, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_ispherical_bessel_u_f32(
    a: *const f32,
    a_len: usize,
    std_dev: *const f32,
    std_dev_len: usize,
    mu: f32,
    dln: f32,
    offset: f32,
    bias: f32,
    out: *mut f32,
    out_len: usize,
    out_std: *mut f32,
    out_std_len: usize,
    scratch: *mut Complex<f32>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        disjoint(&[
            region(a, a_len, "a")?,
            region(std_dev, std_dev_len, "std_dev")?,
            region(out, out_len, "out")?,
            region(out_std, out_std_len, "out_std")?,
            region(scratch, scratch_len, "scratch")?,
        ])?;
        // SAFETY: a has a checked range and is disjoint from other buffers.
        let a = unsafe { input(a, a_len) };
        // SAFETY: std_dev has a checked range and is disjoint from other buffers.
        let std_dev = unsafe { input(std_dev, std_dev_len) };
        // SAFETY: out has a checked range and is disjoint from other buffers.
        let out = unsafe { output(out, out_len) };
        // SAFETY: out_std has a checked range and is disjoint from other buffers.
        let out_std = unsafe { output(out_std, out_std_len) };
        // SAFETY: scratch has a checked range and is disjoint from other buffers.
        let scratch = unsafe { output(scratch, scratch_len) };
        math::ispherical_bessel_u(a, std_dev, [mu, dln, offset, bias], out, out_std, scratch)
            .map_err(error)
    };
    // SAFETY: detail is exclusive or null by the caller contract.
    unsafe { finish(detail, call) }
}

/// Apply [`math::mellin`]. See its rule, units and input errors.
///
/// Returns zero on success. Errors are stored in `detail` when it is not null.
/// Output buffers can change on arithmetic overflow. Scratch can change on any error.
///
/// # Safety
/// Nonempty buffers must be live, aligned and disjoint. Output storage is exclusive.
/// `detail` is null or points to exclusive storage disjoint from all buffers.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_mellin_f32;
/// // SAFETY: all buffers are empty and detail is null.
/// assert_ne!(unsafe { rm_fftlog_mellin_f32(core::ptr::null(), 0, 0.25, 0.0, core::ptr::null_mut(), 0, core::ptr::null_mut(), 0, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_mellin_f32(
    a: *const f32,
    a_len: usize,
    dln: f32,
    c: f32,
    out: *mut Complex<f32>,
    out_len: usize,
    scratch: *mut Complex<f32>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        disjoint(&[
            region(a, a_len, "a")?,
            region(out, out_len, "out")?,
            region(scratch, scratch_len, "scratch")?,
        ])?;
        // SAFETY: a has a checked range and is disjoint from other buffers.
        let a = unsafe { input(a, a_len) };
        // SAFETY: out has a checked range and is disjoint from other buffers.
        let out = unsafe { output(out, out_len) };
        // SAFETY: scratch has a checked range and is disjoint from other buffers.
        let scratch = unsafe { output(scratch, scratch_len) };
        math::mellin(a, dln, c, out, scratch).map_err(error)
    };
    // SAFETY: detail is exclusive or null by the caller contract.
    unsafe { finish(detail, call) }
}

/// Apply [`math::mellin_u`]. See its rule, units and input errors.
///
/// Returns zero on success. Errors are stored in `detail` when it is not null.
/// Output buffers can change on arithmetic overflow. Scratch can change on any error.
///
/// # Safety
/// Nonempty buffers must be live, aligned and disjoint. Output storage is exclusive.
/// `detail` is null or points to exclusive storage disjoint from all buffers.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_mellin_u_f32;
/// // SAFETY: all buffers are empty and detail is null.
/// assert_ne!(unsafe { rm_fftlog_mellin_u_f32(core::ptr::null(), 0, core::ptr::null(), 0, 0.25, 0.0, core::ptr::null_mut(), 0, core::ptr::null_mut(), 0, core::ptr::null_mut(), 0, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_mellin_u_f32(
    a: *const f32,
    a_len: usize,
    std_dev: *const f32,
    std_dev_len: usize,
    dln: f32,
    c: f32,
    out: *mut Complex<f32>,
    out_len: usize,
    out_std: *mut f32,
    out_std_len: usize,
    scratch: *mut Complex<f32>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        disjoint(&[
            region(a, a_len, "a")?,
            region(std_dev, std_dev_len, "std_dev")?,
            region(out, out_len, "out")?,
            region(out_std, out_std_len, "out_std")?,
            region(scratch, scratch_len, "scratch")?,
        ])?;
        // SAFETY: a has a checked range and is disjoint from other buffers.
        let a = unsafe { input(a, a_len) };
        // SAFETY: std_dev has a checked range and is disjoint from other buffers.
        let std_dev = unsafe { input(std_dev, std_dev_len) };
        // SAFETY: out has a checked range and is disjoint from other buffers.
        let out = unsafe { output(out, out_len) };
        // SAFETY: out_std has a checked range and is disjoint from other buffers.
        let out_std = unsafe { output(out_std, out_std_len) };
        // SAFETY: scratch has a checked range and is disjoint from other buffers.
        let scratch = unsafe { output(scratch, scratch_len) };
        if out_std_len / 3 < a_len {
            return Err(fault(2, "out_std", "needs three items per output"));
        }
        let mut variances = vec![[0.0; 3]; a_len];
        math::mellin_u(a, std_dev, dln, c, out, &mut variances, scratch).map_err(error)?;
        for (dst, src) in out_std
            .iter_mut()
            .zip(variances.iter().flat_map(|v| v.iter().copied()))
        {
            *dst = src;
        }
        Ok(())
    };
    // SAFETY: detail is exclusive or null by the caller contract.
    unsafe { finish(detail, call) }
}

/// Apply [`math::inverse_mellin`]. See its rule, units and input errors.
///
/// Returns zero on success. Errors are stored in `detail` when it is not null.
/// Output buffers can change on arithmetic overflow. Scratch can change on any error.
///
/// # Safety
/// Nonempty buffers must be live, aligned and disjoint. Output storage is exclusive.
/// `detail` is null or points to exclusive storage disjoint from all buffers.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_inverse_mellin_f32;
/// // SAFETY: all buffers are empty and detail is null.
/// assert_ne!(unsafe { rm_fftlog_inverse_mellin_f32(core::ptr::null(), 0, 0.25, 0.0, core::ptr::null_mut(), 0, core::ptr::null_mut(), 0, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_inverse_mellin_f32(
    a: *const Complex<f32>,
    a_len: usize,
    dln: f32,
    c: f32,
    out: *mut f32,
    out_len: usize,
    scratch: *mut Complex<f32>,
    scratch_len: usize,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        disjoint(&[
            region(a, a_len, "a")?,
            region(out, out_len, "out")?,
            region(scratch, scratch_len, "scratch")?,
        ])?;
        // SAFETY: a has a checked range and is disjoint from other buffers.
        let a = unsafe { input(a, a_len) };
        // SAFETY: out has a checked range and is disjoint from other buffers.
        let out = unsafe { output(out, out_len) };
        // SAFETY: scratch has a checked range and is disjoint from other buffers.
        let scratch = unsafe { output(scratch, scratch_len) };
        math::inverse_mellin(a, dln, c, out, scratch).map_err(error)
    };
    // SAFETY: detail is exclusive or null by the caller contract.
    unsafe { finish(detail, call) }
}

/// Apply [`math::amplitude_phase_std`]. See its rule, units and input errors.
///
/// Returns zero on success. Errors are stored in `detail` when it is not null.
/// Output buffers can change on arithmetic overflow. Scratch can change on any error.
///
/// # Safety
/// Nonempty buffers must be live, aligned and disjoint. Output storage is exclusive.
/// `detail` is null or points to exclusive storage disjoint from all buffers.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_amplitude_phase_std_f32;
/// let mut out = [0.0; 2];
/// // SAFETY: out has two items and detail is null.
/// assert_eq!(unsafe { rm_fftlog_amplitude_phase_std_f32(3.0, 4.0, 0.01, 0.01, 0.0, out.as_mut_ptr(), core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_amplitude_phase_std_f32(
    re: f32,
    im: f32,
    var_re: f32,
    var_im: f32,
    cov: f32,
    out: *mut f32,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        disjoint(&[region(out, 2, "out")?])?;
        // SAFETY: out has a checked range and is disjoint from other buffers.
        let out = unsafe { output(out, 2) };
        let (amplitude, phase) =
            math::amplitude_phase_std(re, im, var_re, var_im, cov).map_err(error)?;
        out.copy_from_slice(&[amplitude, phase]);
        Ok(())
    };
    // SAFETY: detail is exclusive or null by the caller contract.
    unsafe { finish(detail, call) }
}

/// Apply [`math::hankel_ogata`] to return its quadrature nodes. See its rule, units and input errors.
///
/// Returns zero on success. Errors are stored in `detail` when it is not null.
/// Output buffers can change on arithmetic overflow. Scratch can change on any error.
///
/// # Safety
/// Nonempty buffers must be live, aligned and disjoint. Output storage is exclusive.
/// `detail` is null or points to exclusive storage disjoint from all buffers.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_hankel_ogata_nodes;
/// // SAFETY: buffers are empty and detail is null.
/// assert_ne!(unsafe { rm_fftlog_hankel_ogata_nodes(0, 1.0, 0, 0.005, core::ptr::null_mut(), 0, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_hankel_ogata_nodes(
    nu: i32,
    k: f64,
    n: usize,
    h: f64,
    out: *mut f64,
    out_len: usize,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        disjoint(&[region(out, out_len, "out")?])?;
        // SAFETY: out has a checked range and is disjoint from other buffers.
        let out = unsafe { output(out, out_len) };
        let index = core::cell::Cell::new(0_usize);
        if out_len < n {
            return Err(fault(2, "out", "buffer is too short"));
        }
        let values = core::cell::RefCell::new(out);
        math::hankel_ogata(
            |x| {
                let i = index.get();
                if let Some(slot) = values.borrow_mut().get_mut(i) {
                    *slot = x;
                }
                index.set(i + 1);
                0.0
            },
            nu,
            k,
            n,
            h,
        )
        .map_err(error)?;
        Ok(())
    };
    // SAFETY: detail is exclusive or null by the caller contract.
    unsafe { finish(detail, call) }
}

/// Apply [`math::hankel_ogata`]. See its rule, units and input errors.
///
/// Returns zero on success. Errors are stored in `detail` when it is not null.
/// Output buffers can change on arithmetic overflow. Scratch can change on any error.
///
/// # Safety
/// Nonempty buffers must be live, aligned and disjoint. Output storage is exclusive.
/// `detail` is null or points to exclusive storage disjoint from all buffers.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_hankel_ogata;
/// // SAFETY: buffers are empty and detail is null.
/// assert_ne!(unsafe { rm_fftlog_hankel_ogata(core::ptr::null(), 0, 0, 1.0, 0, 0.005, core::ptr::null_mut(), 0, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_hankel_ogata(
    a: *const f64,
    a_len: usize,
    nu: i32,
    k: f64,
    n: usize,
    h: f64,
    out: *mut f64,
    out_len: usize,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        disjoint(&[region(a, a_len, "a")?, region(out, out_len, "out")?])?;
        // SAFETY: a has a checked range and is disjoint from other buffers.
        let a = unsafe { input(a, a_len) };
        // SAFETY: out has a checked range and is disjoint from other buffers.
        let out = unsafe { output(out, out_len) };
        let index = core::cell::Cell::new(0_usize);
        if a_len != n {
            return Err(fault(2, "a", "needs one value per Ogata node"));
        }
        if out_len < 2 {
            return Err(fault(2, "out", "buffer is too short"));
        }
        let (value, estimate) = math::hankel_ogata(
            |_| {
                let i = index.get();
                index.set(i + 1);
                a.get(i).copied().unwrap_or(f64::NAN)
            },
            nu,
            k,
            n,
            h,
        )
        .map_err(error)?;
        if let Some(dst) = out.get_mut(..2) {
            dst.copy_from_slice(&[value, estimate]);
        }
        Ok(())
    };
    // SAFETY: detail is exclusive or null by the caller contract.
    unsafe { finish(detail, call) }
}

/// Run `ln_gamma` for `n` rows without allocation.
///
/// Returns the first scalar error status after processing every row. Failed rows get NaN.
/// `first_bad` receives the first failed index, or `n` on success. Boundary errors leave
/// results and `first_bad` unchanged. See `docs/c-api.md` for the calling convention.
///
/// # Safety
/// Nonempty buffers must be live, aligned, and disjoint. Inputs contain `n` doubles.
/// Outputs contain `n` doubles. `first_bad` points to exclusive live storage.
/// `detail` is null or points to exclusive storage disjoint from all buffers.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_ln_gamma_batch;
/// let mut first = usize::MAX;
/// // SAFETY: data buffers are empty and first is live, exclusive storage.
/// let status = unsafe { rm_fftlog_ln_gamma_batch(core::ptr::null(), core::ptr::null(), 0, core::ptr::null_mut(), core::ptr::null_mut(), &raw mut first, core::ptr::null_mut()) };
/// assert_eq!(status, 0);
/// assert_eq!(first, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_ln_gamma_batch(
    re: *const f64,
    im: *const f64,
    n: usize,
    out_re: *mut f64,
    out_im: *mut f64,
    first_bad: *mut usize,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        disjoint(&[
            region(re, n, "re")?,
            region(im, n, "im")?,
            region(out_re, n, "out_re")?,
            region(out_im, n, "out_im")?,
            region(first_bad, 1, "first_bad")?,
            region(detail, usize::from(!detail.is_null()), "detail")?,
        ])?;
        // SAFETY: re has a checked, disjoint range and live storage by contract.
        let re = unsafe { input(re, n) };
        // SAFETY: im has a checked, disjoint range and live storage by contract.
        let im = unsafe { input(im, n) };
        // SAFETY: out_re has a checked, disjoint range and live storage by contract.
        let out_re = unsafe { output(out_re, n) };
        // SAFETY: out_im has a checked, disjoint range and live storage by contract.
        let out_im = unsafe { output(out_im, n) };
        let fault = math::batch::ln_gamma_batch(re, im, out_re, out_im).map_err(error)?;
        // SAFETY: first_bad has a checked, disjoint range and exclusive storage.
        unsafe { first_bad.write(fault.map_or(n, |(index, _)| index)) };
        fault.map_or(Ok(()), |(_, value)| Err(error(value)))
    };
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe { finish(detail, call) }
}

/// Run `reciprocal_center` for `n` rows without allocation.
///
/// Returns the first scalar error status after processing every row. Failed rows get NaN.
/// `first_bad` receives the first failed index, or `n` on success. Boundary errors leave
/// results and `first_bad` unchanged. See `docs/c-api.md` for the calling convention.
///
/// # Safety
/// Nonempty buffers must be live, aligned, and disjoint. Inputs contain `n` doubles.
/// Outputs contain `n` doubles. `first_bad` points to exclusive live storage.
/// `detail` is null or points to exclusive storage disjoint from all buffers.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_reciprocal_center_batch;
/// let mut first = usize::MAX;
/// // SAFETY: data buffers are empty and first is live, exclusive storage.
/// let status = unsafe { rm_fftlog_reciprocal_center_batch(core::ptr::null(), core::ptr::null(), 0, core::ptr::null_mut(), &raw mut first, core::ptr::null_mut()) };
/// assert_eq!(status, 0);
/// assert_eq!(first, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_reciprocal_center_batch(
    center: *const f64,
    offset: *const f64,
    n: usize,
    out: *mut f64,
    first_bad: *mut usize,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        disjoint(&[
            region(center, n, "center")?,
            region(offset, n, "offset")?,
            region(out, n, "out")?,
            region(first_bad, 1, "first_bad")?,
            region(detail, usize::from(!detail.is_null()), "detail")?,
        ])?;
        // SAFETY: center has a checked, disjoint range and live storage by contract.
        let center = unsafe { input(center, n) };
        // SAFETY: offset has a checked, disjoint range and live storage by contract.
        let offset = unsafe { input(offset, n) };
        // SAFETY: out has a checked, disjoint range and live storage by contract.
        let out = unsafe { output(out, n) };
        let fault = math::batch::reciprocal_center_batch(center, offset, out).map_err(error)?;
        // SAFETY: first_bad has a checked, disjoint range and exclusive storage.
        unsafe { first_bad.write(fault.map_or(n, |(index, _)| index)) };
        fault.map_or(Ok(()), |(_, value)| Err(error(value)))
    };
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe { finish(detail, call) }
}

/// Run `low_ringing_offset` for `n` rows without allocation.
///
/// Returns the first scalar error status after processing every row. Failed rows get NaN.
/// `first_bad` receives the first failed index, or `n` on success. Boundary errors leave
/// results and `first_bad` unchanged. See `docs/c-api.md` for the calling convention.
///
/// # Safety
/// Nonempty buffers must be live, aligned, and disjoint. Inputs contain `n` doubles.
/// Outputs contain `n` doubles. `first_bad` points to exclusive live storage.
/// `detail` is null or points to exclusive storage disjoint from all buffers.
///
/// # Example
/// ```
/// use ricemath_fftlog_capi::rm_fftlog_low_ringing_offset_batch;
/// let mut first = usize::MAX;
/// // SAFETY: data buffers are empty and first is live, exclusive storage.
/// let status = unsafe { rm_fftlog_low_ringing_offset_batch(core::ptr::null(), core::ptr::null(), core::ptr::null(), core::ptr::null(), 0, core::ptr::null_mut(), &raw mut first, core::ptr::null_mut()) };
/// assert_eq!(status, 0);
/// assert_eq!(first, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_low_ringing_offset_batch(
    mu: *const f64,
    bias: *const f64,
    dln: *const f64,
    initial: *const f64,
    n: usize,
    out: *mut f64,
    first_bad: *mut usize,
    detail: *mut Detail,
) -> i32 {
    let call = || {
        disjoint(&[
            region(mu, n, "mu")?,
            region(bias, n, "bias")?,
            region(dln, n, "dln")?,
            region(initial, n, "initial")?,
            region(out, n, "out")?,
            region(first_bad, 1, "first_bad")?,
            region(detail, usize::from(!detail.is_null()), "detail")?,
        ])?;
        // SAFETY: mu has a checked, disjoint range and live storage by contract.
        let mu = unsafe { input(mu, n) };
        // SAFETY: bias has a checked, disjoint range and live storage by contract.
        let bias = unsafe { input(bias, n) };
        // SAFETY: dln has a checked, disjoint range and live storage by contract.
        let dln = unsafe { input(dln, n) };
        // SAFETY: initial has a checked, disjoint range and live storage by contract.
        let initial = unsafe { input(initial, n) };
        // SAFETY: out has a checked, disjoint range and live storage by contract.
        let out = unsafe { output(out, n) };
        let fault =
            math::batch::low_ringing_offset_batch(mu, bias, dln, initial, out).map_err(error)?;
        // SAFETY: first_bad has a checked, disjoint range and exclusive storage.
        unsafe { first_bad.write(fault.map_or(n, |(index, _)| index)) };
        fault.map_or(Ok(()), |(_, value)| Err(error(value)))
    };
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe { finish(detail, call) }
}
