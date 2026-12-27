//! SVERIF checks: fresh oracle points, edges, properties and error variants (see docs/sverif/report.md).

#[cfg(test)]
mod common;

use core::fmt::Write as _;
use ricemath_fftlog::{
    Complex, Error, Float, coefficients, fht, fht_scratch_len, fht_u, fht_u_scratch_len, ifht,
    ifht_u, inverse_mellin, ispherical_bessel, ispherical_bessel_u, ln_gamma, log_grid,
    low_ringing_offset, mellin, mellin_scratch_len, mellin_u, reciprocal_center, spherical_bessel,
    spherical_bessel_u,
};

/// One data row of `tests/sverif/generated/fresh_points.tsv`.
#[cfg(test)]
struct Point {
    /// The inputs (empty cells are dropped).
    inputs: Vec<&'static str>,
    /// The oracle value.
    oracle: &'static str,
    /// The upstream value or `-`.
    upstream: &'static str,
    /// The size for an error limit.
    scale: f64,
}

/// The rows of one function of the generated file.
#[cfg(test)]
fn points(function: &str) -> Vec<Point> {
    let text = include_str!("sverif/generated/fresh_points.tsv");
    let found: Vec<Point> = text
        .lines()
        .skip(2)
        .filter_map(|line| {
            let c: Vec<&'static str> = line.split('\t').collect();
            (c[0] == function).then(|| Point {
                inputs: c[1..6].iter().copied().filter(|s| !s.is_empty()).collect(),
                oracle: c[6],
                upstream: c[7],
                scale: c[8].parse().unwrap(),
            })
        })
        .collect();
    assert!(!found.is_empty(), "no fresh points for {function}");
    found
}

/// A small count as f64.
#[cfg(test)]
fn float(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap())
}

/// A scalar input in the caller's type.
#[cfg(test)]
fn num<T: Float>(text: &str) -> T {
    T::from_f64(text.parse().unwrap())
}

/// Assert that `got` is within `eps_count` machine epsilons of `want`, times `scale`.
#[cfg(test)]
fn close<T: Float>(got: T, want: f64, eps_count: f64, scale: f64, what: &str) {
    let limit = eps_count * T::EPSILON.to_f64() * scale;
    assert!(
        (got.to_f64() - want).abs() <= limit,
        "{what}: got {got} want {want} limit {limit}"
    );
}

#[cfg(test)]
fn gamma_points<T: Float>() {
    for p in points("ln_gamma") {
        let z = Complex::new(num::<T>(p.inputs[0]), num::<T>(p.inputs[1]));
        let got = ln_gamma(z).unwrap();
        let want = common::list::<f64>(p.oracle);
        close(got.re, want[0], 64.0, p.scale, "ln_gamma re");
        close(got.im, want[1], 64.0, p.scale, "ln_gamma im");
    }
}

#[test]
fn fresh_ln_gamma_f64() {
    gamma_points::<f64>();
}

#[test]
fn fresh_ln_gamma_f32() {
    gamma_points::<f32>();
}

/// Items with `y = 2 pi m / (n dln)` above this size fall in finding F2.
#[cfg(test)]
const PHASE_LIMIT: f64 = 100.0;

#[cfg(test)]
fn coefficient_points<T: Float>(large: bool) {
    for p in points("coefficients") {
        let n: usize = p.inputs[2].parse().unwrap();
        let mut out = vec![Complex::ZERO; n / 2 + 1];
        coefficients(
            num::<T>(p.inputs[0]),
            num::<T>(p.inputs[1]),
            n,
            num::<T>(p.inputs[3]),
            num::<T>(p.inputs[4]),
            &mut out,
        )
        .unwrap();
        let want = common::list::<f64>(p.oracle);
        let dln: f64 = p.inputs[3].parse().unwrap();
        for (m, z) in out.iter().enumerate() {
            let y = 2.0 * core::f64::consts::PI * float(m) / (float(n) * dln);
            if (y > PHASE_LIMIT) != large {
                continue;
            }
            close(
                z.re,
                want[2 * m],
                128.0,
                p.scale,
                &format!(
                    "coefficients re mu={} n={n} dln={} m={m}",
                    p.inputs[0], p.inputs[3]
                ),
            );
            close(
                z.im,
                want[2 * m + 1],
                128.0,
                p.scale,
                &format!(
                    "coefficients im mu={} n={n} dln={} m={m}",
                    p.inputs[0], p.inputs[3]
                ),
            );
        }
    }
}

