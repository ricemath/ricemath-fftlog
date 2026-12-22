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

use core::{mem, ptr, slice};
use ricemath_fftlog::{self as math, Complex, Error, Float};
use std::panic::{AssertUnwindSafe, catch_unwind};

/// Fixed-size error text. Each byte array is UTF-8 with a trailing zero.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Detail {
    /// Zero for success; otherwise the status kind.
    pub kind: i32,
    /// Argument or function name, zero terminated.
    pub argument: [u8; 32],
    /// Input rule, zero terminated.
    pub reason: [u8; 128],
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
    if start % mem::align_of::<T>() != 0 {
        return Err(fault(1, name, "pointer is not aligned"));
    }
    let bytes = len
        .checked_mul(mem::size_of::<T>())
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
/// Nonempty buffers must be live and aligned. All buffers, including `detail`,
/// must be disjoint. `detail` may be null. Work buffers may change on error.
///
/// # Example
/// ```
/// # use ricemath_fftlog_capi::rm_fftlog_fht_scratch_len;
/// let mut size = 0;
/// // SAFETY: size is live and exclusive; detail is null.
/// assert_eq!(unsafe { rm_fftlog_fht_scratch_len(2, &mut size, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_ln_gamma(
    z: Complex<f64>,
    out: *mut Complex<f64>,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe {
        finish(detail, || {
            region(out, 1, "out")?;
            let value = math::ln_gamma(z).map_err(error)?;
            // SAFETY: out is live and exclusive by contract; its range was checked.
            unsafe {
                out.write(value);
            }
            Ok(())
        })
    }
}

/// Return exp(offset) / center.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// Nonempty buffers must be live and aligned. All buffers, including `detail`,
/// must be disjoint. `detail` may be null. Work buffers may change on error.
///
/// # Example
/// ```
/// # use ricemath_fftlog_capi::rm_fftlog_fht_scratch_len;
/// let mut size = 0;
/// // SAFETY: size is live and exclusive; detail is null.
/// assert_eq!(unsafe { rm_fftlog_fht_scratch_len(2, &mut size, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_reciprocal_center(
    center: f64,
    offset: f64,
    out: *mut f64,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe {
        finish(detail, || {
            region(out, 1, "out")?;
            let value = math::reciprocal_center(center, offset).map_err(error)?;
            // SAFETY: out is live and exclusive by contract; its range was checked.
            unsafe {
                out.write(value);
            }
            Ok(())
        })
    }
}

/// Return the nearest low-ringing offset.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// Nonempty buffers must be live and aligned. All buffers, including `detail`,
/// must be disjoint. `detail` may be null. Work buffers may change on error.
///
/// # Example
/// ```
/// # use ricemath_fftlog_capi::rm_fftlog_fht_scratch_len;
/// let mut size = 0;
/// // SAFETY: size is live and exclusive; detail is null.
/// assert_eq!(unsafe { rm_fftlog_fht_scratch_len(2, &mut size, core::ptr::null_mut()) }, 0);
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
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe {
        finish(detail, || {
            region(out, 1, "out")?;
            let value = math::low_ringing_offset(mu, bias, dln, initial).map_err(error)?;
            // SAFETY: out is live and exclusive by contract; its range was checked.
            unsafe {
                out.write(value);
            }
            Ok(())
        })
    }
}

/// Return the required complex work length.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// Nonempty buffers must be live and aligned. All buffers, including `detail`,
/// must be disjoint. `detail` may be null. Work buffers may change on error.
///
/// # Example
/// ```
/// # use ricemath_fftlog_capi::rm_fftlog_fht_scratch_len;
/// let mut size = 0;
/// // SAFETY: size is live and exclusive; detail is null.
/// assert_eq!(unsafe { rm_fftlog_fht_scratch_len(2, &mut size, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_fht_scratch_len(
    n: usize,
    out: *mut usize,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe {
        finish(detail, || {
            region(out, 1, "out")?;
            let value = math::fht_scratch_len(n)
                .ok_or_else(|| fault(3, "n", "scratch size does not fit"))?;
            // SAFETY: out is live and exclusive by contract; its range was checked.
            unsafe {
                out.write(value);
            }
            Ok(())
        })
    }
}

