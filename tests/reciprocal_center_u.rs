//! `reciprocal_center_u`: the value is the plain result; the standard deviation is the first-order rule.

use num_core::measured::Measured;
use ricemath_fftlog::{Error, reciprocal_center, reciprocal_center_u};

#[test]
fn value_is_the_plain_result_bit_for_bit() {
    for (c, o) in [(2.0_f64, 0.0), (1.37, 0.2), (0.003, -4.5), (1e5, 7.25)] {
        let u = reciprocal_center_u(
            Measured::new(c, 0.01 * c).unwrap(),
            Measured::new(o, 0.05).unwrap(),
        )
        .unwrap();
        assert_eq!(
            u.value.to_bits(),
            reciprocal_center(c, o).unwrap().to_bits()
        );
        assert!(u.warning.is_none());
    }
}

#[test]
fn std_dev_matches_the_analytic_derivative() {
    let (c, o, sc, so) = (1.37_f64, 0.2_f64, 0.02_f64, 0.03_f64);
    let u =
        reciprocal_center_u(Measured::new(c, sc).unwrap(), Measured::new(o, so).unwrap()).unwrap();
    let v = o.exp() / c;
    let expected = ((v / c * sc).powi(2) + (v * so).powi(2)).sqrt();
    assert!((u.std_dev - expected).abs() <= 1e-6 * expected);
}

#[test]
fn std_dev_matches_a_central_difference() {
    let (c, o, sc, so) = (0.8_f64, -0.4_f64, 0.01_f64, 0.02_f64);
    let f = |c: f64, o: f64| reciprocal_center(c, o).unwrap();
    let (hc, ho) = (1e-6, 1e-6);
    let dc = (f(c + hc, o) - f(c - hc, o)) / (2.0 * hc);
    let d_o = (f(c, o + ho) - f(c, o - ho)) / (2.0 * ho);
    let expected = ((dc * sc).powi(2) + (d_o * so).powi(2)).sqrt();
    let u =
        reciprocal_center_u(Measured::new(c, sc).unwrap(), Measured::new(o, so).unwrap()).unwrap();
    assert!((u.std_dev - expected).abs() <= 1e-6 * expected);
}

#[test]
fn exact_inputs_give_zero_and_bad_values_give_the_plain_error() {
    let u = reciprocal_center_u(Measured::exact(2.0), Measured::exact(0.0)).unwrap();
    assert_eq!((u.value, u.std_dev), (0.5, 0.0));
    let e = reciprocal_center_u(Measured::exact(-1.0), Measured::exact(0.0));
    assert_eq!(
        e.unwrap_err(),
        reciprocal_center(-1.0_f64, 0.0).unwrap_err()
    );
    let e = reciprocal_center_u(Measured::exact(1e-300), Measured::new(0.0, 1.0).unwrap());
    assert!(matches!(e, Err(Error::Overflow { .. })));
}