#[test]
fn fresh_coefficients_f64() {
    coefficient_points::<f64>(false);
}

#[test]
fn fresh_coefficients_f32() {
    coefficient_points::<f32>(false);
}

#[test]
fn finding_f2_coefficients_large_phase() {
    coefficient_points::<f64>(true);
    // Keep the original F2 input even when the fresh-point set changes.
    for row in include_str!("sverif/generated/large_phase.tsv")
        .lines()
        .skip(2)
    {
        let fields: Vec<f64> = row.split('\t').map(num::<f64>).collect();
        let mut out = [Complex::ZERO; 17];
        coefficients(3.5, -0.25, 33, fields[0], 0.922_513_663_768_768_3, &mut out).unwrap();
        close(out[8].re, fields[1], 128.0, 1.0, "F2 item 8 re");
        close(out[8].im, fields[2], 128.0, 1.0, "F2 item 8 im");
    }
}

#[cfg(test)]
fn offset_points<T: Float>() {
    for p in points("low_ringing_offset") {
        let got = low_ringing_offset(
            num::<T>(p.inputs[0]),
            num::<T>(p.inputs[1]),
            num::<T>(p.inputs[2]),
            num::<T>(p.inputs[3]),
        )
        .unwrap();
        close(
            got,
            p.oracle.parse().unwrap(),
            128.0,
            p.scale,
            "offset vs oracle",
        );
        close(
            got,
            p.upstream.parse().unwrap(),
            128.0,
            p.scale,
            "offset vs upstream",
        );
    }
}

#[test]
fn fresh_low_ringing_offset_f64() {
    offset_points::<f64>();
}

#[test]
fn fresh_low_ringing_offset_f32() {
    offset_points::<f32>();
}

#[cfg(test)]
fn fht_points<T: Float>() {
    for p in points("fht") {
        let a: Vec<T> = common::list::<f64>(p.inputs[4])
            .into_iter()
            .map(T::from_f64)
            .collect();
        let mut out = vec![T::ZERO; a.len()];
        let mut scratch = vec![Complex::ZERO; fht_scratch_len(a.len()).unwrap()];
        let args = [
            num::<T>(p.inputs[0]),
            num::<T>(p.inputs[2]),
            num::<T>(p.inputs[3]),
            num::<T>(p.inputs[1]),
        ];
        fht(
            &a,
            args[0],
            args[1],
            args[2],
            args[3],
            &mut out,
            &mut scratch,
        )
        .unwrap();
        let want = common::list::<f64>(p.upstream);
        assert_eq!(out.len(), want.len());
        for (g, w) in out.iter().zip(want) {
            close(*g, w, 512.0, p.scale, &format!("fht n={}", a.len()));
        }
    }
}

#[test]
fn fresh_fht_f64() {
    fht_points::<f64>();
}

#[test]
fn fresh_fht_f32() {
    fht_points::<f32>();
}

#[cfg(test)]
fn grid_points<T: Float>(extreme: bool) {
    for p in points("log_grid").into_iter().filter(|_| !extreme) {
        let n: usize = p.inputs[2].parse().unwrap();
        let mut out = vec![T::ZERO; n];
        log_grid(num::<T>(p.inputs[0]), num::<T>(p.inputs[1]), &mut out).unwrap();
        for (g, w) in out.iter().zip(common::list::<f64>(p.oracle)) {
            close(*g, w, 2.0, w, "log_grid");
        }
    }
    for p in points("reciprocal_center") {
        let center: f64 = p.inputs[0].parse().unwrap();
        if (1.0e-10..=1.0e10).contains(&center) == extreme {
            continue;
        }
        let got = reciprocal_center(num::<T>(p.inputs[0]), num::<T>(p.inputs[1])).unwrap();
        let want: f64 = p.oracle.parse().unwrap();
        close(got, want, 4.0, want, "reciprocal_center");
    }
}

#[test]
fn fresh_grid_f64() {
    grid_points::<f64>(false);
}

#[test]
fn fresh_grid_f32() {
    grid_points::<f32>(false);
}

#[test]
fn finding_f1_reciprocal_center_extreme_center() {
    grid_points::<f64>(true);
}

