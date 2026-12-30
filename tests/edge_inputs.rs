//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.
// Not here: hankel_ogata_nodes: a function of the C header only.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_fftlog::*;
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// Runs the call; a panic gives the name of the function.
#[cfg(test)]
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// The second form of `run`: NaN is a permitted input and result. Only the `Float` wrappers of libm and
/// `Complex::new` use it: they are total functions, and NaN in gives NaN out by the IEEE 754 rule.
#[cfg(test)]
fn run_nan_permitted<R: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> R) {
    assert!(
        catch_unwind(AssertUnwindSafe(call)).is_ok(),
        "panic in {name}{a:?}"
    );
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
#[cfg(test)]
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

/// A list of eight values; two of them come from the arguments.
#[cfg(test)]
fn list<T: Float>(x: f64, y: f64) -> Vec<T> {
    let mut v = [0.31, 1.7, -0.93, 2.41, 0.067, -1.29, 0.88, 1.13];
    v[1] = x;
    v[5] = y;
    v.iter().map(|&a| T::from_f64(a)).collect()
}

#[cfg(test)]
fn buffer<T: Float>(n: usize) -> Vec<Complex<T>> {
    vec![Complex::new(T::ZERO, T::ZERO); n]
}

#[cfg(test)]
fn t<T: Float>(x: f64) -> T {
    T::from_f64(x)
}

macro_rules! real_transforms {
    ($t:ty; $($name:ident),+) => {
        sweeps! {$(
            $name(x = 1.7, y = -1.29, mu = 0.5, dln = 0.11, offset = 0.2, bias = -0.3) => {
                let mut out = [<$t as Float>::ZERO; 8];
                let mut s = buffer::<$t>(fht_scratch_len(8).unwrap());
                $name(&list::<$t>(x, y), t(mu), t(dln), t(offset), t(bias), &mut out, &mut s).map(|()| out)
            };
        )+}
    };
}

macro_rules! std_transforms {
    ($t:ty; $($name:ident),+) => {
        sweeps! {$(
            $name(x = 1.7, s = 0.02, mu = 0.5, dln = 0.11, offset = 0.2, bias = -0.3) => {
                let (mut out, mut out_std) = ([<$t as Float>::ZERO; 8], [<$t as Float>::ZERO; 8]);
                let mut sc = buffer::<$t>(fht_u_scratch_len(8).unwrap());
                let sigma = vec![t::<$t>(s); 8];
                let p = [t(mu), t(dln), t(offset), t(bias)];
                $name(&list::<$t>(x, x), &sigma, p, &mut out, &mut out_std, &mut sc).map(|()| (out, out_std))
            };
        )+}
    };
}

#[test]
fn scalar_functions() {
    sweeps! {
        ln_gamma(re = 2.3, im = 1.7) => ln_gamma(Complex::new(re, im));
        ln_gamma_f32(re = 2.3, im = 1.7) => ln_gamma(Complex::new(t::<f32>(re), t::<f32>(im)));
        low_ringing_offset(mu = 0.5, bias = -0.3, dln = 0.11, initial = 0.2) => low_ringing_offset(mu, bias, dln, initial);
        low_ringing_offset_f32(mu = 0.5, bias = -0.3, dln = 0.11, initial = 0.2) =>
            low_ringing_offset(t::<f32>(mu), t::<f32>(bias), t::<f32>(dln), t::<f32>(initial));
        reciprocal_center(center = 1.37, offset = 0.2) => reciprocal_center(center, offset);
        reciprocal_center_f32(center = 1.37, offset = 0.2) => reciprocal_center(t::<f32>(center), t::<f32>(offset));
        log_grid(center = 1.37, dln = 0.11) => {
            let mut out = [0.0; 6];
            log_grid(center, dln, &mut out).map(|()| out)
        };
        log_grid_f32(center = 1.37, dln = 0.11) => {
            let mut out = [0.0_f32; 6];
            log_grid(t::<f32>(center), t::<f32>(dln), &mut out).map(|()| out)
        };
        coefficients(mu = 0.5, bias = -0.3, dln = 0.11, offset = 0.2) => {
            let mut out = buffer::<f64>(8);
            coefficients(mu, bias, 8, dln, offset, &mut out).map(|()| out)
        };
        coefficients_f32(mu = 0.5, bias = -0.3, dln = 0.11, offset = 0.2) => {
            let mut out = buffer::<f32>(8);
            coefficients(t::<f32>(mu), t::<f32>(bias), 8, t::<f32>(dln), t::<f32>(offset), &mut out).map(|()| out)
        };
        amplitude_phase_std(re = 1.3, im = -0.7, vr = 0.04, vi = 0.09, cov = 0.01) =>
            amplitude_phase_std(re, im, vr, vi, cov);
        amplitude_phase_std_f32(re = 1.3, im = -0.7, vr = 0.04, vi = 0.09, cov = 0.01) =>
            amplitude_phase_std(t::<f32>(re), t::<f32>(im), t::<f32>(vr), t::<f32>(vi), t::<f32>(cov));
    }
}

#[test]
fn transforms_f64() {
    real_transforms!(f64; fht, ifht, spherical_bessel, ispherical_bessel);
    std_transforms!(f64; fht_u, ifht_u, spherical_bessel_u, ispherical_bessel_u);
}

#[test]
fn transforms_f32() {
    real_transforms!(f32; fht, ifht, spherical_bessel, ispherical_bessel);
    std_transforms!(f32; fht_u, ifht_u, spherical_bessel_u, ispherical_bessel_u);
}

#[test]
fn mellin_functions() {
    sweeps! {
        mellin(x = 1.7, y = -1.29, dln = 0.11, c = 0.4) => {
            let mut m = buffer::<f64>(8);
            let mut s = buffer::<f64>(mellin_scratch_len(8).unwrap());
            mellin(&list::<f64>(x, y), dln, c, &mut m, &mut s).map(|()| m)
        };
        inverse_mellin(x = 1.7, y = -1.29, dln = 0.11, c = 0.4) => {
            let m: Vec<Complex<f64>> = list::<f64>(x, y).iter().map(|&v| Complex::new(v, 0.5 * v)).collect();
            let mut out = [0.0; 8];
            let mut s = buffer::<f64>(mellin_scratch_len(8).unwrap());
            inverse_mellin(&m, dln, c, &mut out, &mut s).map(|()| out)
        };
        mellin_u(x = 1.7, s = 0.02, dln = 0.11, c = 0.4) => {
            let mut m = buffer::<f64>(8);
            let mut var = [[0.0; 3]; 8];
            let mut sc = buffer::<f64>(2 * fht_u_scratch_len(8).unwrap());
            mellin_u(&list::<f64>(x, x), &[s; 8], dln, c, &mut m, &mut var, &mut sc).map(|()| (m, var))
        };
        mellin_f32(x = 1.7, y = -1.29, dln = 0.11, c = 0.4) => {
            let mut m = buffer::<f32>(8);
            let mut s = buffer::<f32>(mellin_scratch_len(8).unwrap());
            mellin(&list::<f32>(x, y), t::<f32>(dln), t::<f32>(c), &mut m, &mut s).map(|()| m)
        };
        mellin_u_f32(x = 1.7, s = 0.02, dln = 0.11, c = 0.4) => {
            let mut m = buffer::<f32>(8);
            let mut var = [[0.0_f32; 3]; 8];
            let mut sc = buffer::<f32>(2 * fht_u_scratch_len(8).unwrap());
            mellin_u(&list::<f32>(x, x), &[t::<f32>(s); 8], t::<f32>(dln), t::<f32>(c), &mut m, &mut var, &mut sc)
                .map(|()| (m, var))
        };
    }
}

#[test]
fn hankel_ogata_floats() {
    sweeps! {
        hankel_ogata(k = 1.3, h = 0.05, scale = 1.0) =>
            hankel_ogata(|x| scale * x / (1.0 + x * x * x * x), 0, k, 50, h);
    }
}

#[test]
fn whole_numbers() {
    for nu in [0, -1, i32::MIN, i32::MAX] {
        for n in [0, 1] {
            let f = |x: f64| x / (1.0 + x * x * x * x);
            let name = format!("hankel_ogata(nu={nu}, n={n})");
            run(&name, &[], || hankel_ogata(f, nu, 1.3, n, 0.05));
        }
    }
    for n in [0, 1, usize::MAX] {
        run("fht_scratch_len", &[], || {
            Ok::<_, Error>(fht_scratch_len(n))
        });
        run("mellin_scratch_len", &[], || {
            Ok::<_, Error>(mellin_scratch_len(n))
        });
        run("fht_u_scratch_len", &[], || {
            Ok::<_, Error>(fht_u_scratch_len(n))
        });
    }
    // `hankel_ogata` with n = usize::MAX runs one step for each n: it is a long run, not a fault.
    for n in [0, 1, usize::MAX] {
        let mut out: [Complex<f64>; 0] = [];
        run("coefficients", &[], || {
            coefficients(0.5, -0.3, n, 0.11, 0.2, &mut out)
        });
    }
}

#[test]
fn empty_and_wrong_length_lists() {
    let a = [0.31, 1.7, -0.93, 2.41];
    for len in [0, 1, 3, 4, 5] {
        let mut out = vec![0.0; len];
        let mut std_out = vec![0.0; len];
        let mut s = buffer::<f64>(len);
        run("fht", &[], || {
            fht(&a, 0.5, 0.11, 0.2, -0.3, &mut out, &mut s)
        });
        run("ifht", &[], || {
            ifht(&a, 0.5, 0.11, 0.2, -0.3, &mut out, &mut s)
        });
        run("spherical_bessel", &[], || {
            spherical_bessel(&a, 1.0, 0.11, 0.2, 0.1, &mut out, &mut s)
        });
        run("ispherical_bessel", &[], || {
            ispherical_bessel(&a, 1.0, 0.11, 0.2, 0.1, &mut out, &mut s)
        });
        run("log_grid", &[], || log_grid(1.0, 0.1, &mut out));
        let p = [0.5, 0.11, 0.2, -0.3];
        let sigma = vec![0.01; len];
        run("fht_u", &[], || {
            fht_u(&a, &sigma, p, &mut out, &mut std_out, &mut s)
        });
        run("ifht_u", &[], || {
            ifht_u(&a, &sigma, p, &mut out, &mut std_out, &mut s)
        });
        run("spherical_bessel_u", &[], || {
            spherical_bessel_u(&a, &sigma, p, &mut out, &mut std_out, &mut s)
        });
        run("ispherical_bessel_u", &[], || {
            ispherical_bessel_u(&a, &sigma, p, &mut out, &mut std_out, &mut s)
        });
        let mut m = buffer::<f64>(len);
        run("mellin", &[], || mellin(&a, 0.11, 0.4, &mut m, &mut s));
        run("inverse_mellin", &[], || {
            inverse_mellin(&m, 0.11, 0.4, &mut out, &mut s)
        });
        let mut var = vec![[0.0; 3]; len];
        run("mellin_u", &[], || {
            mellin_u(&a, &sigma, 0.11, 0.4, &mut m, &mut var, &mut s)
        });
        run("coefficients", &[], || {
            coefficients(0.5, -0.3, 4, 0.11, 0.2, &mut m)
        });
    }
    for input in [&[][..], &a[..1], &a[..2]] {
        let mut out = [0.0; 4];
        let mut s = buffer::<f64>(64);
        run("fht", &[], || {
            fht(input, 0.5, 0.11, 0.2, -0.3, &mut out, &mut s)
        });
        run("mellin", &[], || {
            mellin(input, 0.11, 0.4, &mut s.clone(), &mut s)
        });
    }
}

#[test]
fn float_wrappers_and_complex_new_permit_nan() {
    let [x, y] = [0.1, -2.0];
    for u in SPECIAL {
        for v in SPECIAL {
            run_nan_permitted("Complex::new", &[u, v], || Complex::new(u, v));
            run_nan_permitted("from_f64", &[u], || <f32 as Float>::from_f64(u));
            run_nan_permitted("to_f64", &[u], || Float::to_f64(t::<f32>(u)));
            run_nan_permitted("is_finite", &[u], || Float::is_finite(u));
            run_nan_permitted("ln", &[u], || Float::ln(u));
            run_nan_permitted("atan2", &[u, v], || Float::atan2(u, v));
            run_nan_permitted("hypot", &[u, v], || Float::hypot(u, v));
        }
    }
    assert!(Float::ln(x).is_finite() && Float::hypot(x, y).is_finite());
}
