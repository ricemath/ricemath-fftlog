//! Boundary errors, output preservation, and independent concurrent calls.
use core::ptr;
use ricemath_fftlog::{Complex, Error};
use ricemath_fftlog_capi::{
    Detail, rm_fftlog_fht, rm_fftlog_fht_scratch_len, rm_fftlog_ln_gamma, rm_fftlog_log_grid,
    rm_fftlog_reciprocal_center,
};

#[cfg(test)]
fn detail() -> Detail {
    Detail {
        kind: -1,
        argument: [0; 32],
        reason: [0; 80],
    }
}

#[test]
fn null_alignment_and_length_errors_do_not_write() {
    let mut d = detail();
    let mut size = 37;
    let mut out = [37.0; 3];
    assert_eq!(
        // SAFETY: null is rejected before use; d is live and exclusive.
        unsafe { rm_fftlog_log_grid(1.0, 0.25, ptr::null_mut(), 1, &raw mut d) },
        4
    );
    assert_eq!(d.kind, 4);
    assert_eq!(&d.argument[..4], b"out\0");
    assert_eq!(
        // SAFETY: an empty null slice is valid; d is live and exclusive.
        unsafe { rm_fftlog_log_grid(1.0, 0.25, ptr::null_mut(), 0, &raw mut d) },
        2
    );
    assert_eq!(d.kind, 2);
    assert_eq!(
        // SAFETY: huge length is rejected before dereferencing the live pointer.
        unsafe { rm_fftlog_log_grid(1.0, 0.25, out.as_mut_ptr(), usize::MAX, &raw mut d) },
        2
    );
    let mut bytes = [0_u8; 32];
    let address = bytes.as_mut_ptr().wrapping_add(1);
    let misaligned = if address.addr().trailing_zeros() >= 3 {
        address.wrapping_add(1)
    } else {
        address
    };
    assert_eq!(
        // SAFETY: the misaligned pointer is rejected before use; d is live.
        unsafe { rm_fftlog_log_grid(1.0, 0.25, misaligned.cast(), 1, &raw mut d) },
        1
    );
    assert_eq!(
        // SAFETY: size overflow is checked before output is written.
        unsafe { rm_fftlog_fht_scratch_len(usize::MAX, &raw mut size, &raw mut d) },
        3
    );
    assert_eq!(out, [37.0; 3]);
}

#[test]
fn rust_input_errors_return_the_same_detail_and_preserve_results() {
    let mut d = detail();
    for z in [
        Complex::new(0.0, 1.0),
        Complex::new(-1.0, 0.0),
        Complex::new(f64::NAN, 0.0),
        Complex::new(1.0, f64::INFINITY),
    ] {
        let mut out = Complex::new(37.0, 41.0);
        let Error::InvalidInput { name, reason } = ricemath_fftlog::ln_gamma(z).unwrap_err() else {
            panic!("wrong error")
        };
        // SAFETY: out and d are live, exclusive, and disjoint.
        assert_eq!(
            // SAFETY: out and d are live, exclusive, and disjoint.
            unsafe { rm_fftlog_ln_gamma(z, &raw mut out, &raw mut d) },
            1
        );
        assert_eq!(d.kind, 1);
        assert_eq!(&d.argument[..name.len()], name.as_bytes());
        assert_eq!(&d.reason[..reason.len()], reason.as_bytes());
        assert_eq!(out, Complex::new(37.0, 41.0));
    }
    let mut out = [37.0; 3];
    for (center, step) in [(-1.0, 0.25), (1.0, f64::NAN), (f64::MAX, 1000.0)] {
        // SAFETY: out and d are live, exclusive, and disjoint.
        let status =
            unsafe { rm_fftlog_log_grid(center, step, out.as_mut_ptr(), out.len(), &raw mut d) };
        assert!(status == 1 || status == 3);
        assert_eq!(out, [37.0; 3]);
    }
    let mut scalar = 37.0;
    assert_eq!(
        // SAFETY: scalar and d are live, exclusive, and disjoint.
        unsafe { rm_fftlog_reciprocal_center(1.0, 1000.0, &raw mut scalar, &raw mut d) },
        3
    );
    assert_eq!(scalar, 37.0);
}

