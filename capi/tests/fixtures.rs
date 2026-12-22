//! Replay every fixture input through the C boundary and the Rust API.
use core::ptr;
use ricemath_fftlog::{self as math, Complex};
use ricemath_fftlog_capi::*;

#[cfg(test)]
mod f64 {
    use super::*;
    type Real = f64;

    #[cfg(test)]
    fn number(s: &str) -> Real {
        s.parse().unwrap()
    }

    #[cfg(test)]
    fn list(s: &str) -> Vec<Real> {
        s.split(',').map(number).collect()
    }

    #[cfg(test)]
    fn same(a: &[Real], b: &[Real]) {
        assert_eq!(a.len(), b.len());
        for (a, b) in a.iter().zip(b) {
            assert_eq!(a.to_bits(), b.to_bits());
        }
    }

    #[test]
    fn scalar_fixtures_have_identical_bits() {
        for line in include_str!("../../tests/fixtures/values.tsv")
            .lines()
            .skip(2)
        {
            let cols: Vec<_> = line.split('\t').collect();
            let args: Vec<_> = cols[1].split(';').collect();
            match cols[0] {
                "ln_gamma" => {
                    let z = Complex::new(number(args[0]), number(args[1]));
                    let want = math::ln_gamma(z).unwrap();
                    let mut got = Complex::ZERO;
                    assert_eq!(
                        // SAFETY: got is live and exclusive; detail is null.
                        unsafe { rm_fftlog_ln_gamma(z, &raw mut got, ptr::null_mut()) },
                        0
                    );
                    same(&[got.re, got.im], &[want.re, want.im]);
                }
                "low_ringing_offset" => {
                    let a: Vec<_> = args.iter().map(|s| number(s)).collect();
                    let want = math::low_ringing_offset(a[0], a[1], a[2], a[3]).unwrap();
                    let mut got = 0.0;
                    assert_eq!(
                        // SAFETY: got is live and exclusive; detail is null.
                        unsafe {
                            rm_fftlog_low_ringing_offset(
                                a[0],
                                a[1],
                                a[2],
                                a[3],
                                &raw mut got,
                                ptr::null_mut(),
                            )
                        },
                        0
                    );
                    same(&[got], &[want]);
                }
                _ => {}
            }
        }
    }

    #[test]
    fn coefficient_fixtures_have_identical_bits() {
        for line in include_str!("../../tests/fixtures/values.tsv")
            .lines()
            .skip(2)
        {
            let cols: Vec<_> = line.split('\t').collect();
            if cols[0] != "coefficients" {
                continue;
            }
            let a: Vec<_> = cols[1].split(';').collect();
            let n: usize = a[2].parse().unwrap();
            let mut want = vec![Complex::ZERO; n / 2 + 1];
            let mut got = want.clone();
            let mut work = want.clone();
            math::coefficients(
                number(a[0]),
                number(a[1]),
                n,
                number(a[3]),
                number(a[4]),
                &mut want,
            )
            .unwrap();
            assert_eq!(
                // SAFETY: got and work are live, exclusive, and disjoint; detail is null.
                unsafe {
                    rm_fftlog_coefficients(
                        number(a[0]),
                        number(a[1]),
                        n,
                        number(a[3]),
                        number(a[4]),
                        got.as_mut_ptr(),
                        got.len(),
                        work.as_mut_ptr(),
                        work.len(),
                        ptr::null_mut(),
                    )
                },
                0
            );
            for (got, want) in got.iter().zip(want) {
                same(&[got.re, got.im], &[want.re, want.im]);
            }
        }
    }

