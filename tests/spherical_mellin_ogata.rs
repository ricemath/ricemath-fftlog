//! Spherical Bessel, Mellin and Ogata: exact pairs, round trips and input rules.

use core::f64::consts::{FRAC_PI_2, PI};

use ricemath_fftlog::{
    Complex, Error, fht_u_scratch_len, hankel_ogata, inverse_mellin, ispherical_bessel, mellin,
    mellin_scratch_len, spherical_bessel,
};

/// Convert a test index through an integer type that `f64` can represent exactly.
#[cfg(test)]
fn index_value(index: usize) -> f64 {
    f64::from(u32::try_from(index).unwrap())
}

/// The name of the argument in an input error or a length error.
#[cfg(test)]
fn named(e: Result<(), Error>) -> &'static str {
    match e {
        Err(Error::InvalidInput { name, .. } | Error::Length { name, .. }) => name,
        _ => "none",
    }
}

/// The grid position of sample `j`.
#[cfg(test)]
fn position(j: usize, n: usize, dln: f64) -> f64 {
    (index_value(j) - (index_value(n) - 1.0) / 2.0) * dln
}

/// The largest error of the Gaussian pair, for `k` with `|log k| < 2`.
#[cfg(test)]
fn gaussian_error(l: f64) -> f64 {
    let (n, dln, offset) = (256, 0.1, 0.0);
    let a: Vec<f64> = (0..n)
        .map(|j| {
            let r = position(j, n, dln).exp();
            r.powf(l + 2.0) * (-0.5 * r * r).exp()
        })
        .collect();
    let mut out = vec![0.0; n];
    let mut scratch = vec![Complex::ZERO; fht_u_scratch_len(n).unwrap()];
    spherical_bessel(&a, l, dln, offset, 0.0, &mut out, &mut scratch).unwrap();
    let mut worst: f64 = 0.0;
    for (j, got) in out.iter().enumerate() {
        let x = position(j, n, dln) + offset;
        if x.abs() < 2.0 {
            let k = x.exp();
            let want = FRAC_PI_2.sqrt() * k.powf(l + 1.0) * (-0.5 * k * k).exp();
            worst = worst.max((got - want).abs());
        }
    }
    worst
}

#[test]
fn spherical_bessel_gaussian_pairs() {
    for l in [0.0, 1.0, 2.0] {
        let error = gaussian_error(l);
        assert!(error < 1e-5, "l={l} error={error}");
    }
}

#[test]
fn spherical_bessel_round_trip() {
    for n in [16_usize, 17, 64] {
        let a: Vec<f64> = (0..n).map(|j| 1.0 + (index_value(j) * 0.7).sin()).collect();
        let mut out = vec![0.0; n];
        let mut back = vec![0.0; n];
        let mut scratch = vec![Complex::ZERO; fht_u_scratch_len(n).unwrap()];
        for l in [0.0, 1.0, 3.0] {
            spherical_bessel(&a, l, 0.1, 0.2, 0.1, &mut out, &mut scratch).unwrap();
            ispherical_bessel(&out, l, 0.1, 0.2, 0.1, &mut back, &mut scratch).unwrap();
            for (x, y) in a.iter().zip(&back) {
                assert!((x - y).abs() < 1e-9, "n={n} l={l}");
            }
        }
    }
}

#[test]
fn spherical_bessel_input_rules() {
    let mut out = [0.0; 4];
    let mut scratch = [Complex::ZERO; 8];
    let bad = [1.0, f64::NAN, 1.0, 1.0];
    let e = spherical_bessel(&bad, 0.0, 0.1, 0.0, 0.0, &mut out, &mut scratch);
    assert_eq!(named(e), "a");
    let e = spherical_bessel(&[1.0; 4], 0.0, 0.1, 0.0, 0.0, &mut out, &mut scratch[..2]);
    assert_eq!(named(e), "scratch");
}

/// The exact Mellin transform of `1 / (1 + x^2)`: `pi / (2 sin(pi s / 2))`.
#[cfg(test)]
fn mellin_exact(c: f64, t: f64) -> (f64, f64) {
    let (a, b) = (PI * c / 2.0, PI * t / 2.0);
    let (re, im) = (a.sin() * b.cosh(), a.cos() * b.sinh());
    let d = re * re + im * im;
    (FRAC_PI_2 * re / d, -FRAC_PI_2 * im / d)
}

