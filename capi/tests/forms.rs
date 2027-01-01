//! The number forms of the C library: `_f32`, `_ratio` and `_i64`.
use core::ptr;
use ricemath_fftlog_capi::*;

const BIG: i64 = 9_007_199_254_740_993; // 2^53 + 1

fn r(num: i64, den: i64) -> Ratio {
    Ratio { num, den }
}

fn detail() -> Detail {
    Detail {
        kind: -1,
        argument: [0; 32],
        reason: [0; 80],
    }
}

#[test]
fn reciprocal_center_forms_equal_the_plain_function() {
    let mut plain = [0.0];
    // SAFETY: out has one item; detail is null.
    let status =
        unsafe { rm_fftlog_reciprocal_center(2.0, 0.0, plain.as_mut_ptr(), ptr::null_mut()) };
    assert_eq!(status, 0);
    let mut f = [0.0];
    // SAFETY: out has one item; detail is null.
    let status = unsafe {
        rm_fftlog_reciprocal_center_ratio(r(2, 1), r(0, 1), f.as_mut_ptr(), ptr::null_mut())
    };
    assert_eq!(status, 0);
    assert_eq!(f, plain);
    // SAFETY: out has one item; detail is null.
    let status = unsafe { rm_fftlog_reciprocal_center_i64(2, 0, f.as_mut_ptr(), ptr::null_mut()) };
    assert_eq!(status, 0);
    assert_eq!(f, plain);
    let mut g = [0.0_f32];
    // SAFETY: out has one item; detail is null.
    let status =
        unsafe { rm_fftlog_reciprocal_center_f32(2.0, 0.0, g.as_mut_ptr(), ptr::null_mut()) };
    assert_eq!(status, 0);
    assert!((f64::from(g[0]) - plain[0]).abs() < 1e-7);
}

#[test]
fn low_ringing_offset_forms_equal_the_plain_function() {
    let mut plain = [0.0];
    // SAFETY: out has one item; detail is null.
    let status = unsafe {
        rm_fftlog_low_ringing_offset(0.0, 0.0, 0.25, 0.0, plain.as_mut_ptr(), ptr::null_mut())
    };
    assert_eq!(status, 0);
    let mut f = [1.0];
    // SAFETY: out has one item; detail is null.
    let status = unsafe {
        rm_fftlog_low_ringing_offset_ratio(
            r(0, 1),
            r(0, 1),
            r(1, 4),
            r(0, 1),
            f.as_mut_ptr(),
            ptr::null_mut(),
        )
    };
    assert_eq!(status, 0);
    assert_eq!(f, plain);
    // SAFETY: out has one item; detail is null.
    let status =
        unsafe { rm_fftlog_low_ringing_offset_i64(0, 0, 1, 0, f.as_mut_ptr(), ptr::null_mut()) };
    assert_eq!(status, 0);
    let mut g = [0.0_f32];
    // SAFETY: out has one item; detail is null.
    let status = unsafe {
        rm_fftlog_low_ringing_offset_f32(0.0, 0.0, 0.25, 0.0, g.as_mut_ptr(), ptr::null_mut())
    };
    assert_eq!(status, 0);
}

#[test]
fn amplitude_phase_std_forms_equal_the_plain_function() {
    let mut plain = [0.0; 2];
    // SAFETY: out has two items; detail is null.
    let status = unsafe {
        rm_fftlog_amplitude_phase_std(
            3.0,
            4.0,
            0.01,
            0.01,
            0.0,
            plain.as_mut_ptr(),
            ptr::null_mut(),
        )
    };
    assert_eq!(status, 0);
    let mut f = [0.0; 2];
    // SAFETY: out has two items; detail is null.
    let status = unsafe {
        rm_fftlog_amplitude_phase_std_ratio(
            r(3, 1),
            r(4, 1),
            r(1, 100),
            r(1, 100),
            r(0, 1),
            f.as_mut_ptr(),
            ptr::null_mut(),
        )
    };
    assert_eq!(status, 0);
    assert_eq!(f, plain);
    // SAFETY: out has two items; detail is null.
    let status = unsafe {
        rm_fftlog_amplitude_phase_std_i64(3, 4, 0, 0, 0, f.as_mut_ptr(), ptr::null_mut())
    };
    assert_eq!(status, 0);
    let mut g = [0.0_f32; 2];
    // SAFETY: out has two items; detail is null.
    let status = unsafe {
        rm_fftlog_amplitude_phase_std_f32(
            3.0,
            4.0,
            0.01,
            0.01,
            0.0,
            g.as_mut_ptr(),
            ptr::null_mut(),
        )
    };
    assert_eq!(status, 0);
}

