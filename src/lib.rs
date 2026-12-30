//! Fast Hankel transform on a logarithmic grid (`FFTLog`) for f32 and f64, with the low-ringing offset, a power-law bias and the complex log-gamma function. `no_std`, no allocation, bit-identical on every platform through libm.
//!
//! The seed has `ln_gamma`, type `Complex`. `PLAN.md` lists the functions that follow.
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! For a system without the standard library, add this to `Cargo.toml`:
//!
//! ```toml
//! [dependencies]
//! ricemath-fftlog = { version = "0.1.0", default-features = false }
//! ```
//!
//! The `std` feature is empty; the crate remains `no_std` with or without it.
#![no_std]
#![forbid(unsafe_code)]

mod coefficient;
mod complex;
mod error;
mod fft;
mod float;
mod gamma;
mod grid;
mod mellin;
mod number;
mod ogata;
mod spherical;
mod transform;
mod uncertainty;

pub use coefficient::{
    coefficients, coefficients_ratio, low_ringing_offset, low_ringing_offset_ratio,
};
pub use complex::Complex;
pub use error::Error;
pub use float::Float;
pub use gamma::ln_gamma;
pub use grid::{log_grid, log_grid_ratio, reciprocal_center, reciprocal_center_ratio};

pub use mellin::{inverse_mellin, inverse_mellin_ratio, mellin, mellin_ratio, mellin_scratch_len};
pub use number::{ExactNumber, Fraction};
pub use ogata::hankel_ogata;
pub use spherical::{
    ispherical_bessel, ispherical_bessel_ratio, spherical_bessel, spherical_bessel_ratio,
};
pub use transform::{fht, fht_ratio, fht_scratch_len, ifht, ifht_ratio};
pub use uncertainty::{
    amplitude_phase_std, amplitude_phase_std_ratio, fht_u, fht_u_scratch_len, ifht_u,
    ispherical_bessel_u, mellin_u, spherical_bessel_u,
};
