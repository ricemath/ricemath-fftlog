//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_fftlog::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
#[cfg(test)]
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

#[cfg(test)]
fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

/// Like `close`, with the size of the whole list as the scale: values near 0 need an absolute bound.
#[cfg(test)]
fn close_to_scale(what: &str, got: &[f64], want: &[f64], tolerance: f64) {
    let scale = want.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
    for (i, (g, w)) in got.iter().zip(want).enumerate() {
        assert!(
            (g - w).abs() <= tolerance * scale,
            "{what}[{i}]: {g:e}, not {w:e}"
        );
    }
}

/// Eight values from the seed numbers, in `-1..1`, not all small.
#[cfg(test)]
fn signal(x: f64, y: f64) -> [f64; 8] {
    [x, y, x * y, x - y, 0.5 + x, y - 0.25, x + y, 1.0 - x * x]
}

#[cfg(test)]
fn scratch(n: usize) -> Vec<Complex<f64>> {
    vec![Complex::ZERO; n]
}

#[test]
fn gamma_recurrence_and_conjugate_symmetry() {
    law(1, [(0.5, 20.0), (-20.0, 20.0)], |[re, im]| {
        let z = Complex::new(re, im);
        let g = ln_gamma(z).unwrap();
        let up = ln_gamma(Complex::new(re + 1.0, im)).unwrap();
        // ln gamma(z + 1) - ln gamma(z) = ln z; the real part has no branch.
        let want = re.hypot(im).ln();
        let scale = 1.0 + g.re.abs() + up.re.abs();
        assert!(
            ((up.re - g.re) - want).abs() <= 1e-13 * scale,
            "z = {re}, {im}"
        );
        let down = ln_gamma(Complex::new(re, -im)).unwrap();
        close("conjugate real part", down.re, g.re, 1e-13);
        close("conjugate imaginary part", down.im, -g.im, 1e-13);
    });
}

#[test]
fn grid_ratio_and_reciprocal_product() {
    law(
        2,
        [(0.01, 100.0), (0.01, 0.5), (-2.0, 2.0)],
        |[center, dln, offset]| {
            let mut r = [0.0; 7];
            log_grid(center, dln, &mut r).unwrap();
            for pair in r.windows(2) {
                close("ratio", pair[1] / pair[0], dln.exp(), 1e-14);
            }
            close("middle", r[3], center, 1e-14);
            let k = reciprocal_center(center, offset).unwrap();
            close("product", k * center, offset.exp(), 1e-14);
            close(
                "involution",
                reciprocal_center(k, offset).unwrap(),
                center,
                1e-14,
            );
        },
    );
}

#[test]
fn low_ringing_offset_makes_the_nyquist_coefficient_real() {
    law(3, [(0.0, 1.5), (0.1, 0.4)], |[mu, dln]| {
        let offset = low_ringing_offset(mu, 0.0, dln, 0.0).unwrap();
        let mut out = [Complex::ZERO; 5];
        coefficients(mu, 0.0, 8, dln, offset, &mut out).unwrap();
        assert!(
            out[4].im.abs() <= 1e-11 * out[4].re.abs().max(1.0),
            "mu = {mu}, dln = {dln}"
        );
    });
}

#[test]
fn hankel_round_trip_and_linearity() {
    law(
        4,
        [(-0.9, 0.9), (-0.9, 0.9), (0.0, 1.0), (0.5, 3.0)],
        |[x, y, mu, c]| {
            let (dln, bias) = (0.2, 0.0);
            let offset = low_ringing_offset(mu, bias, dln, 0.0).unwrap();
            let a = signal(x, y);
            let (mut out, mut back, mut s) =
                ([0.0; 8], [0.0; 8], scratch(fht_scratch_len(8).unwrap()));
            fht(&a, mu, dln, offset, bias, &mut out, &mut s).unwrap();
            ifht(&out, mu, dln, offset, bias, &mut back, &mut s).unwrap();
            close_to_scale("round trip", &back, &a, 1e-11);
            let scaled = a.map(|v| c * v);
            let mut out2 = [0.0; 8];
            fht(&scaled, mu, dln, offset, bias, &mut out2, &mut s).unwrap();
            close_to_scale("scale law", &out2, &out.map(|v| c * v), 1e-11);
        },
    );
}