#[test]
fn mellin_exact_pair() {
    let (n, dln, c) = (512, 0.1, 1.0);
    let a: Vec<f64> = (0..n)
        .map(|j| 1.0 / (1.0 + (2.0 * position(j, n, dln)).exp()))
        .collect();
    let mut out = vec![Complex::ZERO; n];
    let mut scratch = vec![Complex::ZERO; mellin_scratch_len(n).unwrap()];
    mellin(&a, dln, c, &mut out, &mut scratch).unwrap();
    for m in 0..n / 4 {
        let t = 2.0 * PI * index_value(m) / (index_value(n) * dln);
        let (re, im) = mellin_exact(c, t);
        assert!((out[m].re - re).abs() < 1e-9, "m={m} re");
        assert!((out[m].im - im).abs() < 1e-9, "m={m} im");
        if m > 0 {
            // A real function: the mirrored index holds the conjugate.
            assert!((out[n - m].re - re).abs() < 1e-9);
            assert!((out[n - m].im + im).abs() < 1e-9);
        }
    }
}

#[test]
fn mellin_round_trip() {
    for n in [16_usize, 15, 128] {
        let dln = 0.2;
        let a: Vec<f64> = (0..n).map(|j| 2.0 + index_value(j).cos()).collect();
        let mut m = vec![Complex::ZERO; n];
        let mut back = vec![0.0; n];
        let mut scratch = vec![Complex::ZERO; mellin_scratch_len(n).unwrap()];
        mellin(&a, dln, 0.3, &mut m, &mut scratch).unwrap();
        inverse_mellin(&m, dln, 0.3, &mut back, &mut scratch).unwrap();
        for (x, y) in a.iter().zip(&back) {
            assert!((x - y).abs() < 1e-10, "n={n}");
        }
    }
}

#[test]
fn mellin_input_rules() {
    let mut out = [Complex::ZERO; 4];
    let mut scratch = [Complex::ZERO; 4];
    let a = [1.0; 4];
    assert_eq!(named(mellin(&[], 0.1, 0.0, &mut out, &mut scratch)), "a");
    assert_eq!(named(mellin(&a, 0.0, 0.0, &mut out, &mut scratch)), "dln");
    assert_eq!(
        named(mellin(&a, 0.1, f64::NAN, &mut out, &mut scratch)),
        "c"
    );
    assert_eq!(
        named(mellin(&a, 0.1, 0.0, &mut out[..2], &mut scratch)),
        "out"
    );
    assert_eq!(
        named(mellin(&a, 0.1, 0.0, &mut out, &mut scratch[..1])),
        "scratch"
    );
}

#[test]
fn ogata_exact_pairs() {
    let gauss = |x: f64| (-0.5 * x * x).exp();
    for k in [0.3, 1.0, 2.5] {
        let (v0, e0) = hankel_ogata(gauss, 0, k, 2000, 0.005).unwrap();
        assert!(
            (v0 - (-0.5 * k * k).exp()).abs() < 1e-6,
            "nu=0 k={k} v0={v0} want={}",
            (-0.5 * k * k).exp()
        );
        assert!(e0 < 1e-5);
        let (v1, _) = hankel_ogata(|x| x * gauss(x), 1, k, 2000, 0.005).unwrap();
        assert!((v1 - k * (-0.5 * k * k).exp()).abs() < 1e-6, "nu=1 k={k}");
        // Slow fall-off: (1 + x^2)^(-3/2) gives exp(-k).
        let (v2, _) = hankel_ogata(|x| (1.0 + x * x).powf(-1.5), 0, k, 2000, 0.005).unwrap();
        let error = (v2 - (-k).exp()).abs();
        assert!(error < 1e-5, "slow k={k} err={error}");
    }
}

#[test]
fn ogata_input_rules() {
    let f = |x: f64| x;
    let name = |r: Result<(f64, f64), Error>| named(r.map(|_| ()));
    assert_eq!(name(hankel_ogata(f, -1, 1.0, 10, 0.1)), "nu");
    assert_eq!(name(hankel_ogata(f, 0, 0.0, 10, 0.1)), "k");
    assert_eq!(name(hankel_ogata(f, 0, 1.0, 0, 0.1)), "n");
    assert_eq!(name(hankel_ogata(f, 0, 1.0, 10, f64::NAN)), "h");
    assert_eq!(name(hankel_ogata(|_| f64::NAN, 0, 1.0, 10, 0.1)), "f");
}
