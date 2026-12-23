//! Private Fourier transforms with caller-owned work buffers.

use core::f64::consts::{PI, TAU};

use crate::{Complex, Float};

/// The most twiddle factors held on the stack at one time.
const TWIDDLES: usize = 64;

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

#[cfg(test)]
mod old_compare {
    //! The radix-two code before the twiddles moved out of the loop, kept as the reference.
    //! Each test checks that the new code gives the same bits.

    use super::*;

    /// The old in-place radix two: sin and cos for every butterfly.
    fn radix_old<T: Float>(data: &mut [Complex<T>], inverse: bool) -> Option<()> {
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
            let step = (if inverse { TAU } else { -TAU }) / size_float(width);
            for chunk in data.chunks_exact_mut(width) {
                let (left, right) = chunk.split_at_mut_checked(width / 2)?;
                let mut frequency = 0.0;
                for (a, b) in left.iter_mut().zip(right) {
                    let v = *b * cis(step * frequency);
                    let u = *a;
                    *a = u + v;
                    *b = u - v;
                    frequency += 1.0;
                }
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

    /// Values that cover zeros, signed zeros, subnormals, infinities and NaN.
    fn special<T: Float>(i: usize) -> T {
        let pool = [
            T::from_f64(0.0),
            T::from_f64(-0.0),
            T::from_f64(1.0),
            T::from_f64(-2.5),
            T::from_f64(1e-40),
            T::from_f64(-4.9e-324),
            T::from_f64(f64::INFINITY),
            T::from_f64(f64::NAN),
            T::from_f64(0.3171),
            T::from_f64(-7.125),
        ];
        pool[i % pool.len()]
    }

    fn same_bits<T: Float>(x: Complex<T>, y: Complex<T>) -> bool {
        x.re.to_f64().to_bits() == y.re.to_f64().to_bits()
            && x.im.to_f64().to_bits() == y.im.to_f64().to_bits()
    }

    fn check<T: Float>() {
        let mut n = 1;
        while n <= 256 {
            for inverse in [false, true] {
                for shift in 0..10 {
                    let mut a = [Complex::<T>::ZERO; 256];
                    let mut b = [Complex::<T>::ZERO; 256];
                    for (i, (x, y)) in a.iter_mut().zip(b.iter_mut()).take(n).enumerate() {
                        let v =
                            Complex::new(special::<T>(i + shift), special::<T>(i * 3 + shift + 1));
                        *x = v;
                        *y = v;
                    }
                    assert!(radix(&mut a[..n], inverse).is_some());
                    assert!(radix_old(&mut b[..n], inverse).is_some());
                    for i in 0..n {
                        assert!(same_bits(a[i], b[i]), "n={n} inverse={inverse} i={i}");
                    }
                }
            }
            n *= 2;
        }
    }

    #[test]
    fn radix_f32_matches_old_bits() {
        check::<f32>();
    }

    #[test]
    fn radix_f64_matches_old_bits() {
        check::<f64>();
    }

    #[test]
    fn radix_matches_old_past_one_pass_of_twiddles() {
        // 256 points give 128 twiddles in the last stage, so two passes run.
        let mut a = [Complex::<f64>::ZERO; 256];
        for (i, x) in a.iter_mut().enumerate() {
            *x = Complex::new(libm::sin(size_float(i)), libm::cos(size_float(i) * 0.5));
        }
        let mut b = a;
        assert!(radix(&mut a, false).is_some());
        assert!(radix_old(&mut b, false).is_some());
        for i in 0..256 {
            assert!(same_bits(a[i], b[i]));
        }
    }

    /// Hand benchmark, run with `cargo test --release -- --ignored --nocapture bench_`.
    /// Not a pass/fail check: it only prints the best time per call for each code.
    #[test]
    #[ignore = "hand benchmark, prints times only"]
    fn bench_radix_old_vs_new() {
        extern crate std;
        use std::time::Instant;
        let n = 1024;
        let mut base = [Complex::<f64>::ZERO; 1024];
        for (i, x) in base.iter_mut().enumerate() {
            *x = Complex::new(libm::sin(size_float(i)), libm::cos(size_float(i) * 0.5));
        }
        let reps: u32 = 2000;
        let mut best_old = f64::MAX;
        let mut best_new = f64::MAX;
        for _ in 0..5 {
            let mut work = base;
            let t = Instant::now();
            for _ in 0..reps {
                assert!(radix_old(&mut work[..n], false).is_some());
                core::hint::black_box(&work);
            }
            best_old = best_old.min(t.elapsed().as_secs_f64() / f64::from(reps));
            let mut work = base;
            let t = Instant::now();
            for _ in 0..reps {
                assert!(radix(&mut work[..n], false).is_some());
                core::hint::black_box(&work);
            }
            best_new = best_new.min(t.elapsed().as_secs_f64() / f64::from(reps));
        }
        std::println!(
            "radix n={n} f64 old_us={:.3} new_us={:.3} ratio={:.2}",
            best_old * 1e6,
            best_new * 1e6,
            best_old / best_new
        );
    }
}
