//! A spectrum is sampled on a log grid of frequencies in hertz.
//! The partner grid holds times in seconds. The centres obey `f_c * t_c = 1`.

use ricemath_fftlog::{log_grid, reciprocal_center};

fn main() -> Result<(), ricemath_fftlog::Error> {
    let centre_hz = 100.0_f64;
    let mut grid = [0.0_f64; 5];
    log_grid(centre_hz, core::f64::consts::LN_10 / 2.0, &mut grid)?;
    for f in grid {
        println!("{f:.3} Hz");
    }
    let centre_s = reciprocal_center(centre_hz, 0.0)?;
    println!("partner centre: {centre_s:.4} s");
    Ok(())
}
