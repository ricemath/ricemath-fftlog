//! Transform fixtures, inverse properties, and input rules.

#[cfg(test)]
mod common;

use ricemath_fftlog::{Complex, Error, Float, fht, fht_scratch_len, ifht, low_ringing_offset};

#[cfg(test)]
fn replay<T: Float>() {
    let rows = common::rows("fht");
    assert_eq!(rows.len(), 18);
    for row in rows {
        let part = |i: usize| T::from_f64(row.args[i].parse().unwrap());
        let a: Vec<T> = common::list::<f64>(row.args[4])
            .into_iter()
            .map(T::from_f64)
            .collect();
        let mut out = vec![T::ZERO; a.len()];
        let mut scratch = vec![Complex::ZERO; fht_scratch_len(a.len()).unwrap()];
        fht(
            &a,
            part(0),
            part(2),
            part(3),
            part(1),
            &mut out,
            &mut scratch,
        )
        .unwrap();
        let scale: f64 = row.scale.parse().unwrap();
        let expected = common::list::<f64>(row.value);
        assert_eq!(out.len(), expected.len());
        for (got, want) in out.iter().zip(expected) {
            assert!(
                (got.to_f64() - want).abs() <= 512.0 * T::EPSILON.to_f64() * scale,
                "n={} got={got} want={want}",
                a.len()
            );
        }
    }
    let rows = common::rows("gaussian_pair");
    assert_eq!(rows.len(), 2);
    for row in rows {
        let mu = T::from_f64(row.args[0].parse().unwrap());
        let dln: f64 = row.args[1].parse().unwrap();
        let a: Vec<T> = common::list::<f64>(row.args[2])
            .into_iter()
            .map(T::from_f64)
            .collect();
        let mut out = vec![T::ZERO; a.len()];
        let mut scratch = vec![Complex::ZERO; fht_scratch_len(a.len()).unwrap()];
        fht(
            &a,
            mu,
            T::from_f64(dln),
            T::ZERO,
            T::ZERO,
            &mut out,
            &mut scratch,
        )
        .unwrap();
        let mut x = -127.5 * dln;
        let selected: Vec<f64> = out
            .iter()
            .filter_map(|v| {
                let k = x.exp();
                x += dln;
                (k > 0.1 && k < 5.0).then(|| v.to_f64())
            })
            .collect();
        let expected = common::list::<f64>(row.value);
        assert_eq!(selected.len(), expected.len());
        let scale: f64 = row.scale.parse().unwrap();
        let mut worst = 0.0_f64;
        for (got, want) in selected.into_iter().zip(expected) {
            worst = worst.max((got - want).abs());
        }
        eprintln!(
            "Gaussian mu={mu}, epsilon={}, max error={worst}",
            T::EPSILON
        );
        assert!(worst <= (1.6e-6 + 8.0 * T::EPSILON.to_f64()) * scale);
    }
}

#[test]
fn fixtures_agree_in_both_precisions() {
    replay::<f64>();
    replay::<f32>();
}

#[cfg(test)]
fn round_trips<T: Float>() {
    for n in [1, 2, 3, 5, 7, 16, 31, 97, 127, 257] {
        for bias in [-0.25, 0.0, 0.25] {
            let mut phase = 0.0_f64;
            let a: Vec<T> = (0..n)
                .map(|_| {
                    phase += 0.37;
                    T::from_f64(phase.sin())
                })
                .collect();
            let mu = T::from_f64(0.5);
            let dln = T::from_f64(0.03125);
            let bias = T::from_f64(bias);
            for offset in [T::ZERO, low_ringing_offset(mu, bias, dln, T::ZERO).unwrap()] {
                let mut out = vec![T::from_f64(17.0); n + 1];
                let mut back = out.clone();
                let len = fht_scratch_len(n).unwrap();
                let sentinel = Complex::new(T::from_f64(13.0), T::from_f64(19.0));
                let mut scratch = vec![sentinel; len + 1];
                fht(&a, mu, dln, offset, bias, &mut out, &mut scratch).unwrap();
                ifht(&out[..n], mu, dln, offset, bias, &mut back, &mut scratch).unwrap();
                assert_eq!(out[n], T::from_f64(17.0));
                assert_eq!(back[n], T::from_f64(17.0));
                assert_eq!(scratch[len], sentinel);
                for (got, want) in back.iter().zip(&a) {
                    assert!(
                        (got.to_f64() - want.to_f64()).abs() <= 4096.0 * T::EPSILON.to_f64(),
                        "n={n} got={got} want={want}"
                    );
                }
            }
        }
    }
}

