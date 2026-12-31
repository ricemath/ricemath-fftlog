//! Batch exports preserve scalar bits and isolate row errors.

use core::ptr;
use ricemath_fftlog::{Complex, ln_gamma, low_ringing_offset, reciprocal_center};
use ricemath_fftlog_capi::{
    rm_fftlog_ln_gamma_batch, rm_fftlog_low_ringing_offset_batch, rm_fftlog_reciprocal_center_batch,
};

#[test]
fn all_exports_match_scalar_bits_at_each_length() {
    for n in [0, 1, 63, 64, 65, 200] {
        let re = vec![2.5; n];
        let im = vec![0.25; n];
        let zero = vec![0.0; n];
        let bias = vec![0.0; n];
        let initial = vec![0.0; n];
        let mut out = vec![37.0; n];
        let mut imag = vec![41.0; n];
        let mut first = usize::MAX;
        // SAFETY: all buffers are live, sized, aligned and disjoint.
        let status = unsafe {
            rm_fftlog_ln_gamma_batch(
                re.as_ptr(),
                im.as_ptr(),
                n,
                out.as_mut_ptr(),
                imag.as_mut_ptr(),
                &raw mut first,
                ptr::null_mut(),
            )
        };
        assert_eq!(status, 0);
        assert_eq!(first, n);
        let scalar = ln_gamma(Complex::new(2.5_f64, 0.25)).unwrap();
        for (r, i) in out.iter().zip(&imag) {
            assert_eq!(r.to_bits(), scalar.re.to_bits());
            assert_eq!(i.to_bits(), scalar.im.to_bits());
        }
        // SAFETY: all buffers are live, sized, aligned and disjoint.
        let status = unsafe {
            rm_fftlog_reciprocal_center_batch(
                re.as_ptr(),
                im.as_ptr(),
                n,
                out.as_mut_ptr(),
                &raw mut first,
                ptr::null_mut(),
            )
        };
        assert_eq!(status, 0);
        assert_eq!(first, n);
        let scalar = reciprocal_center(2.5_f64, 0.25).unwrap();
        assert!(out.iter().all(|v| v.to_bits() == scalar.to_bits()));
        // SAFETY: all buffers are live, sized, aligned and disjoint.
        let status = unsafe {
            rm_fftlog_low_ringing_offset_batch(
                zero.as_ptr(),
                bias.as_ptr(),
                im.as_ptr(),
                initial.as_ptr(),
                n,
                out.as_mut_ptr(),
                &raw mut first,
                ptr::null_mut(),
            )
        };
        assert_eq!(status, 0);
        assert_eq!(first, n);
        let scalar = low_ringing_offset(0.0_f64, 0.0, 0.25, 0.0).unwrap();
        assert!(out.iter().all(|v| v.to_bits() == scalar.to_bits()));
    }
}

#[test]
fn row_errors_report_first_index_and_process_later_rows() {
    for bad in [f64::NAN, f64::INFINITY, -1.0] {
        let re = [2.5, bad, bad, 2.5];
        let im = [0.25; 4];
        let mut out = [37.0; 4];
        let mut imag = [41.0; 4];
        let mut first = usize::MAX;
        // SAFETY: all buffers are live, sized, aligned and disjoint.
        let status = unsafe {
            rm_fftlog_ln_gamma_batch(
                re.as_ptr(),
                im.as_ptr(),
                4,
                out.as_mut_ptr(),
                imag.as_mut_ptr(),
                &raw mut first,
                ptr::null_mut(),
            )
        };
        assert_eq!(status, 1);
        assert_eq!(first, 1);
        assert!(out[1].is_nan() && imag[1].is_nan());
        assert!(out[2].is_nan() && imag[2].is_nan());
        assert_eq!(out[0].to_bits(), out[3].to_bits());
        assert_eq!(imag[0].to_bits(), imag[3].to_bits());
    }
}

#[test]
fn boundary_errors_preserve_outputs_and_fault_index() {
    let input = [2.0; 3];
    let offset = [0.0; 3];
    let mut out = [37.0; 3];
    let mut first = 41;
    // SAFETY: the null nonempty input is rejected before access; outputs are live.
    let status = unsafe {
        rm_fftlog_reciprocal_center_batch(
            ptr::null(),
            offset.as_ptr(),
            3,
            out.as_mut_ptr(),
            &raw mut first,
            ptr::null_mut(),
        )
    };
    assert_eq!(status, 4);
    assert_eq!(out, [37.0; 3]);
    assert_eq!(first, 41);
    // SAFETY: the overlapping input and output are rejected before access.
    let status = unsafe {
        rm_fftlog_reciprocal_center_batch(
            out.as_ptr(),
            offset.as_ptr(),
            3,
            out.as_mut_ptr(),
            &raw mut first,
            ptr::null_mut(),
        )
    };
    assert_eq!(status, 1);
    assert_eq!(out, [37.0; 3]);
    assert_eq!(first, 41);
    // SAFETY: the impossible length is rejected before access.
    let status = unsafe {
        rm_fftlog_reciprocal_center_batch(
            input.as_ptr(),
            offset.as_ptr(),
            usize::MAX,
            out.as_mut_ptr(),
            &raw mut first,
            ptr::null_mut(),
        )
    };
    assert_eq!(status, 2);
    assert_eq!(out, [37.0; 3]);
    assert_eq!(first, 41);
}
