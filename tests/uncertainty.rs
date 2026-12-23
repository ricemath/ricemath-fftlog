//! The `_u` functions: variances against the direct sum, same bits, input rules.

use ricemath_fftlog::{
    Complex, Error, amplitude_phase_std, fht, fht_u, fht_u_scratch_len, ifht, ifht_u,
    ispherical_bessel, ispherical_bessel_u, mellin, mellin_scratch_len, mellin_u, spherical_bessel,
    spherical_bessel_u,
};

type Plain = fn(&[f64], [f64; 4], &mut [f64], &mut [Complex<f64>]) -> Result<(), Error>;
type WithStd =
    fn(&[f64], &[f64], [f64; 4], &mut [f64], &mut [f64], &mut [Complex<f64>]) -> Result<(), Error>;

#[cfg(test)]
fn p_fht(a: &[f64], p: [f64; 4], out: &mut [f64], s: &mut [Complex<f64>]) -> Result<(), Error> {
    fht(a, p[0], p[1], p[2], p[3], out, s)
}
#[cfg(test)]
fn p_ifht(a: &[f64], p: [f64; 4], out: &mut [f64], s: &mut [Complex<f64>]) -> Result<(), Error> {
    ifht(a, p[0], p[1], p[2], p[3], out, s)
}
#[cfg(test)]
fn p_sph(a: &[f64], p: [f64; 4], out: &mut [f64], s: &mut [Complex<f64>]) -> Result<(), Error> {
    spherical_bessel(a, p[0], p[1], p[2], p[3], out, s)
}
#[cfg(test)]
fn p_isph(a: &[f64], p: [f64; 4], out: &mut [f64], s: &mut [Complex<f64>]) -> Result<(), Error> {
    ispherical_bessel(a, p[0], p[1], p[2], p[3], out, s)
}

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

/// The four real transforms: the plain function and the `_u` function.
#[cfg(test)]
fn cases() -> [(Plain, WithStd); 4] {
    [
        (p_fht, fht_u),
        (p_ifht, ifht_u),
        (p_sph, spherical_bessel_u),
        (p_isph, ispherical_bessel_u),
    ]
}

#[test]
fn real_variances_match_the_direct_sum() {
    for n in [8_usize, 9, 20] {
        let a: Vec<f64> = (0..n).map(|j| 1.0 + (index_value(j) * 0.9).sin()).collect();
        let sigma: Vec<f64> = (0..n)
            .map(|j| 0.1 + 0.05 * (index_value(j) * 1.3).cos())
            .collect();
        let mut scratch = vec![Complex::ZERO; fht_u_scratch_len(n).unwrap()];
        for p in [[0.5, 0.2, 0.1, 0.3], [1.0, 0.15, 0.0, 0.0]] {
            for (plain, with_std) in cases() {
                let mut out = vec![0.0; n];
                let mut std = vec![0.0; n];
                with_std(&a, &sigma, p, &mut out, &mut std, &mut scratch).unwrap();
                // Same bits as the function without uncertainty.
                let mut base = vec![0.0; n];
                plain(&a, p, &mut base, &mut scratch).unwrap();
                assert!(
                    out.iter()
                        .zip(&base)
                        .all(|(x, y)| x.to_bits() == y.to_bits())
                );
                // Direct sum: column j of the matrix is the response to a unit vector.
                let mut var = vec![0.0; n];
                for (j, s) in sigma.iter().enumerate() {
                    let mut unit = vec![0.0; n];
                    unit[j] = 1.0;
                    let mut column = vec![0.0; n];
                    plain(&unit, p, &mut column, &mut scratch).unwrap();
                    for (v, c) in var.iter_mut().zip(&column) {
                        *v += (c * s) * (c * s);
                    }
                }
                let top = var.iter().fold(0.0_f64, |m, v| m.max(*v));
                for (s, v) in std.iter().zip(&var) {
                    assert!((s * s - v).abs() <= 1e-9 * top, "n={n} {s} {v}");
                }
                // One value for all samples, and zeros.
                let mut std_one = vec![0.0; n];
                with_std(&a, &[0.1], p, &mut out, &mut std_one, &mut scratch).unwrap();
                let all = vec![0.1; n];
                with_std(&a, &all, p, &mut out, &mut std, &mut scratch).unwrap();
                assert!(
                    std_one
                        .iter()
                        .zip(&std)
                        .all(|(x, y)| x.to_bits() == y.to_bits())
                );
                with_std(&a, &[0.0], p, &mut out, &mut std, &mut scratch).unwrap();
                assert!(std.iter().all(|v| *v == 0.0));
            }
        }
    }
}

