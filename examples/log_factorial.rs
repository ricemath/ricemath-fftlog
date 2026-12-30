//! A count of orderings is a factorial, and a big factorial overflows.
//! The logarithm does not: `ln(n!)` is `ln_gamma(n + 1)`. The result has no unit.

use ricemath_fftlog::{Complex, ln_gamma};
use std::io::Write;

fn main() -> Result<(), ricemath_fftlog::Error> {
    let mut o = std::io::stdout().lock();
    let io = |_| ricemath_fftlog::Error::Write;
    for n in [4.0_f64, 9.0, 99.0] {
        let y = ln_gamma(Complex::new(n + 1.0, 0.0))?;
        writeln!(o, "ln({n:.0}!) = {:.4}", y.re).map_err(io)?;
    }
    Ok(())
}