/// Construct a complex number.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// Nonempty buffers must be live and aligned. All buffers, including `detail`,
/// must be disjoint. `detail` may be null. Work buffers may change on error.
///
/// # Example
/// ```
/// # use ricemath_fftlog_capi::rm_fftlog_fht_scratch_len;
/// let mut size = 0;
/// // SAFETY: size is live and exclusive; detail is null.
/// assert_eq!(unsafe { rm_fftlog_fht_scratch_len(2, &mut size, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_new(
    re: f64,
    im: f64,
    out: *mut Complex<f64>,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe {
        finish(detail, || {
            region(out, 1, "out")?;
            let value = Complex::new(re, im);
            // SAFETY: out is live and exclusive by contract; its range was checked.
            unsafe {
                out.write(value);
            }
            Ok(())
        })
    }
}

/// Apply the Float::from_f64 rule, including IEEE nonfinite results.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// Nonempty buffers must be live and aligned. All buffers, including `detail`,
/// must be disjoint. `detail` may be null. Work buffers may change on error.
///
/// # Example
/// ```
/// # use ricemath_fftlog_capi::rm_fftlog_fht_scratch_len;
/// let mut size = 0;
/// // SAFETY: size is live and exclusive; detail is null.
/// assert_eq!(unsafe { rm_fftlog_fht_scratch_len(2, &mut size, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_from_f64(v: f64, out: *mut f64, detail: *mut Detail) -> i32 {
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe {
        finish(detail, || {
            region(out, 1, "out")?;
            let value = <f64 as Float>::from_f64(v);
            // SAFETY: out is live and exclusive by contract; its range was checked.
            unsafe {
                out.write(value);
            }
            Ok(())
        })
    }
}

/// Apply the Float::to_f64 rule, including IEEE nonfinite results.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// Nonempty buffers must be live and aligned. All buffers, including `detail`,
/// must be disjoint. `detail` may be null. Work buffers may change on error.
///
/// # Example
/// ```
/// # use ricemath_fftlog_capi::rm_fftlog_fht_scratch_len;
/// let mut size = 0;
/// // SAFETY: size is live and exclusive; detail is null.
/// assert_eq!(unsafe { rm_fftlog_fht_scratch_len(2, &mut size, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_to_f64(v: f64, out: *mut f64, detail: *mut Detail) -> i32 {
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe {
        finish(detail, || {
            region(out, 1, "out")?;
            let value = Float::to_f64(v);
            // SAFETY: out is live and exclusive by contract; its range was checked.
            unsafe {
                out.write(value);
            }
            Ok(())
        })
    }
}

/// Apply the Float::is_finite rule, including IEEE nonfinite results.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// Nonempty buffers must be live and aligned. All buffers, including `detail`,
/// must be disjoint. `detail` may be null. Work buffers may change on error.
///
/// # Example
/// ```
/// # use ricemath_fftlog_capi::rm_fftlog_fht_scratch_len;
/// let mut size = 0;
/// // SAFETY: size is live and exclusive; detail is null.
/// assert_eq!(unsafe { rm_fftlog_fht_scratch_len(2, &mut size, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_is_finite(v: f64, out: *mut i32, detail: *mut Detail) -> i32 {
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe {
        finish(detail, || {
            region(out, 1, "out")?;
            let value = i32::from(Float::is_finite(v));
            // SAFETY: out is live and exclusive by contract; its range was checked.
            unsafe {
                out.write(value);
            }
            Ok(())
        })
    }
}

/// Apply the Float::ln rule, including IEEE nonfinite results.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// Nonempty buffers must be live and aligned. All buffers, including `detail`,
/// must be disjoint. `detail` may be null. Work buffers may change on error.
///
/// # Example
/// ```
/// # use ricemath_fftlog_capi::rm_fftlog_fht_scratch_len;
/// let mut size = 0;
/// // SAFETY: size is live and exclusive; detail is null.
/// assert_eq!(unsafe { rm_fftlog_fht_scratch_len(2, &mut size, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_ln(v: f64, out: *mut f64, detail: *mut Detail) -> i32 {
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe {
        finish(detail, || {
            region(out, 1, "out")?;
            let value = Float::ln(v);
            // SAFETY: out is live and exclusive by contract; its range was checked.
            unsafe {
                out.write(value);
            }
            Ok(())
        })
    }
}