#[test]
fn std_dev_rules_name_std_dev() {
    let n = 8;
    let a = vec![1.0; n];
    let mut out = vec![0.0; n];
    let mut std = vec![0.0; n];
    let mut scratch = vec![Complex::ZERO; fht_u_scratch_len(n).unwrap()];
    let p = [0.5, 0.2, 0.0, 0.0];
    let bad: [Vec<f64>; 4] = [
        vec![-0.1; n],
        vec![f64::NAN; n],
        vec![f64::INFINITY],
        vec![0.1; n - 1],
    ];
    for (_, with_std) in cases() {
        for sigma in &bad {
            let e = with_std(&a, sigma, p, &mut out, &mut std, &mut scratch);
            assert_eq!(named(e), "std_dev");
        }
    }
    let mut m = vec![Complex::ZERO; n];
    let mut var = vec![[0.0; 3]; n];
    let mut scratch = vec![Complex::ZERO; mellin_scratch_len(n).unwrap()];
    for sigma in &bad {
        let e = mellin_u(&a, sigma, 0.2, 0.0, &mut m, &mut var, &mut scratch);
        assert_eq!(named(e), "std_dev");
    }
}

#[test]
fn mellin_variances_match_the_direct_sum() {
    for n in [8_usize, 9, 16] {
        let (dln, c) = (0.2, 0.4);
        let a: Vec<f64> = (0..n).map(|j| 1.0 + (index_value(j) * 0.9).sin()).collect();
        let sigma: Vec<f64> = (0..n).map(|j| 0.1 + 0.05 * index_value(j).cos()).collect();
        let mut scratch = vec![Complex::ZERO; mellin_scratch_len(n).unwrap()];
        let mut out = vec![Complex::ZERO; n];
        let mut var = vec![[0.0; 3]; n];
        mellin_u(&a, &sigma, dln, c, &mut out, &mut var, &mut scratch).unwrap();
        let mut base = vec![Complex::ZERO; n];
        mellin(&a, dln, c, &mut base, &mut scratch).unwrap();
        assert!(out.iter().zip(&base).all(|(x, y)| {
            x.re.to_bits() == y.re.to_bits() && x.im.to_bits() == y.im.to_bits()
        }));
        let mut direct = vec![[0.0_f64; 3]; n];
        for (j, s) in sigma.iter().enumerate() {
            let mut unit = vec![0.0; n];
            unit[j] = 1.0;
            let mut column = vec![Complex::ZERO; n];
            mellin(&unit, dln, c, &mut column, &mut scratch).unwrap();
            for (d, z) in direct.iter_mut().zip(&column) {
                d[0] += (z.re * s) * (z.re * s);
                d[1] += (z.im * s) * (z.im * s);
                d[2] += z.re * z.im * s * s;
            }
        }
        let top = direct.iter().fold(0.0_f64, |m, d| m.max(d[0]).max(d[1]));
        for (got, want) in var.iter().zip(&direct) {
            for i in 0..3 {
                assert!((got[i] - want[i]).abs() <= 1e-9 * top, "n={n} i={i}");
            }
        }
        let mut zero = vec![[1.0; 3]; n];
        mellin_u(&a, &[0.0], dln, c, &mut out, &mut zero, &mut scratch).unwrap();
        assert!(zero.iter().all(|v| v.iter().all(|x| x.abs() < 1e-300)));
    }
}

#[test]
fn amplitude_and_phase_uncertainty() {
    let (amplitude, phase) = amplitude_phase_std(3.0_f64, 4.0, 0.01, 0.01, 0.0).unwrap();
    assert!((amplitude - 0.1).abs() < 1e-12);
    assert!((phase - 0.02).abs() < 1e-12);
    assert!(amplitude_phase_std(0.01_f64, 0.0, 0.01, 0.01, 0.0).is_err());
    assert!(amplitude_phase_std(1.0_f64, 0.0, -1.0, 0.0, 0.0).is_err());
}