    #[test]
    fn transform_fixtures_have_identical_bits() {
        for line in include_str!("../../tests/fixtures/values.tsv")
            .lines()
            .skip(2)
        {
            let cols: Vec<_> = line.split('\t').collect();
            let a: Vec<_> = cols[1].split(';').collect();
            let (mu, bias, dln, offset, values) = match cols[0] {
                "fht" => (
                    number(a[0]),
                    number(a[1]),
                    number(a[2]),
                    number(a[3]),
                    list(a[4]),
                ),
                "gaussian_pair" => (number(a[0]), 0.0, number(a[1]), 0.0, list(a[2])),
                _ => continue,
            };
            for inverse in [false, true] {
                let mut want = vec![0.0; values.len() + 1];
                let mut got = want.clone();
                let needed = math::fht_scratch_len(values.len()).unwrap();
                let mut rust_work = vec![Complex::ZERO; needed];
                let mut c_work = rust_work.clone();
                let rust_call = if inverse { math::ifht } else { math::fht };
                rust_call(&values, mu, dln, offset, bias, &mut want, &mut rust_work).unwrap();
                let c_call = if inverse {
                    rm_fftlog_ifht
                } else {
                    rm_fftlog_fht
                };
                assert_eq!(
                    // SAFETY: all buffers are live, properly sized, and disjoint; detail is null.
                    unsafe {
                        c_call(
                            values.as_ptr(),
                            values.len(),
                            mu,
                            dln,
                            offset,
                            bias,
                            got.as_mut_ptr(),
                            got.len(),
                            c_work.as_mut_ptr(),
                            c_work.len(),
                            ptr::null_mut(),
                        )
                    },
                    0
                );
                same(&got, &want);
                for (got, want) in c_work.iter().zip(rust_work) {
                    same(&[got.re, got.im], &[want.re, want.im]);
                }
            }
        }
    }

    #[test]
    fn grids_and_sizes_have_identical_bits() {
        for n in [1, 2, 3, 8, 17, 64] {
            let mut want = vec![0.0; n];
            let mut got = want.clone();
            math::log_grid(2.0, 0.25, &mut want).unwrap();
            assert_eq!(
                // SAFETY: got is live and exclusive; detail is null.
                unsafe { rm_fftlog_log_grid(2.0, 0.25, got.as_mut_ptr(), n, ptr::null_mut()) },
                0
            );
            same(&got, &want);
            let mut size = 0;
            assert_eq!(
                // SAFETY: size is live and exclusive; detail is null.
                unsafe { rm_fftlog_fht_scratch_len(n, &raw mut size, ptr::null_mut()) },
                0
            );
            assert_eq!(size, math::fht_scratch_len(n).unwrap());
            for center in got {
                let mut result = 0.0;
                assert_eq!(
                    // SAFETY: result is live and exclusive; detail is null.
                    unsafe {
                        rm_fftlog_reciprocal_center(center, 0.5, &raw mut result, ptr::null_mut())
                    },
                    0
                );
                same(&[result], &[math::reciprocal_center(center, 0.5).unwrap()]);
            }
        }
    }
}

#[cfg(test)]
mod f32 {
    use super::*;
    type Real = f32;

    #[cfg(test)]
    fn number(s: &str) -> Real {
        s.parse().unwrap()
    }

    #[cfg(test)]
    fn list(s: &str) -> Vec<Real> {
        s.split(',').map(number).collect()
    }

    #[cfg(test)]
    fn same(a: &[Real], b: &[Real]) {
        assert_eq!(a.len(), b.len());
        for (a, b) in a.iter().zip(b) {
            assert_eq!(a.to_bits(), b.to_bits());
        }
    }

    #[test]
    fn scalar_fixtures_have_identical_bits() {
        for line in include_str!("../../tests/fixtures/values.tsv")
            .lines()
            .skip(2)
        {
            let cols: Vec<_> = line.split('\t').collect();
            let args: Vec<_> = cols[1].split(';').collect();
            match cols[0] {
                "ln_gamma" => {
                    let z = Complex::new(number(args[0]), number(args[1]));
                    let want = math::ln_gamma(z).unwrap();
                    let mut got = Complex::ZERO;
                    assert_eq!(
                        // SAFETY: got is live and exclusive; detail is null.
                        unsafe { rm_fftlog_ln_gamma_f32(z, &raw mut got, ptr::null_mut()) },
                        0
                    );
                    same(&[got.re, got.im], &[want.re, want.im]);
                }
                "low_ringing_offset" => {
                    let a: Vec<_> = args.iter().map(|s| number(s)).collect();
                    let want = math::low_ringing_offset(a[0], a[1], a[2], a[3]).unwrap();
                    let mut got = 0.0;
                    assert_eq!(
                        // SAFETY: got is live and exclusive; detail is null.
                        unsafe {
                            rm_fftlog_low_ringing_offset_f32(
                                a[0],
                                a[1],
                                a[2],
                                a[3],
                                &raw mut got,
                                ptr::null_mut(),
                            )
                        },
                        0
                    );
                    same(&[got], &[want]);
                }
                _ => {}
            }
        }
    }