/// Apply the Float::atan2 rule, including IEEE nonfinite results.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// Nonempty buffers must be live and aligned. All buffers, including `detail`,
/// must be disjoint. `detail` may be null. Work buffers may change on error.
///
/// # Example
/// ```
/// # use ricemath_fftlog_capi::rm_fftlog_fht_scratch_len;
/// let mut size = 0;
/// // SAFETY: size is live and exclusive; detail is null.
/// assert_eq!(unsafe { rm_fftlog_fht_scratch_len(2, &mut size, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_atan2(
    v: f64,
    x: f64,
    out: *mut f64,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe {
        finish(detail, || {
            region(out, 1, "out")?;
            let value = Float::atan2(v, x);
            // SAFETY: out is live and exclusive by contract; its range was checked.
            unsafe {
                out.write(value);
            }
            Ok(())
        })
    }
}

/// Apply the Float::hypot rule, including IEEE nonfinite results.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// Nonempty buffers must be live and aligned. All buffers, including `detail`,
/// must be disjoint. `detail` may be null. Work buffers may change on error.
///
/// # Example
/// ```
/// # use ricemath_fftlog_capi::rm_fftlog_fht_scratch_len;
/// let mut size = 0;
/// // SAFETY: size is live and exclusive; detail is null.
/// assert_eq!(unsafe { rm_fftlog_fht_scratch_len(2, &mut size, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_hypot(
    v: f64,
    y: f64,
    out: *mut f64,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe {
        finish(detail, || {
            region(out, 1, "out")?;
            let value = Float::hypot(v, y);
            // SAFETY: out is live and exclusive by contract; its range was checked.
            unsafe {
                out.write(value);
            }
            Ok(())
        })
    }
}

/// Write center * exp((j - (n - 1) / 2) * dln).
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// Nonempty buffers must be live and aligned. All buffers, including `detail`,
/// must be disjoint. `detail` may be null. Work buffers may change on error.
///
/// # Example
/// ```
/// # use ricemath_fftlog_capi::rm_fftlog_fht_scratch_len;
/// let mut size = 0;
/// // SAFETY: size is live and exclusive; detail is null.
/// assert_eq!(unsafe { rm_fftlog_fht_scratch_len(2, &mut size, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_log_grid(
    center: f64,
    dln: f64,
    out: *mut f64,
    out_len: usize,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe {
        finish(detail, || {
            region(out, out_len, "out")?;
            // SAFETY: out is live and exclusive by contract; its range was checked.
            let out = unsafe { output(out, out_len) };
            math::log_grid(center, dln, out).map_err(error)
        })
    }
}

/// Write n / 2 + 1 coefficients. Work needs at least that many complex items.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// Nonempty buffers must be live and aligned. All buffers, including `detail`,
/// must be disjoint. `detail` may be null. Work buffers may change on error.
///
/// # Example
/// ```
/// # use ricemath_fftlog_capi::rm_fftlog_fht_scratch_len;
/// let mut size = 0;
/// // SAFETY: size is live and exclusive; detail is null.
/// assert_eq!(unsafe { rm_fftlog_fht_scratch_len(2, &mut size, core::ptr::null_mut()) }, 0);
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
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe {
        finish(detail, || {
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
        })
    }
}

/// Compute the forward logarithmic Hankel transform.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// Nonempty buffers must be live and aligned. All buffers, including `detail`,
/// must be disjoint. `detail` may be null. Work buffers may change on error.
///
/// # Example
/// ```
/// # use ricemath_fftlog_capi::rm_fftlog_fht_scratch_len;
/// let mut size = 0;
/// // SAFETY: size is live and exclusive; detail is null.
/// assert_eq!(unsafe { rm_fftlog_fht_scratch_len(2, &mut size, core::ptr::null_mut()) }, 0);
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
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe {
        finish(detail, || {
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
        })
    }
}

/// Compute the inverse logarithmic Hankel transform.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// Nonempty buffers must be live and aligned. All buffers, including `detail`,
/// must be disjoint. `detail` may be null. Work buffers may change on error.
///
/// # Example
/// ```
/// # use ricemath_fftlog_capi::rm_fftlog_fht_scratch_len;
/// let mut size = 0;
/// // SAFETY: size is live and exclusive; detail is null.
/// assert_eq!(unsafe { rm_fftlog_fht_scratch_len(2, &mut size, core::ptr::null_mut()) }, 0);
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
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe {
        finish(detail, || {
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
        })
    }
}

