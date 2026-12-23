//! Temporary benchmark, not committed.
use ricemath_fftlog::{fht, Complex};
use std::time::Instant;

fn main() {
    let n = 1024usize;
    let dln = 0.02f64;
    let mut a = vec![0.0f64; n];
    for (i, v) in a.iter_mut().enumerate() {
        *v = (-(i as f64) * dln).exp() * (1.0 + (i as f64 * 0.01).sin());
    }
    let mut out = vec![0.0f64; n];
    let mut scratch = vec![Complex::<f64>::ZERO; n * 3];
    let reps = 2000;
    let mut best = f64::MAX;
    for _ in 0..5 {
        let t = Instant::now();
        for _ in 0..reps {
            fht(&a, 0.0, dln, 0.0, 0.0, &mut out, &mut scratch).unwrap();
            std::hint::black_box(&out);
        }
        let per = t.elapsed().as_secs_f64() / reps as f64;
        if per < best {
            best = per;
        }
    }
    println!("fht n={n} best_us={:.3} checksum={:e}", best * 1e6, out[3]);
}