#[test]
fn an_integer_above_2_pow_53_is_an_error_and_out_is_kept() {
    let mut d = detail();
    let mut out = [7.0];
    // SAFETY: out has one item; d is live and exclusive.
    let status = unsafe { rm_fftlog_reciprocal_center_i64(BIG, 0, out.as_mut_ptr(), &raw mut d) };
    assert_eq!(status, 1);
    assert_eq!(d.kind, 1);
    assert_eq!(out, [7.0]);
    // SAFETY: out has one item; d is live and exclusive.
    let status = unsafe {
        rm_fftlog_reciprocal_center_ratio(r(BIG, 1), r(0, 1), out.as_mut_ptr(), &raw mut d)
    };
    assert_eq!(status, 1);
    // 2^53 itself is exact.
    // SAFETY: out has one item; detail is null.
    let status =
        unsafe { rm_fftlog_reciprocal_center_i64(BIG - 1, 0, out.as_mut_ptr(), ptr::null_mut()) };
    assert_eq!(status, 0);
}

#[test]
fn a_denominator_of_zero_is_an_error() {
    let mut d = detail();
    let mut out = [7.0];
    // SAFETY: out has one item; d is live and exclusive.
    let status = unsafe {
        rm_fftlog_reciprocal_center_ratio(r(1, 0), r(0, 1), out.as_mut_ptr(), &raw mut d)
    };
    assert_eq!(status, 1);
    assert_eq!(out, [7.0]);
    let mut two = [7.0; 2];
    // SAFETY: out has two items; d is live and exclusive.
    let status = unsafe {
        rm_fftlog_amplitude_phase_std_ratio(
            r(3, 1),
            r(4, 0),
            r(0, 1),
            r(0, 1),
            r(0, 1),
            two.as_mut_ptr(),
            &raw mut d,
        )
    };
    assert_eq!(status, 1);
}

#[test]
fn a_value_above_the_range_of_f32_is_an_error() {
    let mut d = detail();
    let mut out = [7.0_f32];
    // SAFETY: out has one item; d is live and exclusive.
    let status =
        unsafe { rm_fftlog_reciprocal_center_f32(1.0, 100.0, out.as_mut_ptr(), &raw mut d) };
    assert_ne!(status, 0);
    assert_eq!(out, [7.0]);
}

#[test]
fn each_form_of_the_list_has_its_function_or_its_page_says_why() {
    let list = include_str!("../../docs/number-forms.tsv");
    let header = include_str!("../include/ricemath_fftlog.h");
    let page = include_str!("../../docs/c-api.md");
    let readme = include_str!("../README.md");
    let mut rows = list.lines();
    let head: Vec<&str> = rows.next().unwrap().split('\t').collect();
    let column = |name: &str| head.iter().position(|h| *h == name).unwrap();
    for line in rows {
        let cells: Vec<&str> = line.split('\t').collect();
        let name = cells[column("function")];
        if name == "hankel_ogata" {
            assert_eq!(cells[column("f32")], "rounded");
            assert_eq!(cells[column("ratio")], "rounded");
            assert_eq!(cells[column("reason")], "C ABI has no callback support");
        }
        if cells[column("reason")].contains("no real number")
            || cells[column("reason")].contains("C ABI has no callback support")
        {
            continue;
        }
        for (col, suffix) in [("f32", "_f32"), ("ratio", "_ratio"), ("integer", "_i64")] {
            let has = cells[column(col)] != "-";
            let c_name = format!("rm_fftlog_{name}{suffix}(");
            if has {
                assert!(header.contains(&c_name), "{c_name}");
            } else {
                assert!(!header.contains(&c_name), "{c_name}");
                assert!(page.contains(&format!("`{name}`")), "page: {name}");
                assert!(readme.contains(&format!("`{name}`")), "readme: {name}");
            }
        }
    }
}