#[test]
fn ln_gamma_range_ends() {
    for (re, im) in [
        (0.0, 1.0),
        (-0.0, 1.0),
        (-1.0, 0.0),
        (1.0, f64::NAN),
        (1.0e6 * 1.01, 1.0),
        (1.0, 1.0e6 * 1.01),
    ] {
        assert!(
            matches!(
                ln_gamma(Complex::new(re, im)),
                Err(Error::InvalidInput { .. })
            ),
            "{re} {im}"
        );
    }
    for (re, im) in [(1.0e-300, 0.0), (1.0e6, 0.0), (1.0, 1.0e6)] {
        assert!(ln_gamma(Complex::new(re, im)).is_ok(), "{re} {im}");
    }
    assert!(ln_gamma(Complex::new(f64::INFINITY, 0.0)).is_err());
}

#[test]
fn ln_gamma_real_axis_identities() {
    let one = ln_gamma(Complex::<f64>::new(1.0, 0.0)).unwrap();
    let two = ln_gamma(Complex::<f64>::new(2.0, 0.0)).unwrap();
    assert!(one.re.abs() <= 64.0 * f64::EPSILON && one.im == 0.0);
    assert!(two.re.abs() <= 64.0 * f64::EPSILON && two.im == 0.0);
    let half = ln_gamma(Complex::<f64>::new(0.5, 0.0)).unwrap();
    // ln(sqrt(pi)) from the identity Gamma(1/2) = sqrt(pi): libm computes the right-hand side.
    assert!((half.re - libm::log(libm::sqrt(core::f64::consts::PI))).abs() <= 64.0 * f64::EPSILON);
}

#[test]
fn ln_gamma_conjugate_symmetry() {
    for (re, im) in [(0.3, 0.7), (2.5, 11.0), (30.0, 4.0), (0.9, 300.0)] {
        let a = ln_gamma(Complex::<f64>::new(re, im)).unwrap();
        let b = ln_gamma(Complex::<f64>::new(re, -im)).unwrap();
        assert!((a.re - b.re).abs() <= 64.0 * f64::EPSILON * a.re.abs().max(1.0));
        assert!((a.im + b.im).abs() <= 64.0 * f64::EPSILON * a.im.abs().max(1.0));
    }
}

#[test]
fn log_grid_edges_and_errors() {
    let mut one = [0.0_f64];
    log_grid(2.5, 0.3, &mut one).unwrap();
    assert_eq!(one[0], 2.5);
    let mut none: [f64; 0] = [];
    assert!(log_grid(2.5, 0.3, &mut none).is_err());
    let mut out = [7.0_f32; 3];
    let e = log_grid(1.0e30_f32, 50.0, &mut out).unwrap_err();
    assert!(matches!(e, Error::Overflow { .. }), "{e:?}");
    assert_eq!(out, [7.0; 3]);
    let mut big = [7.0_f64; 2];
    log_grid(1.0e300, 0.1, &mut big).unwrap();
    assert!(reciprocal_center(1.0e-30_f32, 100.0).is_err());
    assert!(reciprocal_center(1.0e-30_f64, 100.0).is_ok());
}

#[test]
fn scratch_len_formula_and_edges() {
    assert_eq!(fht_scratch_len(0), None);
    assert_eq!(fht_scratch_len(usize::MAX), None);
    assert!(fht_scratch_len(1).is_some());
    for n in 1..=4096_usize {
        let p = (2 * n - 1).next_power_of_two();
        let want = if n.is_power_of_two() {
            n + n / 2 + 1
        } else {
            n + n / 2 + 1 + 2 * p
        };
        assert_eq!(fht_scratch_len(n), Some(want), "n={n}");
    }
}

