//! The plain calls and their results do not change: `tests/data/plain_api.tsv` has each call and its result.
//! `{:?}` of a float is the shortest text that gives the same bits. The gate runs this test on x86-64 and on
//! ARM64, so the file also proves the same bits on both. After a wanted change run it with `WRITE_PINS=1`.
// Not here: hankel_ogata_nodes: a function of the C header only.

use core::fmt::Debug;
use ricemath_fftlog::*;
use std::collections::BTreeMap;

/// The call as text, and its result. A buffer that the call fills is a part of the result.
macro_rules! pins {
    ($($call:expr;)+) => { [$((stringify!($call), text(&$call))),+] };
}

#[cfg(test)]
fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}

/// Input values that are not round numbers.
#[cfg(test)]
const INPUT: [f64; 8] = [0.31, 1.7, -0.93, 2.41, 0.067, -1.29, 0.88, 1.13];

#[cfg(test)]
fn input<T: Float>() -> Vec<T> {
    INPUT.iter().map(|&v| T::from_f64(v)).collect()
}

#[cfg(test)]
fn zero<T: Float>(n: usize) -> Vec<Complex<T>> {
    vec![Complex::new(T::ZERO, T::ZERO); n]
}

type Transform<T> = fn(&[T], T, T, T, T, &mut [T], &mut [Complex<T>]) -> Result<(), Error>;

/// A real transform (`fht`, `ifht`, `spherical_bessel`, `ispherical_bessel`) on `INPUT`.
#[cfg(test)]
fn transform<T: Float>(call: Transform<T>, p: [f64; 4]) -> Result<Vec<T>, Error> {
    let [mu, dln, offset, bias] = p.map(T::from_f64);
    let mut out = vec![T::ZERO; 8];
    let mut scratch = zero(fht_scratch_len(8).unwrap());
    call(&input::<T>(), mu, dln, offset, bias, &mut out, &mut scratch)?;
    Ok(out)
}

type WithStd<T> =
    fn(&[T], &[T], [T; 4], &mut [T], &mut [T], &mut [Complex<T>]) -> Result<(), Error>;

/// A transform with standard deviations (`fht_u` and the others).
#[cfg(test)]
fn with_std<T: Float>(call: WithStd<T>, p: [f64; 4]) -> Result<(Vec<T>, Vec<T>), Error> {
    let sigma: Vec<T> = INPUT.iter().map(|v| T::from_f64(v.abs() * 0.01)).collect();
    let mut out = vec![T::ZERO; 8];
    let mut out_std = vec![T::ZERO; 8];
    let mut scratch = zero(fht_u_scratch_len(8).unwrap());
    let p = p.map(T::from_f64);
    call(
        &input::<T>(),
        &sigma,
        p,
        &mut out,
        &mut out_std,
        &mut scratch,
    )?;
    Ok((out, out_std))
}

#[cfg(test)]
fn coeffs<T: Float>(
    mu: f64,
    bias: f64,
    n: usize,
    dln: f64,
    offset: f64,
) -> Result<Vec<Complex<T>>, Error> {
    let mut out = zero(n);
    let [mu, bias, dln, offset] = [mu, bias, dln, offset].map(T::from_f64);
    coefficients(mu, bias, n, dln, offset, &mut out)?;
    Ok(out)
}

#[cfg(test)]
fn grid<T: Float>(center: f64, dln: f64) -> Result<Vec<T>, Error> {
    let mut out = vec![T::ZERO; 6];
    log_grid(T::from_f64(center), T::from_f64(dln), &mut out)?;
    Ok(out)
}

#[cfg(test)]
fn mellin_pair<T: Float>() -> Result<(Vec<Complex<T>>, Vec<T>), Error> {
    let (dln, c) = (T::from_f64(0.11), T::from_f64(0.4));
    let mut m = zero(8);
    let mut scratch = zero(mellin_scratch_len(8).unwrap());
    mellin(&input::<T>(), dln, c, &mut m, &mut scratch)?;
    let mut back = vec![T::ZERO; 8];
    inverse_mellin(&m, dln, c, &mut back, &mut scratch)?;
    Ok((m, back))
}