    #[test]
    fn coefficient_fixtures_have_identical_bits() {
        for line in include_str!("../../tests/fixtures/values.tsv")
            .lines()
            .skip(2)
        {
            let cols: Vec<_> = line.split('\t').collect();
            if cols[0] != "coefficients" {
                continue;
            }
            let a: Vec<_> = cols[1].split(';').collect();
            let n: usize = a[2].parse().unwrap();
            let mut want = vec![Complex::ZERO; n / 2 + 1];
            let mut got = want.clone();
            let mut work = want.clone();
            math::coefficients(
                number(a[0]),
                number(a[1]),
                n,
                number(a[3]),
                number(a[4]),
                &mut want,
            )
            .unwrap();
            assert_eq!(
                // SAFETY: got and work are live, exclusive, and disjoint; detail is null.
                unsafe {
                    rm_fftlog_coefficients_f32(
                        number(a[0]),
                        number(a[1]),
                        n,
                        number(a[3]),
                        number(a[4]),
                        got.as_mut_ptr(),
                        got.len(),
                        work.as_mut_ptr(),
                        work.len(),
                        ptr::null_mut(),
                    )
                },
                0
            );
            for (got, want) in got.iter().zip(want) {
                same(&[got.re, got.im], &[want.re, want.im]);
            }
        }
    }

    #[test]
    fn transform_fixtures_have_identical_bits() {
        for line in include_str!("../../tests/fixtures/values.tsv")
            .lines()
            .skip(2)
        {
            let cols: Vec<_> = line.split('\t').collect();
            let a: Vec<_> = cols[1].split(';').collect();
            let (mu, bias, dln, offset, values) = match cols[0] {
                "fht" => (
                    number(a[0]),
                    number(a[1]),
                    number(a[2]),
                    number(a[3]),
                    list(a[4]),
                ),
                "gaussian_pair" => (number(a[0]), 0.0, number(a[1]), 0.0, list(a[2])),
                _ => continue,
            };
            for inverse in [false, true] {
                let mut want = vec![0.0; values.len() + 1];
                let mut got = want.clone();
                let needed = math::fht_scratch_len(values.len()).unwrap();
                let mut rust_work = vec![Complex::ZERO; needed];
                let mut c_work = rust_work.clone();
                let rust_call = if inverse { math::ifht } else { math::fht };
                rust_call(&values, mu, dln, offset, bias, &mut want, &mut rust_work).unwrap();
                let c_call = if inverse {
                    rm_fftlog_ifht_f32
                } else {
                    rm_fftlog_fht_f32
                };
                assert_eq!(
                    // SAFETY: all buffers are live, properly sized, and disjoint; detail is null.
                    unsafe {
                        c_call(
                            values.as_ptr(),
                            values.len(),
                            mu,
                            dln,
                            offset,
                            bias,
                            got.as_mut_ptr(),
                            got.len(),
                            c_work.as_mut_ptr(),
                            c_work.len(),
                            ptr::null_mut(),
                        )
                    },
                    0
                );
                same(&got, &want);
                for (got, want) in c_work.iter().zip(rust_work) {
                    same(&[got.re, got.im], &[want.re, want.im]);
                }
            }
        }
    }

    #[test]
    fn grids_and_sizes_have_identical_bits() {
        for n in [1, 2, 3, 8, 17, 64] {
            let mut want = vec![0.0; n];
            let mut got = want.clone();
            math::log_grid(2.0, 0.25, &mut want).unwrap();
            assert_eq!(
                // SAFETY: got is live and exclusive; detail is null.
                unsafe { rm_fftlog_log_grid_f32(2.0, 0.25, got.as_mut_ptr(), n, ptr::null_mut()) },
                0
            );
            same(&got, &want);
            let mut size = 0;
            assert_eq!(
                // SAFETY: size is live and exclusive; detail is null.
                unsafe { rm_fftlog_fht_scratch_len_f32(n, &raw mut size, ptr::null_mut()) },
                0
            );
            assert_eq!(size, math::fht_scratch_len(n).unwrap());
            for center in got {
                let mut result = 0.0;
                assert_eq!(
                    // SAFETY: result is live and exclusive; detail is null.
                    unsafe {
                        rm_fftlog_reciprocal_center_f32(
                            center,
                            0.5,
                            &raw mut result,
                            ptr::null_mut(),
                        )
                    },
                    0
                );
                same(&[result], &[math::reciprocal_center(center, 0.5).unwrap()]);
            }
        }
    }
}
