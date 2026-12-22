//! Transform `r^(mu+1) exp(-r^2/2)` from the grid to its partner grid.
//! The exact result is `k^(mu+1) exp(-k^2/2)`: the function is its own transform.

use ricemath_fftlog::{Complex, fht, fht_scratch_len, log_grid, reciprocal_center};
use std::io::Write;

fn main() -> Result<(), ricemath_fftlog::Error> {
    const N: usize = 128;
    let (mu, dln, offset) = (0.0_f64, 0.1, 0.0);
    let (rc, kc) = (1.0_f64, reciprocal_center(1.0_f64, offset)?);
    let mut r = [0.0; N];
    let mut k = [0.0; N];
    log_grid(rc, dln, &mut r)?;
    log_grid(kc, dln, &mut k)?;
    let a: Vec<f64> = r
        .iter()
        .map(|r| r.powf(mu + 1.0) * (-r * r / 2.0).exp())
        .collect();
    let mut out = [0.0; N];
    let mut scratch = vec![Complex::ZERO; fht_scratch_len(N).unwrap_or(0)];
    fht(&a, mu, dln, offset, 0.0, &mut out, &mut scratch)?;
    let mut o = std::io::stdout().lock();
    let io = |_| ricemath_fftlog::Error::Write;
    writeln!(o, "k result exact").map_err(io)?;
    for (k, v) in k.iter().zip(out).step_by(8) {
        writeln!(
            o,
            "{k:.6e} {v:.6e} {:.6e}",
            k.powf(mu + 1.0) * (-k * k / 2.0).exp()
        )
        .map_err(io)?;
    }
    Ok(())
}