#[test]
fn overlapping_and_short_transform_buffers_are_rejected() {
    let mut d = detail();
    let a = [1.0; 8];
    let mut out = [37.0; 8];
    let mut scratch = [Complex::ZERO; 13];
    for (out_len, scratch_len) in [(7, 13), (8, 12)] {
        assert_eq!(
            // SAFETY: buffers are live and disjoint; short lengths are rejected.
            unsafe {
                rm_fftlog_fht(
                    a.as_ptr(),
                    a.len(),
                    0.0,
                    0.25,
                    0.0,
                    0.0,
                    out.as_mut_ptr(),
                    out_len,
                    scratch.as_mut_ptr(),
                    scratch_len,
                    &raw mut d,
                )
            },
            2
        );
        assert_eq!(out, [37.0; 8]);
    }
    assert_eq!(
        // SAFETY: the overlap is rejected before any references are created.
        unsafe {
            rm_fftlog_fht(
                out.as_ptr(),
                out.len(),
                0.0,
                0.25,
                0.0,
                0.0,
                out.as_mut_ptr(),
                out.len(),
                scratch.as_mut_ptr(),
                scratch.len(),
                &raw mut d,
            )
        },
        1
    );
    assert_eq!(out, [37.0; 8]);
}

#[test]
fn four_threads_have_independent_results_and_details() {
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                for _ in 0..32 {
                    rust_input_errors_return_the_same_detail_and_preserve_results();
                    let mut out = [0.0; 3];
                    let mut d = detail();
                    assert_eq!(
                        // SAFETY: buffers are local to this thread and disjoint.
                        unsafe {
                            rm_fftlog_log_grid(2.0, 0.25, out.as_mut_ptr(), out.len(), &raw mut d)
                        },
                        0
                    );
                    assert_eq!(d.kind, 0);
                    assert_eq!(out[1].to_bits(), 2.0_f64.to_bits());
                }
            });
        }
    });
}

#[cfg(test)]
mod f64 {
    use core::ptr;
    use ricemath_fftlog::{self as math, Complex, Error};
    use ricemath_fftlog_capi::*;

    #[cfg(test)]
    fn check_error(status: i32, detail: Detail, expected: Error) {
        assert_eq!(status, detail.kind);
        let (kind, name, reason) = match expected {
            Error::InvalidInput { name, reason } => (1, name, reason),
            Error::Length { name, .. } => (2, name, "buffer is too short"),
            Error::Overflow { function } => (3, function, "value does not fit"),
            _ => panic!("unexpected error"),
        };
        assert_eq!(status, kind);
        assert_eq!(&detail.argument[..name.len()], name.as_bytes());
        assert_eq!(&detail.reason[..reason.len()], reason.as_bytes());
    }

    #[test]
    fn coefficient_errors_preserve_result_bits() {
        let mut out = [Complex::new(37.0, 41.0); 5];
        let before = out;
        let mut work = [Complex::ZERO; 5];
        let mut detail = super::detail();
        for (mu, bias, n, dln, offset, length) in [
            (f64::NAN, 0.0, 8, 0.25, 0.0, 5),
            (0.0, f64::INFINITY, 8, 0.25, 0.0, 5),
            (0.0, 0.0, 0, 0.25, 0.0, 5),
            (0.0, 0.0, 8, -0.25, 0.0, 5),
            (0.0, 0.0, 8, 0.25, f64::NAN, 5),
            (0.0, 0.0, 8, 0.25, 0.0, 4),
            (100.0, 60.0, 8, 0.00001, 0.0, 5),
        ] {
            let mut rust_out = before;
            let expected =
                math::coefficients(mu, bias, n, dln, offset, &mut rust_out[..length]).unwrap_err();
            // SAFETY: buffers are live and disjoint, with the stated sizes.
            let status = unsafe {
                rm_fftlog_coefficients(
                    mu,
                    bias,
                    n,
                    dln,
                    offset,
                    out.as_mut_ptr(),
                    length,
                    work.as_mut_ptr(),
                    work.len(),
                    &raw mut detail,
                )
            };
            check_error(status, detail, expected);
            assert_eq!(out, before);
        }
        // SAFETY: null work is rejected before use; out and detail are live.
        let status = unsafe {
            rm_fftlog_coefficients(
                0.0,
                0.0,
                8,
                0.25,
                0.0,
                out.as_mut_ptr(),
                out.len(),
                ptr::null_mut(),
                5,
                &raw mut detail,
            )
        };
        assert_eq!(status, 4);
        assert_eq!(out, before);
    }