#[test]
fn inverse_recovers_input_at_unlisted_sizes() {
    round_trips::<f64>();
    round_trips::<f32>();
}

#[cfg(test)]
fn named_error(result: Result<(), Error>, argument: &str) {
    match result {
        Err(Error::InvalidInput { name, .. } | Error::Length { name, .. }) => {
            assert_eq!(name, argument);
        }
        other => panic!("expected {argument}: {other:?}"),
    }
}

#[test]
fn invalid_arguments_and_short_buffers_do_not_write() {
    for inverse in [false, true] {
        for (mu, dln, offset, bias, name) in [
            (f64::NAN, 0.25, 0.0, 0.0, "mu"),
            (0.0, 0.0, 0.0, 0.0, "dln"),
            (0.0, -1.0, 0.0, 0.0, "dln"),
            (0.0, f64::NAN, 0.0, 0.0, "dln"),
            (0.0, f64::MIN_POSITIVE, 0.0, 0.0, "dln"),
            (0.0, 0.25, f64::INFINITY, 0.0, "offset"),
            (0.0, 0.25, 0.0, f64::NAN, "bias"),
            (0.0, 0.25, 0.0, 1.0, "bias"),
        ] {
            let mut out = [7.0; 3];
            let mut scratch = vec![Complex::ZERO; fht_scratch_len(3).unwrap()];
            let transform = if inverse { ifht } else { fht };
            named_error(
                transform(&[1.0; 3], mu, dln, offset, bias, &mut out, &mut scratch),
                name,
            );
            assert_eq!(out, [7.0; 3]);
        }
        let transform = if inverse { ifht } else { fht };
        named_error(transform(&[], 0.0, 0.25, 0.0, 0.0, &mut [], &mut []), "a");
        named_error(
            transform(
                &[f64::NAN],
                0.0,
                0.25,
                0.0,
                0.0,
                &mut [7.0],
                &mut [Complex::ZERO; 2],
            ),
            "a",
        );
        named_error(
            transform(&[1.0; 3], 0.0, 0.25, 0.0, 0.0, &mut [7.0; 2], &mut []),
            "out",
        );
        named_error(
            transform(&[1.0; 3], 0.0, 0.25, 0.0, 0.0, &mut [7.0; 3], &mut []),
            "scratch",
        );
    }
    assert_eq!(fht_scratch_len(0), None);
    assert_eq!(fht_scratch_len(usize::MAX), None);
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
    for inverse in [false, true] {
        let transform = if inverse { ifht } else { fht };
        for n in [1, 2, 3, 8] {
            let mut scratch = vec![Complex::ZERO; fht_scratch_len(n).unwrap()];
            for value in values {
                for argument in 0..5 {
                    let mut parameters = [T::ZERO, T::from_f64(0.25), T::ZERO, T::ZERO];
                    let mut a = vec![T::ONE; n];
                    if argument == 4 {
                        a[0] = T::from_f64(value);
                    } else {
                        parameters[argument] = T::from_f64(value);
                    }
                    let [mu, dln, offset, bias] = parameters;
                    let mut out = vec![T::from_f64(7.0); n];
                    match transform(&a, mu, dln, offset, bias, &mut out, &mut scratch) {
                        Ok(()) => assert!(out.iter().all(|v| v.is_finite())),
                        Err(_) => assert!(out.iter().all(|v| *v == T::from_f64(7.0))),
                    }
                }
            }
        }
    }
}

#[test]
fn extreme_inputs_return_without_panics_in_both_precisions() {
    extreme_inputs::<f64>();
    extreme_inputs::<f32>();
}

#[test]
fn every_short_buffer_is_rejected() {
    for n in [1, 2, 3, 8, 17] {
        for inverse in [false, true] {
            let transform = if inverse { ifht } else { fht };
            let a = vec![1.0_f64; n];
            let needed = fht_scratch_len(n).unwrap();
            let mut scratch = vec![Complex::ZERO; needed];
            for short in 0..n {
                named_error(
                    transform(&a, 0.0, 0.25, 0.0, 0.0, &mut vec![7.0; short], &mut scratch),
                    "out",
                );
            }
            let mut out = vec![7.0; n];
            for short in 0..needed {
                named_error(
                    transform(&a, 0.0, 0.25, 0.0, 0.0, &mut out, &mut scratch[..short]),
                    "scratch",
                );
                assert_eq!(out, vec![7.0; n]);
            }
        }
    }
}