/// Compute the complex natural log of gamma.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// Nonempty buffers must be live and aligned. All buffers, including `detail`,
/// must be disjoint. `detail` may be null. Work buffers may change on error.
///
/// # Example
/// ```
/// # use ricemath_fftlog_capi::rm_fftlog_fht_scratch_len;
/// let mut size = 0;
/// // SAFETY: size is live and exclusive; detail is null.
/// assert_eq!(unsafe { rm_fftlog_fht_scratch_len(2, &mut size, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_ln_gamma_f32(
    z: Complex<f32>,
    out: *mut Complex<f32>,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe {
        finish(detail, || {
            region(out, 1, "out")?;
            let value = math::ln_gamma(z).map_err(error)?;
            // SAFETY: out is live and exclusive by contract; its range was checked.
            unsafe {
                out.write(value);
            }
            Ok(())
        })
    }
}

/// Return exp(offset) / center.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// Nonempty buffers must be live and aligned. All buffers, including `detail`,
/// must be disjoint. `detail` may be null. Work buffers may change on error.
///
/// # Example
/// ```
/// # use ricemath_fftlog_capi::rm_fftlog_fht_scratch_len;
/// let mut size = 0;
/// // SAFETY: size is live and exclusive; detail is null.
/// assert_eq!(unsafe { rm_fftlog_fht_scratch_len(2, &mut size, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_reciprocal_center_f32(
    center: f32,
    offset: f32,
    out: *mut f32,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe {
        finish(detail, || {
            region(out, 1, "out")?;
            let value = math::reciprocal_center(center, offset).map_err(error)?;
            // SAFETY: out is live and exclusive by contract; its range was checked.
            unsafe {
                out.write(value);
            }
            Ok(())
        })
    }
}

/// Return the nearest low-ringing offset.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// Nonempty buffers must be live and aligned. All buffers, including `detail`,
/// must be disjoint. `detail` may be null. Work buffers may change on error.
///
/// # Example
/// ```
/// # use ricemath_fftlog_capi::rm_fftlog_fht_scratch_len;
/// let mut size = 0;
/// // SAFETY: size is live and exclusive; detail is null.
/// assert_eq!(unsafe { rm_fftlog_fht_scratch_len(2, &mut size, core::ptr::null_mut()) }, 0);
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
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe {
        finish(detail, || {
            region(out, 1, "out")?;
            let value = math::low_ringing_offset(mu, bias, dln, initial).map_err(error)?;
            // SAFETY: out is live and exclusive by contract; its range was checked.
            unsafe {
                out.write(value);
            }
            Ok(())
        })
    }
}

/// Return the required complex work length.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// Nonempty buffers must be live and aligned. All buffers, including `detail`,
/// must be disjoint. `detail` may be null. Work buffers may change on error.
///
/// # Example
/// ```
/// # use ricemath_fftlog_capi::rm_fftlog_fht_scratch_len;
/// let mut size = 0;
/// // SAFETY: size is live and exclusive; detail is null.
/// assert_eq!(unsafe { rm_fftlog_fht_scratch_len(2, &mut size, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_fht_scratch_len_f32(
    n: usize,
    out: *mut usize,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe {
        finish(detail, || {
            region(out, 1, "out")?;
            let value = math::fht_scratch_len(n)
                .ok_or_else(|| fault(3, "n", "scratch size does not fit"))?;
            // SAFETY: out is live and exclusive by contract; its range was checked.
            unsafe {
                out.write(value);
            }
            Ok(())
        })
    }
}

/// Construct a complex number.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// Nonempty buffers must be live and aligned. All buffers, including `detail`,
/// must be disjoint. `detail` may be null. Work buffers may change on error.
///
/// # Example
/// ```
/// # use ricemath_fftlog_capi::rm_fftlog_fht_scratch_len;
/// let mut size = 0;
/// // SAFETY: size is live and exclusive; detail is null.
/// assert_eq!(unsafe { rm_fftlog_fht_scratch_len(2, &mut size, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_new_f32(
    re: f32,
    im: f32,
    out: *mut Complex<f32>,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe {
        finish(detail, || {
            region(out, 1, "out")?;
            let value = Complex::new(re, im);
            // SAFETY: out is live and exclusive by contract; its range was checked.
            unsafe {
                out.write(value);
            }
            Ok(())
        })
    }
}

