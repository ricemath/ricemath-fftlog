//! Print the measured error of `fht` and `hankel_ogata` for a fast and a slow fall-off.
//!
//! Run: `cargo run --offline --release --example error_table`.

use std::io::Write;

use ricemath_fftlog::{Complex, fht, fht_scratch_len, hankel_ogata};

/// The Hankel transform of order 0 of `f(x)` is `integral f(x) J_0(k x) x dx`.
fn fftlog_error(f: fn(f64) -> f64, exact: fn(f64) -> f64) -> f64 {
    let (n, dln) = (256_usize, 0.1);
    let mut a = Vec::new();
    for j in 0..n {
        let x = (f64::from(u32::try_from(j).unwrap_or(0)) - 127.5) * dln;
        let r = x.exp();
        a.push(r * f(r));
    }
    let mut out = vec![0.0; n];
    let mut scratch = vec![Complex::ZERO; fht_scratch_len(n).unwrap_or(0)];
    let status = fht(&a, 0.0, dln, 0.0, 0.0, &mut out, &mut scratch);
    assert!(status.is_ok());
    let mut worst: f64 = 0.0;
    for (j, v) in out.iter().enumerate() {
        let x = (f64::from(u32::try_from(j).unwrap_or(0)) - 127.5) * dln;
        if x.abs() < 2.0 {
            let k = x.exp();
            worst = worst.max((v / k - exact(k)).abs());
        }
    }
    worst
}

/// The largest error of the rule of Ogata at `k` = 0.3, 1 and 3.
fn ogata_error(f: fn(f64) -> f64, exact: fn(f64) -> f64, h: f64, n: usize) -> f64 {
    let mut worst: f64 = 0.0;
    for k in [0.3, 1.0, 3.0] {
        if let Ok((v, _)) = hankel_ogata(f, 0, k, n, h) {
            worst = worst.max((v - exact(k)).abs());
        }
    }
    worst
}

/// A function and its exact transform.
type Pair = (fn(f64) -> f64, fn(f64) -> f64);

fn main() {
    let mut out = std::io::stdout();
    let fast: Pair = (|x| (-0.5 * x * x).exp(), |k| (-0.5 * k * k).exp());
    let slow: Pair = (|x| (1.0 + x * x).powf(-1.5), |k| (-k).exp());
    for (name, (f, exact)) in [("fast: exp(-x^2/2)", fast), ("slow: (1+x^2)^(-3/2)", slow)] {
        writeln!(out, "{name}").ok();
        writeln!(
            out,
            "  fht, n=256, dln=0.1, |ln k|<2: {:.2e}",
            fftlog_error(f, exact)
        )
        .ok();
        for (h, n) in [(0.0125, 700), (0.005, 2000)] {
            writeln!(
                out,
                "  ogata, h={h}, n={n}, k in 0.3,1,3: {:.2e}",
                ogata_error(f, exact, h, n)
            )
            .ok();
        }
    }
}
