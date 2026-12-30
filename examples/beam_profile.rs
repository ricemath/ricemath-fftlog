//! A round laser beam has the profile `exp(-r^2/2)`, with `r` in millimetres.
//! The Hankel transform gives the far-field pattern `exp(-k^2/2)`, with `k` in radians per millimetre.

use ricemath_fftlog::hankel_ogata;

fn main() -> Result<(), ricemath_fftlog::Error> {
    for k in [0.5, 1.0, 2.0] {
        let (value, _error) = hankel_ogata(|r| (-0.5 * r * r).exp(), 0, k, 2000, 0.005)?;
        println!("k = {k:.1} rad/mm: {value:.4}");
    }
    Ok(())
}