/// Apply the Float::from_f64 rule, including IEEE nonfinite results.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// Nonempty buffers must be live and aligned. All buffers, including `detail`,
/// must be disjoint. `detail` may be null. Work buffers may change on error.
///
/// # Example
/// ```
/// # use ricemath_fftlog_capi::rm_fftlog_fht_scratch_len;
/// let mut size = 0;
/// // SAFETY: size is live and exclusive; detail is null.
/// assert_eq!(unsafe { rm_fftlog_fht_scratch_len(2, &mut size, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_from_f64_f32(v: f64, out: *mut f32, detail: *mut Detail) -> i32 {
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe {
        finish(detail, || {
            region(out, 1, "out")?;
            let value = <f32 as Float>::from_f64(v);
            // SAFETY: out is live and exclusive by contract; its range was checked.
            unsafe {
                out.write(value);
            }
            Ok(())
        })
    }
}

/// Apply the Float::to_f64 rule, including IEEE nonfinite results.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// Nonempty buffers must be live and aligned. All buffers, including `detail`,
/// must be disjoint. `detail` may be null. Work buffers may change on error.
///
/// # Example
/// ```
/// # use ricemath_fftlog_capi::rm_fftlog_fht_scratch_len;
/// let mut size = 0;
/// // SAFETY: size is live and exclusive; detail is null.
/// assert_eq!(unsafe { rm_fftlog_fht_scratch_len(2, &mut size, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_to_f64_f32(v: f32, out: *mut f64, detail: *mut Detail) -> i32 {
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe {
        finish(detail, || {
            region(out, 1, "out")?;
            let value = Float::to_f64(v);
            // SAFETY: out is live and exclusive by contract; its range was checked.
            unsafe {
                out.write(value);
            }
            Ok(())
        })
    }
}

/// Apply the Float::is_finite rule, including IEEE nonfinite results.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// Nonempty buffers must be live and aligned. All buffers, including `detail`,
/// must be disjoint. `detail` may be null. Work buffers may change on error.
///
/// # Example
/// ```
/// # use ricemath_fftlog_capi::rm_fftlog_fht_scratch_len;
/// let mut size = 0;
/// // SAFETY: size is live and exclusive; detail is null.
/// assert_eq!(unsafe { rm_fftlog_fht_scratch_len(2, &mut size, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_is_finite_f32(
    v: f32,
    out: *mut i32,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe {
        finish(detail, || {
            region(out, 1, "out")?;
            let value = i32::from(Float::is_finite(v));
            // SAFETY: out is live and exclusive by contract; its range was checked.
            unsafe {
                out.write(value);
            }
            Ok(())
        })
    }
}

/// Apply the Float::ln rule, including IEEE nonfinite results.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// Nonempty buffers must be live and aligned. All buffers, including `detail`,
/// must be disjoint. `detail` may be null. Work buffers may change on error.
///
/// # Example
/// ```
/// # use ricemath_fftlog_capi::rm_fftlog_fht_scratch_len;
/// let mut size = 0;
/// // SAFETY: size is live and exclusive; detail is null.
/// assert_eq!(unsafe { rm_fftlog_fht_scratch_len(2, &mut size, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_ln_f32(v: f32, out: *mut f32, detail: *mut Detail) -> i32 {
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe {
        finish(detail, || {
            region(out, 1, "out")?;
            let value = Float::ln(v);
            // SAFETY: out is live and exclusive by contract; its range was checked.
            unsafe {
                out.write(value);
            }
            Ok(())
        })
    }
}

/// Apply the Float::atan2 rule, including IEEE nonfinite results.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// Nonempty buffers must be live and aligned. All buffers, including `detail`,
/// must be disjoint. `detail` may be null. Work buffers may change on error.
///
/// # Example
/// ```
/// # use ricemath_fftlog_capi::rm_fftlog_fht_scratch_len;
/// let mut size = 0;
/// // SAFETY: size is live and exclusive; detail is null.
/// assert_eq!(unsafe { rm_fftlog_fht_scratch_len(2, &mut size, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_atan2_f32(
    v: f32,
    x: f32,
    out: *mut f32,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe {
        finish(detail, || {
            region(out, 1, "out")?;
            let value = Float::atan2(v, x);
            // SAFETY: out is live and exclusive by contract; its range was checked.
            unsafe {
                out.write(value);
            }
            Ok(())
        })
    }
}

