//! Print the plain call and the call with an uncertainty, side by side.
//!
//! Run: `cargo run --offline --release --example uncertainty_guide`.

use std::io::Write;

use ricemath_fftlog::{Complex, Error, fht, fht_u, fht_u_scratch_len};

fn main() -> Result<(), Error> {
    let mut log = std::io::stdout();
    let a = [1.0_f64, 0.5, 0.25, 0.125, 0.1, 0.05, 0.02, 0.01];
    let n = a.len();
    let parameters = [0.0, 0.25, 0.0, 0.0];
    let mut scratch = vec![Complex::ZERO; fht_u_scratch_len(n).unwrap_or(0)];

    let mut plain = [0.0; 8];
    fht(&a, 0.0, 0.25, 0.0, 0.0, &mut plain, &mut scratch)?;

    let mut out = [0.0; 8];
    let mut std = [0.0; 8];
    fht_u(&a, &[0.01], parameters, &mut out, &mut std, &mut scratch)?;
    writeln!(log, "plain[0]    = {:.6}", plain[0]).ok();
    writeln!(log, "with[0]     = {:.6} +- {:.6}", out[0], std[0]).ok();
    writeln!(
        log,
        "same values = {}",
        plain
            .iter()
            .zip(&out)
            .all(|(p, o)| p.to_bits() == o.to_bits())
    )
    .ok();

    fht_u(&a, &[0.0], parameters, &mut out, &mut std, &mut scratch)?;
    writeln!(
        log,
        "exact: max std = {:.1}",
        std.iter().fold(0.0_f64, |m, v| m.max(*v))
    )
    .ok();

    let bad = fht_u(&a, &[-1.0], parameters, &mut out, &mut std, &mut scratch);
    writeln!(log, "negative std_dev: {bad:?}").ok();
    Ok(())
}