#[cfg(test)]
type MellinStd<T> = (Vec<Complex<T>>, Vec<[T; 3]>);

#[cfg(test)]
fn mellin_std<T: Float>() -> Result<MellinStd<T>, Error> {
    let sigma: Vec<T> = INPUT.iter().map(|v| T::from_f64(v.abs() * 0.02)).collect();
    let mut m = zero(8);
    let mut var = vec![[T::ZERO; 3]; 8];
    let mut scratch = zero(
        mellin_scratch_len(8)
            .unwrap()
            .max(fht_u_scratch_len(8).unwrap())
            * 2,
    );
    let (dln, c) = (T::from_f64(0.11), T::from_f64(0.4));
    mellin_u(
        &input::<T>(),
        &sigma,
        dln,
        c,
        &mut m,
        &mut var,
        &mut scratch,
    )?;
    Ok((m, var))
}

#[cfg(test)]
fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}

/// The calls of `old` that are absent or have another result in `new`. A new call is not a change.
#[cfg(test)]
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}

#[cfg(test)]
fn gamma_calls() -> Vec<(&'static str, String)> {
    pins! {
        ln_gamma(Complex::new(2.3_f64, 1.7));
        ln_gamma(Complex::new(0.37_f64, -4.9));
        ln_gamma(Complex::new(41.3_f64, 0.21));
        ln_gamma(Complex::new(2.3_f32, 1.7));
        ln_gamma(Complex::new(0.37_f32, -4.9));
        Complex::new(1.25_f64, -0.5);
        Complex::new(1.25_f32, -0.5);
        low_ringing_offset(0.5_f64, -0.3, 0.11, 0.2);
        low_ringing_offset(1.5_f64, 0.2, 0.073, -0.4);
        low_ringing_offset(0.5_f32, -0.3, 0.11, 0.2);
        low_ringing_offset(1.5_f32, 0.2, 0.073, -0.4);
        coeffs::<f64>(0.5, -0.3, 8, 0.11, 0.2);
        coeffs::<f64>(1.5, 0.2, 9, 0.073, -0.4);
        coeffs::<f32>(0.5, -0.3, 8, 0.11, 0.2);
        coeffs::<f32>(1.5, 0.2, 9, 0.073, -0.4);
        grid::<f64>(1.37, 0.11);
        grid::<f32>(1.37, 0.11);
        reciprocal_center(1.37_f64, 0.2);
        reciprocal_center(0.61_f64, -0.43);
        reciprocal_center(1.37_f32, 0.2);
        reciprocal_center(0.61_f32, -0.43);
        fht_scratch_len(8);
        fht_scratch_len(1000);
        mellin_scratch_len(8);
        mellin_scratch_len(1000);
        fht_u_scratch_len(8);
        fht_u_scratch_len(1000);
    }
    .to_vec()
}

#[cfg(test)]
fn transform_calls() -> Vec<(&'static str, String)> {
    pins! {
        transform(fht::<f64>, [0.5, 0.11, 0.2, -0.3]);
        transform(fht::<f64>, [1.5, 0.073, -0.4, 0.2]);
        transform(fht::<f32>, [0.5, 0.11, 0.2, -0.3]);
        transform(ifht::<f64>, [0.5, 0.11, 0.2, -0.3]);
        transform(ifht::<f64>, [1.5, 0.073, -0.4, 0.2]);
        transform(ifht::<f32>, [0.5, 0.11, 0.2, -0.3]);
        transform(spherical_bessel::<f64>, [1.0, 0.11, 0.2, 0.1]);
        transform(spherical_bessel::<f64>, [2.5, 0.073, -0.4, 0.3]);
        transform(spherical_bessel::<f32>, [1.0, 0.11, 0.2, 0.1]);
        transform(ispherical_bessel::<f64>, [1.0, 0.11, 0.2, 0.1]);
        transform(ispherical_bessel::<f64>, [2.5, 0.073, -0.4, 0.3]);
        transform(ispherical_bessel::<f32>, [1.0, 0.11, 0.2, 0.1]);
        mellin_pair::<f64>();
        mellin_pair::<f32>();
        mellin_std::<f64>();
        mellin_std::<f32>();
    }
    .to_vec()
}