#[test]
fn spherical_bessel_round_trip() {
    law(5, [(-0.9, 0.9), (-0.9, 0.9), (0.0, 3.0)], |[x, y, l]| {
        let (dln, bias) = (0.2, 0.0);
        let offset = low_ringing_offset(l + 0.5, bias, dln, 0.0).unwrap();
        let a = signal(x, y);
        let (mut out, mut back, mut s) = ([0.0; 8], [0.0; 8], scratch(fht_scratch_len(8).unwrap()));
        spherical_bessel(&a, l, dln, offset, bias, &mut out, &mut s).unwrap();
        ispherical_bessel(&out, l, dln, offset, bias, &mut back, &mut s).unwrap();
        close_to_scale("round trip", &back, &a, 1e-10);
    });
}

#[test]
fn mellin_round_trip() {
    law(
        6,
        [(-0.9, 0.9), (-0.9, 0.9), (0.05, 0.4), (-0.5, 0.5)],
        |[x, y, dln, c]| {
            let a = signal(x, y);
            let (mut m, mut back, mut s) = (
                scratch(8),
                [0.0; 8],
                scratch(mellin_scratch_len(8).unwrap()),
            );
            mellin(&a, dln, c, &mut m, &mut s).unwrap();
            inverse_mellin(&m, dln, c, &mut back, &mut s).unwrap();
            close_to_scale("round trip", &back, &a, 1e-11);
        },
    );
}

#[test]
fn ogata_is_linear_in_the_function() {
    law(7, [(0.2, 3.0), (0.5, 4.0)], |[k, c]| {
        let f = |x: f64| x / (1.0 + x * x * x * x);
        let (one, _) = hankel_ogata(f, 0, k, 100, 0.05).unwrap();
        let (many, _) = hankel_ogata(|x| c * f(x), 0, k, 100, 0.05).unwrap();
        // The terms of the rule alternate in sign: the sum is up to 1e4 times smaller than its largest term, so
        // the rounding of 1.1e-16 for each product gives a relative error of at most 1e-12 times that factor.
        close("scale law", many, c * one, 1e-10);
    });
}

#[test]
fn zero_deviation_gives_zero_variance_and_the_plain_result() {
    law(8, [(-0.9, 0.9), (-0.9, 0.9), (0.0, 1.0)], |[x, y, mu]| {
        let (dln, bias) = (0.2, 0.0);
        let offset = low_ringing_offset(mu, bias, dln, 0.0).unwrap();
        let a = signal(x, y);
        let mut s = scratch(fht_u_scratch_len(8).unwrap());
        let (mut plain, mut out, mut var) = ([0.0; 8], [0.0; 8], [1.0; 8]);
        fht(&a, mu, dln, offset, bias, &mut plain, &mut s).unwrap();
        fht_u(
            &a,
            &[0.0],
            [mu, dln, offset, bias],
            &mut out,
            &mut var,
            &mut s,
        )
        .unwrap();
        assert_eq!(out, plain);
        assert!(var.iter().all(|v| *v == 0.0), "variance {var:?}");
    });
}

#[test]
fn amplitude_and_phase_of_a_point_without_variance() {
    law(9, [(-5.0, 5.0), (-5.0, 5.0)], |[re, im]| {
        let (amplitude, phase) = amplitude_phase_std(re, im, 0.0, 0.0, 0.0).unwrap();
        assert!(amplitude == 0.0 && phase == 0.0, "{re}, {im}");
    });
}

#[test]
fn float_functions_are_symmetric() {
    law(10, [(-50.0, 50.0), (-50.0, 50.0)], |[x, y]| {
        assert_eq!(Float::hypot(x, y).to_bits(), Float::hypot(y, x).to_bits());
        assert_eq!(Float::hypot(x, y).to_bits(), Float::hypot(-x, y).to_bits());
        let (p, q) = (Float::atan2(y, x), Float::atan2(-y, x));
        assert_eq!(p.to_bits() ^ q.to_bits(), 1 << 63);
        assert_eq!(<f64 as Float>::from_f64(x).to_bits(), x.to_bits());
        assert!(Float::is_finite(x) && Float::ln(x.abs() + 1.0) >= 0.0);
        let z = Complex::new(x, y);
        assert_eq!((z.re, z.im), (x, y));
    });
}