#[test]
fn fht_input_errors_leave_out_unchanged() {
    let mut scratch = vec![Complex::ZERO; 64];
    let mut out = [9.0_f64; 4];
    assert!(fht(&[], 0.0, 0.1, 0.0, 0.0, &mut [], &mut scratch).is_err());
    let nan = [1.0, f64::NAN, 1.0, 1.0];
    assert!(matches!(
        fht(&nan, 0.0, 0.1, 0.0, 0.0, &mut out, &mut scratch),
        Err(Error::InvalidInput { name: "a", .. })
    ));
    assert_eq!(out, [9.0; 4]);
    let a = [1.0; 4];
    let mut short = [9.0_f64; 3];
    let e = fht(&a, 0.0, 0.1, 0.0, 0.0, &mut short, &mut scratch).unwrap_err();
    assert!(
        matches!(
            e,
            Error::Length {
                name: "out",
                expected: 4,
                found: 3
            }
        ),
        "{e:?}"
    );
    assert_eq!(short, [9.0; 3]);
    let need = fht_scratch_len(4).unwrap();
    let mut small = vec![Complex::ZERO; need - 1];
    let e = fht(&a, 0.0, 0.1, 0.0, 0.0, &mut out, &mut small).unwrap_err();
    assert!(
        matches!(e, Error::Length { expected, found, .. } if expected == need && found == need - 1),
        "{e:?}"
    );
    assert_eq!(out, [9.0; 4]);
}

#[test]
fn fht_nan_and_inf_parameters_fail() {
    let a = [1.0_f64; 8];
    let mut out = [0.0; 8];
    let mut scratch = vec![Complex::ZERO; fht_scratch_len(8).unwrap()];
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for which in 0..4 {
            let mut p = [0.5, 0.1, 0.0, 0.0];
            p[which] = bad;
            let r = fht(&a, p[0], p[1], p[2], p[3], &mut out, &mut scratch);
            assert!(r.is_err(), "param {which} = {bad}");
        }
    }
}

#[test]
fn fht_exact_scratch_and_round_trip() {
    for n in [1_usize, 2, 3, 5, 7, 64, 100, 255, 256, 1000] {
        let a: Vec<f64> = (0..n).map(|j| libm::sin(0.37 * float(j)) + 2.0).collect();
        let mut mid = vec![0.0; n];
        let mut back = vec![0.0; n];
        let mut scratch = vec![Complex::ZERO; fht_scratch_len(n).unwrap()];
        fht(&a, 0.5, 0.05, 0.0, 0.0, &mut mid, &mut scratch).unwrap();
        ifht(&mid, 0.5, 0.05, 0.0, 0.0, &mut back, &mut scratch).unwrap();
        for (x, y) in a.iter().zip(&back) {
            assert!((x - y).abs() <= 1.0e-9, "n={n}: {x} {y}");
        }
    }
}

#[test]
fn error_write_variant_is_reachable_through_display() {
    struct Failing;
    impl core::fmt::Write for Failing {
        fn write_str(&mut self, _: &str) -> core::fmt::Result {
            Err(core::fmt::Error)
        }
    }
    let e = Error::Overflow { function: "x" };
    assert!(write!(Failing, "{e}").is_err());
    let mut text = String::new();
    write!(text, "{}", Error::Write).unwrap();
    assert_ne!(text, "");
}

#[test]
fn finding_f3_wasm_exports_uncertainty_functions() {
    // Read at run time: the wasm folder is not part of the published package.
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("wasm/js/index.d.ts");
    let Ok(text) = std::fs::read_to_string(path) else {
        return; // unpacked package: no wasm folder
    };
    for name in [
        "fhtU",
        "ifhtU",
        "sphericalBesselU",
        "isphericalBesselU",
        "mellinU",
    ] {
        assert!(
            text.contains(&format!("function {name}(")),
            "wasm does not export {name}"
        );
    }
}

#[test]
fn fresh_ln_gamma_inputs_are_not_fixture_inputs() {
    let fixtures: Vec<(f32, f32)> = common::rows("ln_gamma")
        .iter()
        .map(|r| (r.args[0].parse().unwrap(), r.args[1].parse().unwrap()))
        .collect();
    for p in points("ln_gamma") {
        let key: (f32, f32) = (p.inputs[0].parse().unwrap(), p.inputs[1].parse().unwrap());
        assert!(!fixtures.contains(&key), "{key:?} is a fixture input");
    }
}

#[test]
fn fresh_point_counts_reach_the_statement_limits() {
    assert!(points("ln_gamma").len() >= 30);
    for name in [
        "coefficients",
        "low_ringing_offset",
        "fht",
        "log_grid",
        "reciprocal_center",
    ] {
        assert!(points(name).len() >= 20, "{name}");
    }
}

/// Bad `a` values of D3: empty, NaN, inf, minus inf.
#[cfg(test)]
fn bad_inputs() -> Vec<Vec<f64>> {
    vec![
        vec![],
        vec![1.0, f64::NAN, 1.0, 1.0],
        vec![1.0, 1.0, f64::INFINITY, 1.0],
        vec![f64::NEG_INFINITY, 1.0, 1.0, 1.0],
    ]
}