/// Apply the Float::hypot rule, including IEEE nonfinite results.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// Nonempty buffers must be live and aligned. All buffers, including `detail`,
/// must be disjoint. `detail` may be null. Work buffers may change on error.
///
/// # Example
/// ```
/// # use ricemath_fftlog_capi::rm_fftlog_fht_scratch_len;
/// let mut size = 0;
/// // SAFETY: size is live and exclusive; detail is null.
/// assert_eq!(unsafe { rm_fftlog_fht_scratch_len(2, &mut size, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_hypot_f32(
    v: f32,
    y: f32,
    out: *mut f32,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe {
        finish(detail, || {
            region(out, 1, "out")?;
            let value = Float::hypot(v, y);
            // SAFETY: out is live and exclusive by contract; its range was checked.
            unsafe {
                out.write(value);
            }
            Ok(())
        })
    }
}

/// Write center * exp((j - (n - 1) / 2) * dln).
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// Nonempty buffers must be live and aligned. All buffers, including `detail`,
/// must be disjoint. `detail` may be null. Work buffers may change on error.
///
/// # Example
/// ```
/// # use ricemath_fftlog_capi::rm_fftlog_fht_scratch_len;
/// let mut size = 0;
/// // SAFETY: size is live and exclusive; detail is null.
/// assert_eq!(unsafe { rm_fftlog_fht_scratch_len(2, &mut size, core::ptr::null_mut()) }, 0);
/// ```
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fftlog_log_grid_f32(
    center: f32,
    dln: f32,
    out: *mut f32,
    out_len: usize,
    detail: *mut Detail,
) -> i32 {
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe {
        finish(detail, || {
            region(out, out_len, "out")?;
            // SAFETY: out is live and exclusive by contract; its range was checked.
            let out = unsafe { output(out, out_len) };
            math::log_grid(center, dln, out).map_err(error)
        })
    }
}

/// Write n / 2 + 1 coefficients. Work needs at least that many complex items.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// Nonempty buffers must be live and aligned. All buffers, including `detail`,
/// must be disjoint. `detail` may be null. Work buffers may change on error.
///
/// # Example
/// ```
/// # use ricemath_fftlog_capi::rm_fftlog_fht_scratch_len;
/// let mut size = 0;
/// // SAFETY: size is live and exclusive; detail is null.
/// assert_eq!(unsafe { rm_fftlog_fht_scratch_len(2, &mut size, core::ptr::null_mut()) }, 0);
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
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe {
        finish(detail, || {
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
        })
    }
}

/// Compute the forward logarithmic Hankel transform.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// Nonempty buffers must be live and aligned. All buffers, including `detail`,
/// must be disjoint. `detail` may be null. Work buffers may change on error.
///
/// # Example
/// ```
/// # use ricemath_fftlog_capi::rm_fftlog_fht_scratch_len;
/// let mut size = 0;
/// // SAFETY: size is live and exclusive; detail is null.
/// assert_eq!(unsafe { rm_fftlog_fht_scratch_len(2, &mut size, core::ptr::null_mut()) }, 0);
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
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe {
        finish(detail, || {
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
        })
    }
}

/// Compute the inverse logarithmic Hankel transform.
///
/// Returns 0 on success or the status in `Detail`. Errors preserve result buffers.
/// See the tested crate example for the status and detail calling convention.
///
/// # Safety
/// Nonempty buffers must be live and aligned. All buffers, including `detail`,
/// must be disjoint. `detail` may be null. Work buffers may change on error.
///
/// # Example
/// ```
/// # use ricemath_fftlog_capi::rm_fftlog_fht_scratch_len;
/// let mut size = 0;
/// // SAFETY: size is live and exclusive; detail is null.
/// assert_eq!(unsafe { rm_fftlog_fht_scratch_len(2, &mut size, core::ptr::null_mut()) }, 0);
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
    // SAFETY: the caller supplies exclusive detail storage, or a null pointer.
    unsafe {
        finish(detail, || {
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
        })
    }
}