    #[test]
    fn all_transform_parameter_errors_preserve_results() {
        let mut out = [37.0; 8];
        let a = [1.0; 8];
        let mut scratch = [Complex::ZERO; 13];
        let mut detail = super::detail();
        for inverse in [false, true] {
            let c_call = if inverse {
                rm_fftlog_ifht
            } else {
                rm_fftlog_fht
            };
            let rust_call = if inverse { math::ifht } else { math::fht };
            for (mu, dln, offset, bias) in [
                (f64::NAN, 0.25, 0.0, 0.0),
                (0.0, 0.0, 0.0, 0.0),
                (0.0, 0.25, f64::INFINITY, 0.0),
                (0.0, 0.25, 0.0, f64::NAN),
            ] {
                let mut rust_out = out;
                let expected =
                    rust_call(&a, mu, dln, offset, bias, &mut rust_out, &mut scratch).unwrap_err();
                // SAFETY: buffers are live, sized, and disjoint.
                let status = unsafe {
                    c_call(
                        a.as_ptr(),
                        a.len(),
                        mu,
                        dln,
                        offset,
                        bias,
                        out.as_mut_ptr(),
                        out.len(),
                        scratch.as_mut_ptr(),
                        scratch.len(),
                        &raw mut detail,
                    )
                };
                check_error(status, detail, expected);
                assert_eq!(out, [37.0; 8]);
            }
            // SAFETY: null input is rejected before use; output buffers are live and disjoint.
            let status = unsafe {
                c_call(
                    ptr::null(),
                    a.len(),
                    0.0,
                    0.25,
                    0.0,
                    0.0,
                    out.as_mut_ptr(),
                    out.len(),
                    scratch.as_mut_ptr(),
                    scratch.len(),
                    &raw mut detail,
                )
            };
            assert_eq!(status, 4);
            assert_eq!(out, [37.0; 8]);
        }
    }

    #[test]
    fn low_ringing_errors_match_rust() {
        let mut out = 37.0;
        let mut detail = super::detail();
        for (mu, bias, dln, initial) in [
            (f64::NAN, 0.0, 0.25, 0.0),
            (0.0, f64::NAN, 0.25, 0.0),
            (0.0, 0.0, 0.0, 0.0),
            (0.0, 0.0, 0.25, f64::NAN),
        ] {
            let expected = math::low_ringing_offset(mu, bias, dln, initial).unwrap_err();
            // SAFETY: out and detail are live, exclusive, and disjoint.
            let status = unsafe {
                rm_fftlog_low_ringing_offset(mu, bias, dln, initial, &raw mut out, &raw mut detail)
            };
            check_error(status, detail, expected);
            assert_eq!(out, 37.0);
        }
        // SAFETY: null result is rejected before use; detail is live and exclusive.
        let status = unsafe {
            rm_fftlog_low_ringing_offset(0.0, 0.0, 0.25, 0.0, ptr::null_mut(), &raw mut detail)
        };
        assert_eq!(status, 4);
    }
}

#[cfg(test)]
mod f32 {
    use core::ptr;
    use ricemath_fftlog::{self as math, Complex, Error};
    use ricemath_fftlog_capi::*;

    #[cfg(test)]
    fn check_error(status: i32, detail: Detail, expected: Error) {
        assert_eq!(status, detail.kind);
        let (kind, name, reason) = match expected {
            Error::InvalidInput { name, reason } => (1, name, reason),
            Error::Length { name, .. } => (2, name, "buffer is too short"),
            Error::Overflow { function } => (3, function, "value does not fit"),
            _ => panic!("unexpected error"),
        };
        assert_eq!(status, kind);
        assert_eq!(&detail.argument[..name.len()], name.as_bytes());
        assert_eq!(&detail.reason[..reason.len()], reason.as_bytes());
    }

