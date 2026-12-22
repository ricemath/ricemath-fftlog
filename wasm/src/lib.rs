//! WebAssembly exports with plain numbers and caller-chosen buffers.
//!
//! The JavaScript side calls `rm_alloc` for each buffer and `rm_free` after the call.
//! A buffer holds `f64` items. Each function returns 0 on success. On error it returns
//! the kind and fills the detail buffer (`DETAIL_ITEMS` items): bytes 0 to 8 hold the kind
//! (little endian), bytes 8 to 40 the argument name and bytes 40 to 120 the reason, both
//! zero terminated. Only `f64` is exported.

use core::slice;
use ricemath_fftlog::{self as math, Complex, Error};

/// Number of `f64` items in a detail buffer.
pub const DETAIL_ITEMS: usize = 15;

const KIND_INPUT: i32 = 1;
const KIND_LENGTH: i32 = 2;
const KIND_OVERFLOW: i32 = 3;
const KIND_OTHER: i32 = 5;

#[derive(Debug)]
struct Fault {
    kind: i32,
    argument: &'static str,
    reason: &'static str,
}

fn fault(kind: i32, argument: &'static str, reason: &'static str) -> Fault {
    Fault {
        kind,
        argument,
        reason,
    }
}

fn convert(e: Error) -> Fault {
    match e {
        Error::InvalidInput { name, reason } => fault(KIND_INPUT, name, reason),
        Error::Length { name, .. } => fault(KIND_LENGTH, name, "buffer is too short"),
        Error::Overflow { function } => fault(KIND_OVERFLOW, function, "value does not fit"),
        _ => fault(KIND_OTHER, "internal", "unexpected Rust error"),
    }
}

/// Write the detail buffer and return the kind.
unsafe fn finish(detail: *mut f64, result: Result<(), Fault>) -> i32 {
    let value = match result {
        Ok(()) => return 0,
        Err(f) => f,
    };
    if !detail.is_null() {
        // SAFETY: the caller gives a live buffer of DETAIL_ITEMS items from `rm_alloc`.
        let bytes = unsafe { slice::from_raw_parts_mut(detail.cast::<u8>(), DETAIL_ITEMS * 8) };
        bytes.fill(0);
        for (dst, src) in bytes.iter_mut().zip(i64::from(value.kind).to_le_bytes()) {
            *dst = src;
        }
        for (dst, src) in bytes
            .iter_mut()
            .skip(8)
            .take(31)
            .zip(value.argument.bytes())
        {
            *dst = src;
        }
        for (dst, src) in bytes.iter_mut().skip(40).take(79).zip(value.reason.bytes()) {
            *dst = src;
        }
    }
    value.kind
}

/// Give a zeroed buffer of `items` f64 values. Never null; 8-byte aligned.
#[unsafe(no_mangle)]
pub extern "C" fn rm_alloc(items: usize) -> *mut f64 {
    let boxed = vec![0.0_f64; items.max(1)].into_boxed_slice();
    Box::into_raw(boxed).cast::<f64>()
}

/// Free a buffer from `rm_alloc` with the same `items`.
///
/// # Safety
/// `ptr` and `items` must come from one call of `rm_alloc` that is not yet freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_free(ptr: *mut f64, items: usize) {
    if ptr.is_null() {
        return;
    }
    // The pair came from `rm_alloc`, which made a boxed slice of `items.max(1)` items.
    let raw = core::ptr::slice_from_raw_parts_mut(ptr, items.max(1));
    // SAFETY: same pair; the box owns the buffer again and drops it.
    drop(unsafe { Box::from_raw(raw) });
}

unsafe fn view<'a>(ptr: *const f64, items: usize) -> &'a [f64] {
    // SAFETY: the caller gives a live buffer of `items` items from `rm_alloc`.
    unsafe { slice::from_raw_parts(ptr, items) }
}

unsafe fn view_mut<'a>(ptr: *mut f64, items: usize) -> &'a mut [f64] {
    // SAFETY: the caller gives an exclusive live buffer of `items` items from `rm_alloc`.
    unsafe { slice::from_raw_parts_mut(ptr, items) }
}

/// Build a complex number: writes `[re, im]` to `out` (2 items).
///
/// # Safety
/// `out` has 2 items, `detail` has `DETAIL_ITEMS` items or is null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_complex_new(re: f64, im: f64, out: *mut f64, detail: *mut f64) -> i32 {
    let c = Complex::new(re, im);
    // SAFETY: out has 2 items.
    unsafe { view_mut(out, 2) }.copy_from_slice(&[c.re, c.im]);
    // SAFETY: detail contract.
    unsafe { finish(detail, Ok(())) }
}

/// Complex log-gamma: writes `[re, im]` to `out` (2 items).
///
/// # Safety
/// `out` has 2 items, `detail` has `DETAIL_ITEMS` items or is null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_ln_gamma(re: f64, im: f64, out: *mut f64, detail: *mut f64) -> i32 {
    let result = math::ln_gamma(Complex::new(re, im))
        .map_err(convert)
        .map(|v| {
            // SAFETY: out has 2 items.
            unsafe { view_mut(out, 2) }.copy_from_slice(&[v.re, v.im]);
        });
    // SAFETY: detail contract.
    unsafe { finish(detail, result) }
}