/// A bad input must give `InvalidInput` naming `want` and leave the sentinel untouched.
#[cfg(test)]
fn is_invalid(r: &Result<(), Error>, want: &str, what: &str) {
    assert!(
        matches!(r, Err(Error::InvalidInput { name, .. }) if *name == want),
        "{what}: {r:?}"
    );
}

/// A `_u` transform with the common signature.
#[cfg(test)]
type Run =
    fn(&[f64], &[f64], [f64; 4], &mut [f64], &mut [f64], &mut [Complex<f64>]) -> Result<(), Error>;

#[test]
fn d3_real_transforms_reject_bad_a_and_leave_out_unchanged() {
    let mut scratch = vec![Complex::ZERO; 64];
    let mut scratch_u = vec![Complex::ZERO; 64];
    for a in bad_inputs() {
        let sigma = [0.1_f64];
        let p = [0.5, 0.1, 0.0, 0.0];
        let mut out = [9.0_f64; 4];
        let mut out_std = [9.0_f64; 4];
        let r = fht(&a, p[0], p[1], p[2], p[3], &mut out, &mut scratch);
        is_invalid(&r, "a", "fht");
        let r = ifht(&a, p[0], p[1], p[2], p[3], &mut out, &mut scratch);
        is_invalid(&r, "a", "ifht");
        let r = spherical_bessel(&a, p[0], p[1], p[2], p[3], &mut out, &mut scratch);
        is_invalid(&r, "a", "spherical_bessel");
        let r = ispherical_bessel(&a, p[0], p[1], p[2], p[3], &mut out, &mut scratch);
        is_invalid(&r, "a", "ispherical_bessel");
        assert_eq!(out, [9.0; 4]);
        let runs: [(&str, Run); 4] = [
            ("fht_u", fht_u::<f64>),
            ("ifht_u", ifht_u::<f64>),
            ("spherical_bessel_u", spherical_bessel_u::<f64>),
            ("ispherical_bessel_u", ispherical_bessel_u::<f64>),
        ];
        for (name, run) in runs {
            let r = run(&a, &sigma, p, &mut out, &mut out_std, &mut scratch_u);
            is_invalid(&r, "a", name);
            assert_eq!(out, [9.0; 4], "{name} out");
            assert_eq!(out_std, [9.0; 4], "{name} out_std");
        }
    }
}

#[test]
fn d3_mellin_functions_reject_bad_input_and_leave_out_unchanged() {
    let mut scratch = vec![Complex::ZERO; 64];
    for a in bad_inputs() {
        let mut out = [Complex::new(9.0_f64, 9.0); 4];
        let r = mellin(&a, 0.1, 0.0, &mut out, &mut scratch);
        is_invalid(&r, "a", "mellin");
        assert_eq!(out, [Complex::new(9.0, 9.0); 4]);
        let mut var = [[9.0_f64; 3]; 4];
        let r = mellin_u(&a, &[0.1], 0.1, 0.0, &mut out, &mut var, &mut scratch);
        is_invalid(&r, "a", "mellin_u");
        assert_eq!(out, [Complex::new(9.0, 9.0); 4]);
        assert_eq!(var, [[9.0; 3]; 4]);
        let m: Vec<Complex<f64>> = a.iter().map(|v| Complex::new(*v, 0.0)).collect();
        let mut real = [9.0_f64; 4];
        let r = inverse_mellin(&m, 0.1, 0.0, &mut real, &mut scratch);
        is_invalid(&r, "m", "inverse_mellin");
        assert_eq!(real, [9.0; 4]);
    }
    let mut out = [9.0_f64; 4];
    let m = [Complex::new(1.0, f64::NAN); 4];
    let r = inverse_mellin(&m, 0.1, 0.0, &mut out, &mut scratch);
    is_invalid(&r, "m", "inverse_mellin imaginary NaN");
    assert_eq!(out, [9.0; 4]);
}

#[test]
fn d3_scratch_len_functions_follow_the_range_note() {
    for f in [mellin_scratch_len, fht_u_scratch_len, fht_scratch_len] {
        assert_eq!(f(0), None);
        assert_eq!(f(usize::MAX), None);
        assert!(f(1).is_some());
    }
}