    #[test]
    fn coefficient_errors_preserve_result_bits() {
        let mut out = [Complex::new(37.0, 41.0); 5];
        let before = out;
        let mut work = [Complex::ZERO; 5];
        let mut detail = super::detail();
        for (mu, bias, n, dln, offset, length) in [
            (f32::NAN, 0.0, 8, 0.25, 0.0, 5),
            (0.0, f32::INFINITY, 8, 0.25, 0.0, 5),
            (0.0, 0.0, 0, 0.25, 0.0, 5),
            (0.0, 0.0, 8, -0.25, 0.0, 5),
            (0.0, 0.0, 8, 0.25, f32::NAN, 5),
            (0.0, 0.0, 8, 0.25, 0.0, 4),
            (100.0, 60.0, 8, 0.00001, 0.0, 5),
        ] {
            let mut rust_out = before;
            let expected =
                math::coefficients(mu, bias, n, dln, offset, &mut rust_out[..length]).unwrap_err();
            // SAFETY: buffers are live and disjoint, with the stated sizes.
            let status = unsafe {
                rm_fftlog_coefficients_f32(
                    mu,
                    bias,
                    n,
                    dln,
                    offset,
                    out.as_mut_ptr(),
                    length,
                    work.as_mut_ptr(),
                    work.len(),
                    &raw mut detail,
                )
            };
            check_error(status, detail, expected);
            assert_eq!(out, before);
        }
        // SAFETY: null work is rejected before use; out and detail are live.
        let status = unsafe {
            rm_fftlog_coefficients_f32(
                0.0,
                0.0,
                8,
                0.25,
                0.0,
                out.as_mut_ptr(),
                out.len(),
                ptr::null_mut(),
                5,
                &raw mut detail,
            )
        };
        assert_eq!(status, 4);
        assert_eq!(out, before);
    }

    #[test]
    fn all_transform_parameter_errors_preserve_results() {
        let mut out = [37.0; 8];
        let a = [1.0; 8];
        let mut scratch = [Complex::ZERO; 13];
        let mut detail = super::detail();
        for inverse in [false, true] {
            let c_call = if inverse {
                rm_fftlog_ifht_f32
            } else {
                rm_fftlog_fht_f32
            };
            let rust_call = if inverse { math::ifht } else { math::fht };
            for (mu, dln, offset, bias) in [
                (f32::NAN, 0.25, 0.0, 0.0),
                (0.0, 0.0, 0.0, 0.0),
                (0.0, 0.25, f32::INFINITY, 0.0),
                (0.0, 0.25, 0.0, f32::NAN),
            ] {
                let mut rust_out = out;
                let expected =
                    rust_call(&a, mu, dln, offset, bias, &mut rust_out, &mut scratch).unwrap_err();
                // SAFETY: buffers are live, sized, and disjoint.
                let status = unsafe {
                    c_call(
                        a.as_ptr(),
                        a.len(),
                        mu,
                        dln,
                        offset,
                        bias,
                        out.as_mut_ptr(),
                        out.len(),
                        scratch.as_mut_ptr(),
                        scratch.len(),
                        &raw mut detail,
                    )
                };
                check_error(status, detail, expected);
                assert_eq!(out, [37.0; 8]);
            }
            // SAFETY: null input is rejected before use; output buffers are live and disjoint.
            let status = unsafe {
                c_call(
                    ptr::null(),
                    a.len(),
                    0.0,
                    0.25,
                    0.0,
                    0.0,
                    out.as_mut_ptr(),
                    out.len(),
                    scratch.as_mut_ptr(),
                    scratch.len(),
                    &raw mut detail,
                )
            };
            assert_eq!(status, 4);
            assert_eq!(out, [37.0; 8]);
        }
    }

    #[test]
    fn low_ringing_errors_match_rust() {
        let mut out = 37.0;
        let mut detail = super::detail();
        for (mu, bias, dln, initial) in [
            (f32::NAN, 0.0, 0.25, 0.0),
            (0.0, f32::NAN, 0.25, 0.0),
            (0.0, 0.0, 0.0, 0.0),
            (0.0, 0.0, 0.25, f32::NAN),
        ] {
            let expected = math::low_ringing_offset(mu, bias, dln, initial).unwrap_err();
            // SAFETY: out and detail are live, exclusive, and disjoint.
            let status = unsafe {
                rm_fftlog_low_ringing_offset_f32(
                    mu,
                    bias,
                    dln,
                    initial,
                    &raw mut out,
                    &raw mut detail,
                )
            };
            check_error(status, detail, expected);
            assert_eq!(out, 37.0);
        }
        // SAFETY: null result is rejected before use; detail is live and exclusive.
        let status = unsafe {
            rm_fftlog_low_ringing_offset_f32(0.0, 0.0, 0.25, 0.0, ptr::null_mut(), &raw mut detail)
        };
        assert_eq!(status, 4);
    }
}
