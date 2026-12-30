//! A count of orderings is a factorial, and a big factorial overflows.
//! The logarithm does not: `ln(n!)` is `ln_gamma(n + 1)`. The result has no unit.

use ricemath_fftlog::{Complex, ln_gamma};

fn main() -> Result<(), ricemath_fftlog::Error> {
    for n in [4.0_f64, 9.0, 99.0] {
        let y = ln_gamma(Complex::new(n + 1.0, 0.0))?;
        println!("ln({n:.0}!) = {:.4}", y.re);
    }
    Ok(())
}