/// Reciprocal center: writes 1 item to `out`.
///
/// # Safety
/// `out` has 1 item, `detail` has `DETAIL_ITEMS` items or is null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_reciprocal_center(
    center: f64,
    offset: f64,
    out: *mut f64,
    detail: *mut f64,
) -> i32 {
    let result = math::reciprocal_center(center, offset)
        .map_err(convert)
        .map(|v| {
            // SAFETY: out has 1 item.
            if let Some(slot) = unsafe { view_mut(out, 1) }.first_mut() {
                *slot = v;
            }
        });
    // SAFETY: detail contract.
    unsafe { finish(detail, result) }
}

/// Low-ringing offset: writes 1 item to `out`.
///
/// # Safety
/// `out` has 1 item, `detail` has `DETAIL_ITEMS` items or is null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_low_ringing_offset(
    mu: f64,
    bias: f64,
    dln: f64,
    initial: f64,
    out: *mut f64,
    detail: *mut f64,
) -> i32 {
    let result = math::low_ringing_offset(mu, bias, dln, initial)
        .map_err(convert)
        .map(|v| {
            // SAFETY: out has 1 item.
            if let Some(slot) = unsafe { view_mut(out, 1) }.first_mut() {
                *slot = v;
            }
        });
    // SAFETY: detail contract.
    unsafe { finish(detail, result) }
}

/// Scratch length: writes the length to `out` as 8 little-endian bytes (a u64).
///
/// # Safety
/// `out` has 1 item, `detail` has `DETAIL_ITEMS` items or is null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fht_scratch_len(n: usize, out: *mut f64, detail: *mut f64) -> i32 {
    let result = math::fht_scratch_len(n)
        .ok_or_else(|| fault(KIND_OVERFLOW, "n", "scratch size does not fit"))
        .map(|v| {
            // SAFETY: out has 1 item, that is 8 bytes.
            let bytes = unsafe { slice::from_raw_parts_mut(out.cast::<u8>(), 8) };
            bytes.copy_from_slice(&u64::try_from(v).unwrap_or(u64::MAX).to_le_bytes());
        });
    // SAFETY: detail contract.
    unsafe { finish(detail, result) }
}

/// Logarithmic grid: writes `n` items to `out`.
///
/// # Safety
/// `out` has `n` items, `detail` has `DETAIL_ITEMS` items or is null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_log_grid(
    center: f64,
    dln: f64,
    out: *mut f64,
    n: usize,
    detail: *mut f64,
) -> i32 {
    // SAFETY: out has n items.
    let o = unsafe { view_mut(out, n) };
    let result = math::log_grid(center, dln, o).map_err(convert);
    // SAFETY: detail contract.
    unsafe { finish(detail, result) }
}

/// Coefficients: writes `n / 2 + 1` complex items (interleaved re, im) to `out`.
///
/// # Safety
/// `out` has `2 * (n / 2 + 1)` items, `detail` has `DETAIL_ITEMS` items or is null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_coefficients(
    mu: f64,
    bias: f64,
    n: usize,
    dln: f64,
    offset: f64,
    out: *mut f64,
    detail: *mut f64,
) -> i32 {
    let needed = n / 2 + 1;
    let mut tmp = vec![Complex::ZERO; needed];
    let result = math::coefficients(mu, bias, n, dln, offset, &mut tmp)
        .map_err(convert)
        .map(|()| {
            // SAFETY: out has 2 * needed items.
            let o = unsafe { view_mut(out, 2 * needed) };
            for (dst, src) in o.as_chunks_mut::<2>().0.iter_mut().zip(&tmp) {
                *dst = [src.re, src.im];
            }
        });
    // SAFETY: detail contract.
    unsafe { finish(detail, result) }
}

fn transform(inverse: bool, a: &[f64], params: [f64; 4], out: &mut [f64]) -> Result<(), Fault> {
    // An empty scratch for a length without a size: the core function reports the rule.
    let len = math::fht_scratch_len(a.len()).unwrap_or(0);
    let mut scratch = vec![Complex::ZERO; len];
    let [mu, dln, offset, bias] = params;
    let mut tmp = vec![0.0; a.len()];
    if inverse {
        math::ifht(a, mu, dln, offset, bias, &mut tmp, &mut scratch)
    } else {
        math::fht(a, mu, dln, offset, bias, &mut tmp, &mut scratch)
    }
    .map_err(convert)?;
    out.copy_from_slice(&tmp);
    Ok(())
}

/// Forward transform of `n` items from `a` into `out`. `params` order of the C names.
///
/// # Safety
/// `a` and `out` have `n` items, `detail` has `DETAIL_ITEMS` items or is null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_fht(
    a: *const f64,
    n: usize,
    mu: f64,
    dln: f64,
    offset: f64,
    bias: f64,
    out: *mut f64,
    detail: *mut f64,
) -> i32 {
    // SAFETY: a has n items.
    let a = unsafe { view(a, n) };
    // SAFETY: out has n items.
    let out = unsafe { view_mut(out, n) };
    let result = transform(false, a, [mu, dln, offset, bias], out);
    // SAFETY: detail contract.
    unsafe { finish(detail, result) }
}

/// Inverse transform of `n` items from `a` into `out`.
///
/// # Safety
/// `a` and `out` have `n` items, `detail` has `DETAIL_ITEMS` items or is null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_ifht(
    a: *const f64,
    n: usize,
    mu: f64,
    dln: f64,
    offset: f64,
    bias: f64,
    out: *mut f64,
    detail: *mut f64,
) -> i32 {
    // SAFETY: a has n items.
    let a = unsafe { view(a, n) };
    // SAFETY: out has n items.
    let out = unsafe { view_mut(out, n) };
    let result = transform(true, a, [mu, dln, offset, bias], out);
    // SAFETY: detail contract.
    unsafe { finish(detail, result) }
}
