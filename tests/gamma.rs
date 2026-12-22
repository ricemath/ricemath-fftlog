//! The seed functions against the fixtures.

#[cfg(test)]
mod common;

use ricemath_fftlog::{Complex, Float, ln_gamma};

#[cfg(test)]
fn replay<T: Float>() {
    let rows = common::rows("ln_gamma");
    assert_eq!(rows.len(), 72);
    for r in rows {
        let part = |i: usize| T::from_f64(r.args[i].parse().unwrap());
        let got = ln_gamma(Complex::new(part(0), part(1))).unwrap();
        let expected: Vec<f64> = common::list(r.value);
        let size: f64 = r.scale.parse().unwrap();
        // The recurrence adds up to ten logarithms; their sum can be larger than the result.
        let limit = 64.0 * T::EPSILON.to_f64() * size;
        for (g, e) in [got.re, got.im].into_iter().zip(expected) {
            assert!((g.to_f64() - e).abs() <= limit, "{:?} {g} {e}", r.args);
        }
    }
}

#[test]
fn ln_gamma_replays_the_fixtures() {
    replay::<f64>();
    replay::<f32>();
}

#[test]
fn the_conjugate_gives_the_conjugate() {
    let a = ln_gamma(Complex::new(1.25, 3.5)).unwrap();
    let b = ln_gamma(Complex::new(1.25, -3.5)).unwrap();
    assert_eq!((a.re, a.im), (b.re, -b.im));
}

#[test]
fn input_rules() {
    for (re, im) in [
        (0.0, 1.0),
        (-1.0, 0.0),
        (f64::NAN, 0.0),
        (1.0, f64::NAN),
        (2e6, 0.0),
    ] {
        assert!(ln_gamma(Complex::new(re, im)).is_err());
    }
}
