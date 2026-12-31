//! Batch calls give the bits of the plain function for each row.

use ricemath_fftlog::batch::{ln_gamma_batch, low_ringing_offset_batch, reciprocal_center_batch};
use ricemath_fftlog::{Complex, Error, ln_gamma, low_ringing_offset, reciprocal_center};

const LENGTHS: [usize; 6] = [0, 1, 63, 64, 65, 200];

#[cfg(test)]
fn row(i: usize) -> f64 {
    let k = u32::try_from(i).unwrap_or(0);
    0.5 + f64::from(k) * 0.37
}

#[test]
fn ln_gamma_bits_for_each_length() {
    for n in LENGTHS {
        let re: Vec<f64> = (0..n).map(row).collect();
        let im: Vec<f64> = (0..n).map(|i| row(i) - 3.0).collect();
        let (mut a, mut b) = (vec![0.0; n], vec![0.0; n]);
        assert_eq!(ln_gamma_batch(&re, &im, &mut a, &mut b), Ok(None));
        for i in 0..n {
            let v = ln_gamma(Complex::new(re[i], im[i])).unwrap();
            assert_eq!(a[i].to_bits(), v.re.to_bits());
            assert_eq!(b[i].to_bits(), v.im.to_bits());
        }
    }
}

#[test]
fn ln_gamma_bad_row_only() {
    for bad in [f64::NAN, f64::INFINITY, -1.0] {
        let mut re = vec![2.5; 65];
        re[40] = bad;
        let im = vec![0.5; 65];
        let (mut a, mut b) = (vec![0.0; 65], vec![0.0; 65]);
        let fault = ln_gamma_batch(&re, &im, &mut a, &mut b).unwrap();
        let want = ln_gamma(Complex::new(bad, 0.5)).unwrap_err();
        assert_eq!(fault, Some((40, want)));
        assert!(a[40].is_nan() && b[40].is_nan());
        let good = ln_gamma(Complex::new(2.5_f64, 0.5)).unwrap();
        for i in (0..65).filter(|i| *i != 40) {
            assert_eq!(a[i].to_bits(), good.re.to_bits());
            assert_eq!(b[i].to_bits(), good.im.to_bits());
        }
    }
}

#[test]
fn reciprocal_center_bits_and_bad_row() {
    for n in LENGTHS {
        let c: Vec<f64> = (0..n).map(row).collect();
        let o: Vec<f64> = (0..n).map(|i| row(i) * 0.1 - 1.0).collect();
        let mut out = vec![0.0; n];
        assert_eq!(reciprocal_center_batch(&c, &o, &mut out), Ok(None));
        for i in 0..n {
            assert_eq!(
                out[i].to_bits(),
                reciprocal_center(c[i], o[i]).unwrap().to_bits()
            );
        }
    }
    for bad in [f64::NAN, f64::INFINITY, 0.0] {
        let mut c = vec![2.0; 64];
        c[63] = bad;
        let mut out = vec![0.0; 64];
        let fault = reciprocal_center_batch(&c, &[0.5; 64], &mut out).unwrap();
        assert_eq!(fault, Some((63, reciprocal_center(bad, 0.5).unwrap_err())));
        assert!(out[63].is_nan());
        assert_eq!(
            out[0].to_bits(),
            reciprocal_center(2.0_f64, 0.5).unwrap().to_bits()
        );
    }
}

#[test]
fn low_ringing_offset_bits_and_bad_row() {
    for n in LENGTHS {
        let mu: Vec<f64> = (0..n).map(|i| row(i) * 0.05).collect();
        let bias = vec![0.0; n];
        let dln = vec![0.25; n];
        let init = vec![0.0; n];
        let mut out = vec![0.0; n];
        assert_eq!(
            low_ringing_offset_batch(&mu, &bias, &dln, &init, &mut out),
            Ok(None)
        );
        for i in 0..n {
            let v = low_ringing_offset(mu[i], 0.0, 0.25, 0.0).unwrap();
            assert_eq!(out[i].to_bits(), v.to_bits());
        }
    }
    for bad in [f64::NAN, f64::INFINITY, -0.25] {
        let mut dln = vec![0.25; 65];
        dln[1] = bad;
        let mut out = vec![0.0; 65];
        let fault =
            low_ringing_offset_batch(&[0.0; 65], &[0.0; 65], &dln, &[0.0; 65], &mut out).unwrap();
        assert_eq!(
            fault,
            Some((1, low_ringing_offset(0.0, 0.0, bad, 0.0).unwrap_err()))
        );
        assert!(out[1].is_nan());
        assert!(out[2].is_finite());
    }
}

