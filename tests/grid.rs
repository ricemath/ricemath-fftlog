//! The grid functions: exact ratios, errors and a sweep of sizes.

use ricemath_fftlog::{Error, Float, log_grid, reciprocal_center};

#[cfg(test)]
fn ratios<T: Float>(center: T, dln: T, n: usize) {
    let mut r = vec![T::ZERO; n];
    log_grid(center, dln, &mut r).unwrap();
    let want = dln.to_f64().exp();
    for w in r.windows(2) {
        let q = w[1].to_f64() / w[0].to_f64();
        assert!(
            (q / want - 1.0).abs() <= 4.0 * T::EPSILON.to_f64(),
            "n={n} q={q} want={want}"
        );
    }
    if n % 2 == 1 {
        let mid = r[n / 2].to_f64();
        assert!((mid / center.to_f64() - 1.0).abs() <= 2.0 * T::EPSILON.to_f64());
    }
}

#[test]
fn neighbours_have_the_ratio_e_to_dln() {
    for n in [1_usize, 2, 3, 4, 5, 7, 8, 16, 31, 64, 100, 255, 256, 1000] {
        for (c, d) in [(1.0, 0.01), (0.37, 0.1), (25.0, 0.1), (1e-3, 0.05)] {
            ratios::<f64>(c, d, n);
            ratios::<f32>(Float::from_f64(c), Float::from_f64(d), n);
        }
    }
}

#[test]
fn grid_is_symmetric_and_partner_has_the_product() {
    let mut r = [0.0_f64; 8];
    log_grid(2.0, 0.3, &mut r).unwrap();
    for j in 0..4 {
        assert!((r[j] * r[7 - j] / 4.0 - 1.0).abs() < 1e-14);
    }
    let k = reciprocal_center(2.0_f64, 0.75).unwrap();
    assert!((k * 2.0 / 0.75_f64.exp() - 1.0).abs() < 1e-15);
    let k = reciprocal_center(3.0_f32, -0.5).unwrap();
    assert!((f64::from(k) * 3.0 / (-0.5_f64).exp() - 1.0).abs() < 1e-6);
}

#[test]
fn errors_name_the_argument() {
    let mut r = [1.0_f64; 3];
    let name = |e: Result<(), Error>| match e.unwrap_err() {
        Error::InvalidInput { name, .. } | Error::Length { name, .. } => name,
        other => panic!("{other:?}"),
    };
    for c in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(name(log_grid(c, 0.1, &mut r)), "center");
    }
    for d in [0.0, -0.1, f64::NAN, f64::INFINITY] {
        assert_eq!(name(log_grid(1.0, d, &mut r)), "dln");
    }
    assert_eq!(name(log_grid(1.0, 0.1, &mut [])), "out");
    assert_eq!(r, [1.0; 3]);
    // Overflow leaves the buffer unchanged.
    assert!(matches!(
        log_grid(1.0_f64, 1000.0, &mut r),
        Err(Error::Overflow { .. })
    ));
    assert!(matches!(
        log_grid(1.0_f32, 200.0, &mut [1.0_f32; 3]),
        Err(Error::Overflow { .. })
    ));
    assert_eq!(r, [1.0; 3]);
    for (c, o, n) in [
        (0.0, 0.0, "center"),
        (f64::NAN, 0.0, "center"),
        (1.0, f64::NAN, "offset"),
        (1.0, f64::INFINITY, "offset"),
    ] {
        match reciprocal_center(c, o).unwrap_err() {
            Error::InvalidInput { name, .. } => assert_eq!(name, n),
            other => panic!("{other:?}"),
        }
    }
    assert!(matches!(
        reciprocal_center(1.0_f64, 1000.0),
        Err(Error::Overflow { .. })
    ));
}
