//! Coefficients and offsets against fixtures and mathematical properties.

#[cfg(test)]
mod common;

use ricemath_fftlog::{Complex, Error, Float, coefficients, low_ringing_offset};

#[cfg(test)]
fn replay<T: Float>() {
    let rows = common::rows("coefficients");
    assert_eq!(rows.len(), 36);
    for r in rows {
        let part = |i: usize| T::from_f64(r.args[i].parse().unwrap());
        let n: usize = r.args[2].parse().unwrap();
        let mut out = vec![Complex::ZERO; n / 2 + 1];
        coefficients(part(0), part(1), n, part(3), part(4), &mut out).unwrap();
        let expected: Vec<f64> = common::list(r.value);
        assert_eq!(expected.len(), 2 * out.len());
        let scale: f64 = r.scale.parse().unwrap();
        let limit = 128.0 * T::EPSILON.to_f64() * scale;
        for (got, want) in out.iter().flat_map(|z| [z.re, z.im]).zip(expected) {
            assert!(
                (got.to_f64() - want).abs() <= limit,
                "{:?}: {got} {want}",
                r.args
            );
        }
    }
    let rows = common::rows("low_ringing_offset");
    assert_eq!(rows.len(), 18);
    for r in rows {
        let part = |i: usize| T::from_f64(r.args[i].parse().unwrap());
        let got = low_ringing_offset(part(0), part(1), part(2), part(3)).unwrap();
        let want: f64 = r.value.parse().unwrap();
        let scale: f64 = r.scale.parse().unwrap();
        assert!((got.to_f64() - want).abs() <= 128.0 * T::EPSILON.to_f64() * scale);
    }
}

#[test]
fn fixtures_agree_in_both_precisions() {
    replay::<f64>();
    replay::<f32>();
}

#[cfg(test)]
fn properties<T: Float>() {
    for n in [1, 2, 3, 7, 16, 31, 64, 127] {
        for mu in [-0.75, 0.0, 0.5, 3.0] {
            let dln = T::from_f64(0.2);
            let mut out = vec![Complex::ZERO; n / 2 + 2];
            let tail = Complex::new(T::from_f64(7.0), T::from_f64(9.0));
            out[n / 2 + 1] = tail;
            coefficients(T::from_f64(mu), T::ZERO, n, dln, T::from_f64(0.3), &mut out).unwrap();
            assert_eq!(out[n / 2 + 1], tail);
            for z in &out[..=n / 2] {
                assert!((z.re.hypot(z.im).to_f64() - 1.0).abs() <= 8.0 * T::EPSILON.to_f64());
            }
        }
    }
    for bias in [-0.2, 0.0, 0.2] {
        for initial in [-10.0, -0.1, 0.0, 0.7, 10.0] {
            let mu = T::from_f64(0.5);
            let bias = T::from_f64(bias);
            let dln = T::from_f64(0.2);
            let offset = low_ringing_offset(mu, bias, dln, T::from_f64(initial)).unwrap();
            assert!((offset.to_f64() - initial).abs() <= 0.1 + 16.0 * T::EPSILON.to_f64());
            let mut out = [Complex::ZERO; 9];
            coefficients(mu, bias, 16, dln, offset, &mut out).unwrap();
            assert!(out[8].im.to_f64().abs() <= 256.0 * T::EPSILON.to_f64());
            let again = low_ringing_offset(mu, bias, dln, offset).unwrap();
            assert!((again.to_f64() - offset.to_f64()).abs() <= 16.0 * T::EPSILON.to_f64());
        }
    }
}

#[test]
fn unit_magnitude_and_nearest_real_nyquist() {
    properties::<f64>();
    properties::<f32>();
}

#[cfg(test)]
fn named_error<T: Copy>(result: Result<T, Error>, argument: &str) {
    match result {
        Err(Error::InvalidInput { name, .. } | Error::Length { name, .. }) => {
            assert_eq!(name, argument);
        }
        _ => panic!("expected an argument error for {argument}"),
    }
}

#[test]
fn invalid_arguments_and_short_buffers_do_not_write() {
    for (mu, bias, n, dln, offset, name) in [
        (f64::NAN, 0.0, 8, 0.2, 0.0, "mu"),
        (f64::INFINITY, 0.0, 8, 0.2, 0.0, "mu"),
        (0.0, f64::NAN, 8, 0.2, 0.0, "bias"),
        (0.0, 1.0, 8, 0.2, 0.0, "bias"),
        (0.0, -1.0, 8, 0.2, 0.0, "bias"),
        (-1.0, 0.0, 8, 0.2, 0.0, "bias"),
        (0.0, 0.0, 0, 0.2, 0.0, "n"),
        (0.0, 0.0, 8, 0.0, 0.0, "dln"),
        (0.0, 0.0, 8, -0.2, 0.0, "dln"),
        (0.0, 0.0, 8, f64::NAN, 0.0, "dln"),
        (0.0, 0.0, 8, f64::INFINITY, 0.0, "dln"),
        (0.0, 0.0, 8, f64::MIN_POSITIVE, 0.0, "dln"),
        (0.0, 0.0, 8, 0.2, f64::NAN, "offset"),
        (0.0, 0.0, 8, 0.2, f64::MAX, "offset"),
    ] {
        let mut out = [Complex::new(3.0, 4.0); 5];
        let before = out;
        named_error(coefficients(mu, bias, n, dln, offset, &mut out), name);
        assert_eq!(out, before);
        if name != "n" {
            named_error(
                low_ringing_offset(mu, bias, dln, offset),
                if name == "offset" { "initial" } else { name },
            );
        }
    }
    named_error(
        coefficients(0.0, 0.0, 8, 0.2, 0.0, &mut [Complex::ZERO; 4]),
        "out",
    );
    named_error(coefficients(0.0, 0.0, usize::MAX, 0.2, 0.0, &mut []), "out");
}

#[cfg(test)]
fn extreme_inputs<T: Float>() {
    let values = [
        f64::NAN,
        f64::NEG_INFINITY,
        f64::INFINITY,
        -f64::MAX,
        f64::MAX,
        -1e7,
        1e7,
        -1.0,
        0.0,
        f64::from_bits(1),
        f64::MIN_POSITIVE,
        1e-6,
        0.25,
        1.0,
    ];
    for value in values {
        for argument in 0..4 {
            let mut args = [T::ZERO, T::ZERO, T::from_f64(0.25), T::ZERO];
            args[argument] = T::from_f64(value);
            let mut out = [Complex::ZERO; 9];
            if coefficients(args[0], args[1], 16, args[2], args[3], &mut out).is_ok() {
                assert!(out.iter().all(|z| z.re.is_finite() && z.im.is_finite()));
            }
            if let Ok(offset) = low_ringing_offset(args[0], args[1], args[2], args[3]) {
                assert!(offset.is_finite());
            }
        }
    }
}

#[test]
fn extreme_inputs_return_without_panics_in_both_precisions() {
    extreme_inputs::<f64>();
    extreme_inputs::<f32>();
    assert!(matches!(
        coefficients(1000.0_f64, 900.0, 1, 0.25, 0.0, &mut [Complex::ZERO; 1]),
        Err(Error::Overflow {
            function: "coefficients"
        })
    ));
    assert!(matches!(
        coefficients(100.0_f32, 50.0, 1, 0.25, 0.0, &mut [Complex::ZERO; 1]),
        Err(Error::Overflow {
            function: "coefficients"
        })
    ));
}
