//! Private Fourier transforms with caller-owned work buffers.

use core::f64::consts::{PI, TAU};

use crate::{Complex, Float};

/// Convert a size without a narrowing integer cast.
pub(crate) fn size_float(n: usize) -> f64 {
    n.to_le_bytes()
        .iter()
        .rev()
        .fold(0.0, |v, b| v * 256.0 + f64::from(*b))
}

/// The convolution length, or zero for radix two.
pub(crate) fn work_len(n: usize) -> Option<usize> {
    if n == 0 {
        None
    } else if n.is_power_of_two() {
        Some(0)
    } else {
        n.checked_mul(2)?
            .checked_sub(1)?
            .checked_next_power_of_two()?
            .checked_mul(2)
    }
}

/// A unit complex number at the given angle.
fn cis<T: Float>(angle: f64) -> Complex<T> {
    Complex::new(T::from_f64(libm::cos(angle)), T::from_f64(libm::sin(angle)))
}

/// In-place radix two, with a normalized inverse.
fn radix<T: Float>(data: &mut [Complex<T>], inverse: bool) -> Option<()> {
    let n = data.len();
    if !n.is_power_of_two() {
        return None;
    }
    let mut j = 0;
    for i in 1..n {
        let mut bit = n / 2;
        while j & bit != 0 {
            j ^= bit;
            bit /= 2;
        }
        j ^= bit;
        if i < j {
            let a = *data.get(i)?;
            let b = *data.get(j)?;
            *data.get_mut(i)? = b;
            *data.get_mut(j)? = a;
        }
    }
    let mut width = 2;
    while width <= n {
        let half = width / 2;
        let step = (if inverse { TAU } else { -TAU }) / size_float(width);
        // Each pass computes up to TWIDDLES unit complex numbers on the stack,
        // then applies them to every block of this width.
        let mut first = 0;
        while first < half {
            let count = (half - first).min(TWIDDLES);
            let last = first + count;
            let mut twiddle = [Complex::<T>::ZERO; TWIDDLES];
            for (k, slot) in twiddle.iter_mut().take(count).enumerate() {
                *slot = cis(step * size_float(first + k));
            }
            for chunk in data.chunks_exact_mut(width) {
                let (left, right) = chunk.split_at_mut_checked(half)?;
                let left = left.get_mut(first..last)?;
                let right = right.get_mut(first..last)?;
                for ((a, b), w) in left
                    .iter_mut()
                    .zip(right.iter_mut())
                    .zip(twiddle.iter().take(count))
                {
                    let v = *b * *w;
                    let u = *a;
                    *a = u + v;
                    *b = u - v;
                }
            }
            first = last;
        }
        if width == n {
            break;
        }
        width = width.checked_mul(2)?;
    }
    if inverse {
        let scale = T::from_f64(1.0 / size_float(n));
        for v in data {
            v.re = v.re * scale;
            v.im = v.im * scale;
        }
    }
    Some(())
}

/// Forward Bluestein transform through a power-of-two convolution.
fn bluestein<T: Float>(data: &mut [Complex<T>], work: &mut [Complex<T>]) -> Option<()> {
    let n = data.len();
    let needed = work_len(n)?;
    let work = work.get_mut(..needed)?;
    let m = needed / 2;
    let (a, b) = work.split_at_mut_checked(m)?;
    a.fill(Complex::ZERO);
    b.fill(Complex::ZERO);
    let size = size_float(n);
    let mut index = 0.0;
    for (j, v) in data.iter().enumerate() {
        let angle = PI * libm::remainder(index * index, 2.0 * size) / size;
        let chirp = cis::<T>(angle);
        *a.get_mut(j)? = *v * Complex::new(chirp.re, -chirp.im);
        *b.get_mut(j)? = chirp;
        if j != 0 {
            *b.get_mut(m.checked_sub(j)?)? = chirp;
        }
        index += 1.0;
    }
    radix(a, false)?;
    radix(b, false)?;
    for (v, kernel) in a.iter_mut().zip(b.iter()) {
        *v = *v * *kernel;
    }
    radix(a, true)?;
    index = 0.0;
    for (v, convolution) in data.iter_mut().zip(a.iter()) {
        let angle = -PI * libm::remainder(index * index, 2.0 * size) / size;
        *v = *convolution * cis(angle);
        index += 1.0;
    }
    Some(())
}

/// Transform any nonzero length; an inverse includes division by the length.
pub(crate) fn transform<T: Float>(
    data: &mut [Complex<T>],
    work: &mut [Complex<T>],
    inverse: bool,
) -> Option<()> {
    if data.len().is_power_of_two() {
        return radix(data, inverse);
    }
    if inverse {
        for v in data.iter_mut() {
            v.im = -v.im;
        }
    }
    bluestein(data, work)?;
    if inverse {
        let scale = T::from_f64(1.0 / size_float(data.len()));
        for v in data {
            v.re = v.re * scale;
            v.im = -v.im * scale;
        }
    }
    Some(())
}
