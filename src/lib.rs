//! Fast Hankel transform on a logarithmic grid (`FFTLog`) for f32 and f64, with the low-ringing offset, a power-law bias and the complex log-gamma function. `no_std`, no allocation, bit-identical on every platform through libm.
//!
//! The seed has `ln_gamma`, type `Complex`. `PLAN.md` lists the functions that follow.
#![no_std]
#![forbid(unsafe_code)]

mod coefficient;
mod complex;
mod error;
mod fft;
mod float;
mod gamma;
mod grid;
mod transform;

pub use coefficient::{coefficients, low_ringing_offset};
pub use complex::Complex;
pub use error::Error;
pub use float::Float;
pub use gamma::ln_gamma;
pub use grid::{log_grid, reciprocal_center};

pub use transform::{fht, fht_scratch_len, ifht};
