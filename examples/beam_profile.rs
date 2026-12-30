//! A round laser beam has the profile `exp(-r^2/2)`, with `r` in millimetres.
//! The Hankel transform gives the far-field pattern `exp(-k^2/2)`, with `k` in radians per millimetre.

use ricemath_fftlog::hankel_ogata;
use std::io::Write;

fn main() -> Result<(), ricemath_fftlog::Error> {
    let mut o = std::io::stdout().lock();
    let io = |_| ricemath_fftlog::Error::Write;
    for k in [0.5, 1.0, 2.0] {
        let (value, _error) = hankel_ogata(|r| (-0.5 * r * r).exp(), 0, k, 2000, 0.005)?;
        writeln!(o, "k = {k:.1} rad/mm: {value:.4}").map_err(io)?;
    }
    Ok(())
}