#[test]
fn each_length_error() {
    let mut x = [37.0; 3];
    let mut y = [41.0; 3];
    let len = |name, found| {
        Err(Error::Length {
            name,
            expected: 3,
            found,
        })
    };
    assert_eq!(
        ln_gamma_batch(&[1.0; 3], &[1.0; 2], &mut x, &mut y),
        len("im", 2)
    );
    assert_eq!(
        ln_gamma_batch(&[1.0; 3], &[1.0; 3], &mut x[..2], &mut y),
        len("out_re", 2)
    );
    assert_eq!(
        ln_gamma_batch(&[1.0; 3], &[1.0; 3], &mut x, &mut y[..1]),
        len("out_im", 1)
    );
    assert_eq!(
        reciprocal_center_batch(&[1.0; 3], &[1.0; 4], &mut x),
        len("offset", 4)
    );
    assert_eq!(
        reciprocal_center_batch(&[1.0; 3], &[1.0; 3], &mut x[..0]),
        len("out", 0)
    );
    let o = [0.25; 3];
    let z = [0.0; 3];
    assert_eq!(
        low_ringing_offset_batch(&z, &z[..1], &o, &z, &mut x),
        len("bias", 1)
    );
    assert_eq!(
        low_ringing_offset_batch(&z, &z, &o[..2], &z, &mut x),
        len("dln", 2)
    );
    assert_eq!(
        low_ringing_offset_batch(&z, &z, &o, &[0.0; 5], &mut x),
        len("initial", 5)
    );
    assert_eq!(
        low_ringing_offset_batch(&z, &z, &o, &z, &mut x[..2]),
        len("out", 2)
    );
    assert_eq!(x, [37.0; 3]);
    assert_eq!(y, [41.0; 3]);
}

#[test]
fn first_fault_is_retained_and_later_rows_run() {
    let mut out = [0.0; 4];
    let centers = [2.0, 0.0, f64::NAN, 4.0];
    assert_eq!(
        reciprocal_center_batch(&centers, &[0.0; 4], &mut out),
        Ok(Some((1, reciprocal_center(0.0, 0.0).unwrap_err())))
    );
    assert_eq!(out[0].to_bits(), 0.5_f64.to_bits());
    assert!(out[1].is_nan() && out[2].is_nan());
    assert_eq!(out[3].to_bits(), 0.25_f64.to_bits());
}

#[test]
fn complex_and_offset_keep_first_fault() {
    let re = [2.5, -1.0, f64::NAN, 2.5];
    let mut out = [0.0; 4];
    let mut im = [0.0; 4];
    assert_eq!(
        ln_gamma_batch(&re, &[0.25; 4], &mut out, &mut im),
        Ok(Some((1, ln_gamma(Complex::new(-1.0, 0.25)).unwrap_err())))
    );
    assert!(out[1].is_nan() && out[2].is_nan());
    assert!(im[1].is_nan() && im[2].is_nan());
    assert_eq!(out[0].to_bits(), out[3].to_bits());
    assert_eq!(im[0].to_bits(), im[3].to_bits());
    let dln = [0.25, -0.25, f64::NAN, 0.25];
    assert_eq!(
        low_ringing_offset_batch(&[0.0; 4], &[0.0; 4], &dln, &[0.0; 4], &mut out),
        Ok(Some((
            1,
            low_ringing_offset(0.0, 0.0, -0.25, 0.0).unwrap_err()
        )))
    );
    assert!(out[1].is_nan() && out[2].is_nan());
    assert_eq!(out[0].to_bits(), out[3].to_bits());
}