#[cfg(test)]
fn other_calls() -> Vec<(&'static str, String)> {
    pins! {
        with_std(fht_u::<f64>, [0.5, 0.11, 0.2, -0.3]);
        with_std(fht_u::<f32>, [0.5, 0.11, 0.2, -0.3]);
        with_std(ifht_u::<f64>, [0.5, 0.11, 0.2, -0.3]);
        with_std(ifht_u::<f32>, [0.5, 0.11, 0.2, -0.3]);
        with_std(spherical_bessel_u::<f64>, [1.0, 0.11, 0.2, 0.1]);
        with_std(spherical_bessel_u::<f32>, [1.0, 0.11, 0.2, 0.1]);
        with_std(ispherical_bessel_u::<f64>, [1.0, 0.11, 0.2, 0.1]);
        with_std(ispherical_bessel_u::<f32>, [1.0, 0.11, 0.2, 0.1]);
        amplitude_phase_std(1.3_f64, -0.7, 0.04, 0.09, 0.01);
        amplitude_phase_std(0.2_f64, 2.9, 0.013, 0.021, -0.005);
        amplitude_phase_std(1.3_f32, -0.7, 0.04, 0.09, 0.01);
        hankel_ogata(|x| x / (1.0 + x * x * x * x), 0, 1.3, 200, 0.05);
        hankel_ogata(|x| x / (1.0 + x * x * x * x), 1, 0.7, 300, 0.03);
        hankel_ogata(|x| x * x / (1.0 + x * x * x * x * x * x), 2, 2.1, 300, 0.03);
        <f64 as Float>::from_f64(0.1);
        <f32 as Float>::from_f64(0.1);
        Float::to_f64(0.3_f32);
        Float::to_f64(0.3_f64);
        Float::is_finite(0.3_f64);
        Float::is_finite(f32::INFINITY);
        Float::ln(2.7_f64);
        Float::ln(2.7_f32);
        Float::atan2(0.7_f64, -1.9);
        Float::atan2(0.7_f32, -1.9);
        Float::hypot(0.7_f64, -1.9);
        Float::hypot(0.7_f32, -1.9);
    }
    .to_vec()
}

#[cfg(test)]
fn calls() -> String {
    let mut out = String::new();
    for (call, result) in [gamma_calls(), transform_calls(), other_calls()].concat() {
        let call: Vec<&str> = call.split_whitespace().collect();
        out += &(call.join(" ") + "\t" + &result + "\n");
    }
    out
}

#[test]
fn the_plain_calls_and_their_bits_are_unchanged() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        std::fs::write(path, calls()).unwrap();
    }
    let changed = changes(&std::fs::read_to_string(path).unwrap(), &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(
        changes("f(1.0)\t2.0\n", "f(1.0)\t2.0\ng(1.0)\t3.0\n"),
        [""; 0]
    );
    for new in ["f(1.0)\t2.0000000000000004\n", ""] {
        assert!(changes("f(1.0)\t2.0\n", new)[0].starts_with("f(1.0): was 2.0"));
    }
}

#[test]
fn the_version_of_libm_is_exact() {
    let cargo = include_str!("../Cargo.toml");
    assert!(
        cargo.contains("\"=0.2.16\""),
        "libm needs `=0.2.16` in Cargo.toml"
    );
}
