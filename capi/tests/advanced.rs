//! Given public transforms, when ABI calls run, then they match the Rust core.
use ricemath_fftlog::{self as math, Complex};
use ricemath_fftlog_capi::*;
#[test]
fn fht_f64_fixture_inputs_match_core_bits_and_direct_variance() {
    let mut rows = 0;
    for line in include_str!("../../tests/fixtures/values.tsv")
        .lines()
        .skip(2)
    {
        let cols: Vec<_> = line.split('\t').collect();
        if cols[0] != "fht" {
            continue;
        }
        let fields: Vec<_> = cols[1].split(';').collect();
        let a: Vec<f64> = fields[4].split(',').map(|v| v.parse().unwrap()).collect();
        let [mu, dln, offset, bias]: [f64; 4] =
            [fields[0], fields[2], fields[3], fields[1]].map(|v| v.parse().unwrap());
        let n = a.len();
        let sigma = vec![0.125_f64; n];
        let mut want = vec![0.0_f64; n];
        let mut scratch = vec![Complex::ZERO; math::fht_u_scratch_len(n).unwrap()];
        math::fht(&a, mu, dln, offset, bias, &mut want, &mut scratch).unwrap();
        let mut got = vec![0.0_f64; n];
        // SAFETY: buffers have the declared sizes, are live and disjoint; detail is null.
        assert_eq!(
            // SAFETY: buffers are live, sized and disjoint; detail is null.
            unsafe {
                rm_fftlog_fht(
                    a.as_ptr(),
                    n,
                    mu,
                    dln,
                    offset,
                    bias,
                    got.as_mut_ptr(),
                    got.len(),
                    scratch.as_mut_ptr(),
                    scratch.len(),
                    core::ptr::null_mut(),
                )
            },
            0
        );
        for (g, w) in got.iter().zip(&want) {
            assert_eq!(g.to_bits(), w.to_bits());
        }
        let mut std = vec![0.0_f64; n];
        // SAFETY: buffers have the declared sizes, are live and disjoint; detail is null.
        assert_eq!(
            // SAFETY: buffers are live, sized and disjoint; detail is null.
            unsafe {
                rm_fftlog_fht_u(
                    a.as_ptr(),
                    n,
                    sigma.as_ptr(),
                    sigma.len(),
                    mu,
                    dln,
                    offset,
                    bias,
                    got.as_mut_ptr(),
                    got.len(),
                    std.as_mut_ptr(),
                    std.len(),
                    scratch.as_mut_ptr(),
                    scratch.len(),
                    core::ptr::null_mut(),
                )
            },
            0
        );
        for (g, w) in got.iter().zip(&want) {
            assert_eq!(g.to_bits(), w.to_bits());
        }
        let mut variance = vec![0.0_f64; n];
        for j in 0..n {
            let mut basis = vec![0.0_f64; n];
            basis[j] = sigma[j];
            math::fht(&basis, mu, dln, offset, bias, &mut want, &mut scratch).unwrap();
            for (v, w) in variance.iter_mut().zip(&want) {
                *v += w * w;
            }
        }
        for (s, v) in std.iter().zip(&variance) {
            assert!((s * s - v).abs() < 1e-9 * v.abs().max(1.0));
        }
        let sigma = [0.0_f64];
        // SAFETY: buffers have the declared sizes, are live and disjoint; detail is null.
        assert_eq!(
            // SAFETY: buffers are live, sized and disjoint; detail is null.
            unsafe {
                rm_fftlog_fht_u(
                    a.as_ptr(),
                    n,
                    sigma.as_ptr(),
                    sigma.len(),
                    mu,
                    dln,
                    offset,
                    bias,
                    got.as_mut_ptr(),
                    got.len(),
                    std.as_mut_ptr(),
                    std.len(),
                    scratch.as_mut_ptr(),
                    scratch.len(),
                    core::ptr::null_mut(),
                )
            },
            0
        );
        assert!(std.iter().all(|v| v.to_bits() == 0));
        rows += 1;
    }
    assert!(rows > 0);
}
#[test]
fn ifht_f64_fixture_inputs_match_core_bits_and_direct_variance() {
    let mut rows = 0;
    for line in include_str!("../../tests/fixtures/values.tsv")
        .lines()
        .skip(2)
    {
        let cols: Vec<_> = line.split('\t').collect();
        if cols[0] != "fht" {
            continue;
        }
        let fields: Vec<_> = cols[1].split(';').collect();
        let a: Vec<f64> = fields[4].split(',').map(|v| v.parse().unwrap()).collect();
        let [mu, dln, offset, bias]: [f64; 4] =
            [fields[0], fields[2], fields[3], fields[1]].map(|v| v.parse().unwrap());
        let n = a.len();
        let sigma = vec![0.125_f64; n];
        let mut want = vec![0.0_f64; n];
        let mut scratch = vec![Complex::ZERO; math::fht_u_scratch_len(n).unwrap()];
        math::ifht(&a, mu, dln, offset, bias, &mut want, &mut scratch).unwrap();
        let mut got = vec![0.0_f64; n];
        // SAFETY: buffers have the declared sizes, are live and disjoint; detail is null.
        assert_eq!(
            // SAFETY: buffers are live, sized and disjoint; detail is null.
            unsafe {
                rm_fftlog_ifht(
                    a.as_ptr(),
                    n,
                    mu,
                    dln,
                    offset,
                    bias,
                    got.as_mut_ptr(),
                    got.len(),
                    scratch.as_mut_ptr(),
                    scratch.len(),
                    core::ptr::null_mut(),
                )
            },
            0
        );
        for (g, w) in got.iter().zip(&want) {
            assert_eq!(g.to_bits(), w.to_bits());
        }
        let mut std = vec![0.0_f64; n];
        // SAFETY: buffers have the declared sizes, are live and disjoint; detail is null.
        assert_eq!(
            // SAFETY: buffers are live, sized and disjoint; detail is null.
            unsafe {
                rm_fftlog_ifht_u(
                    a.as_ptr(),
                    n,
                    sigma.as_ptr(),
                    sigma.len(),
                    mu,
                    dln,
                    offset,
                    bias,
                    got.as_mut_ptr(),
                    got.len(),
                    std.as_mut_ptr(),
                    std.len(),
                    scratch.as_mut_ptr(),
                    scratch.len(),
                    core::ptr::null_mut(),
                )
            },
            0
        );
        for (g, w) in got.iter().zip(&want) {
            assert_eq!(g.to_bits(), w.to_bits());
        }
        let mut variance = vec![0.0_f64; n];
        for j in 0..n {
            let mut basis = vec![0.0_f64; n];
            basis[j] = sigma[j];
            math::ifht(&basis, mu, dln, offset, bias, &mut want, &mut scratch).unwrap();
            for (v, w) in variance.iter_mut().zip(&want) {
                *v += w * w;
            }
        }
        for (s, v) in std.iter().zip(&variance) {
            assert!((s * s - v).abs() < 1e-9 * v.abs().max(1.0));
        }
        let sigma = [0.0_f64];
        // SAFETY: buffers have the declared sizes, are live and disjoint; detail is null.
        assert_eq!(
            // SAFETY: buffers are live, sized and disjoint; detail is null.
            unsafe {
                rm_fftlog_ifht_u(
                    a.as_ptr(),
                    n,
                    sigma.as_ptr(),
                    sigma.len(),
                    mu,
                    dln,
                    offset,
                    bias,
                    got.as_mut_ptr(),
                    got.len(),
                    std.as_mut_ptr(),
                    std.len(),
                    scratch.as_mut_ptr(),
                    scratch.len(),
                    core::ptr::null_mut(),
                )
            },
            0
        );
        assert!(std.iter().all(|v| v.to_bits() == 0));
        rows += 1;
    }
    assert!(rows > 0);
}
#[test]
fn spherical_bessel_f64_fixture_inputs_match_core_bits_and_direct_variance() {
    let mut rows = 0;
    for line in include_str!("../../tests/fixtures/values.tsv")
        .lines()
        .skip(2)
    {
        let cols: Vec<_> = line.split('\t').collect();
        if cols[0] != "fht" {
            continue;
        }
        let fields: Vec<_> = cols[1].split(';').collect();
        let a: Vec<f64> = fields[4].split(',').map(|v| v.parse().unwrap()).collect();
        let [mu, dln, offset, bias]: [f64; 4] =
            [fields[0], fields[2], fields[3], fields[1]].map(|v| v.parse().unwrap());
        let n = a.len();
        let sigma = vec![0.125_f64; n];
        let mut want = vec![0.0_f64; n];
        let mut scratch = vec![Complex::ZERO; math::fht_u_scratch_len(n).unwrap()];
        math::spherical_bessel(&a, mu, dln, offset, bias, &mut want, &mut scratch).unwrap();
        let mut got = vec![0.0_f64; n];
        // SAFETY: buffers have the declared sizes, are live and disjoint; detail is null.
        assert_eq!(
            // SAFETY: buffers are live, sized and disjoint; detail is null.
            unsafe {
                rm_fftlog_spherical_bessel(
                    a.as_ptr(),
                    n,
                    mu,
                    dln,
                    offset,
                    bias,
                    got.as_mut_ptr(),
                    got.len(),
                    scratch.as_mut_ptr(),
                    scratch.len(),
                    core::ptr::null_mut(),
                )
            },
            0
        );
        for (g, w) in got.iter().zip(&want) {
            assert_eq!(g.to_bits(), w.to_bits());
        }
        let mut std = vec![0.0_f64; n];
        // SAFETY: buffers have the declared sizes, are live and disjoint; detail is null.
        assert_eq!(
            // SAFETY: buffers are live, sized and disjoint; detail is null.
            unsafe {
                rm_fftlog_spherical_bessel_u(
                    a.as_ptr(),
                    n,
                    sigma.as_ptr(),
                    sigma.len(),
                    mu,
                    dln,
                    offset,
                    bias,
                    got.as_mut_ptr(),
                    got.len(),
                    std.as_mut_ptr(),
                    std.len(),
                    scratch.as_mut_ptr(),
                    scratch.len(),
                    core::ptr::null_mut(),
                )
            },
            0
        );
        for (g, w) in got.iter().zip(&want) {
            assert_eq!(g.to_bits(), w.to_bits());
        }
        let mut variance = vec![0.0_f64; n];
        for j in 0..n {
            let mut basis = vec![0.0_f64; n];
            basis[j] = sigma[j];
            math::spherical_bessel(&basis, mu, dln, offset, bias, &mut want, &mut scratch).unwrap();
            for (v, w) in variance.iter_mut().zip(&want) {
                *v += w * w;
            }
        }
        for (s, v) in std.iter().zip(&variance) {
            assert!((s * s - v).abs() < 1e-9 * v.abs().max(1.0));
        }
        let sigma = [0.0_f64];
        // SAFETY: buffers have the declared sizes, are live and disjoint; detail is null.
        assert_eq!(
            // SAFETY: buffers are live, sized and disjoint; detail is null.
            unsafe {
                rm_fftlog_spherical_bessel_u(
                    a.as_ptr(),
                    n,
                    sigma.as_ptr(),
                    sigma.len(),
                    mu,
                    dln,
                    offset,
                    bias,
                    got.as_mut_ptr(),
                    got.len(),
                    std.as_mut_ptr(),
                    std.len(),
                    scratch.as_mut_ptr(),
                    scratch.len(),
                    core::ptr::null_mut(),
                )
            },
            0
        );
        assert!(std.iter().all(|v| v.to_bits() == 0));
        rows += 1;
    }
    assert!(rows > 0);
}
#[test]
fn ispherical_bessel_f64_fixture_inputs_match_core_bits_and_direct_variance() {
    let mut rows = 0;
    for line in include_str!("../../tests/fixtures/values.tsv")
        .lines()
        .skip(2)
    {
        let cols: Vec<_> = line.split('\t').collect();
        if cols[0] != "fht" {
            continue;
        }
        let fields: Vec<_> = cols[1].split(';').collect();
        let a: Vec<f64> = fields[4].split(',').map(|v| v.parse().unwrap()).collect();
        let [mu, dln, offset, bias]: [f64; 4] =
            [fields[0], fields[2], fields[3], fields[1]].map(|v| v.parse().unwrap());
        let n = a.len();
        let sigma = vec![0.125_f64; n];
        let mut want = vec![0.0_f64; n];
        let mut scratch = vec![Complex::ZERO; math::fht_u_scratch_len(n).unwrap()];
        math::ispherical_bessel(&a, mu, dln, offset, bias, &mut want, &mut scratch).unwrap();
        let mut got = vec![0.0_f64; n];
        // SAFETY: buffers have the declared sizes, are live and disjoint; detail is null.
        assert_eq!(
            // SAFETY: buffers are live, sized and disjoint; detail is null.
            unsafe {
                rm_fftlog_ispherical_bessel(
                    a.as_ptr(),
                    n,
                    mu,
                    dln,
                    offset,
                    bias,
                    got.as_mut_ptr(),
                    got.len(),
                    scratch.as_mut_ptr(),
                    scratch.len(),
                    core::ptr::null_mut(),
                )
            },
            0
        );
        for (g, w) in got.iter().zip(&want) {
            assert_eq!(g.to_bits(), w.to_bits());
        }
        let mut std = vec![0.0_f64; n];
        // SAFETY: buffers have the declared sizes, are live and disjoint; detail is null.
        assert_eq!(
            // SAFETY: buffers are live, sized and disjoint; detail is null.
            unsafe {
                rm_fftlog_ispherical_bessel_u(
                    a.as_ptr(),
                    n,
                    sigma.as_ptr(),
                    sigma.len(),
                    mu,
                    dln,
                    offset,
                    bias,
                    got.as_mut_ptr(),
                    got.len(),
                    std.as_mut_ptr(),
                    std.len(),
                    scratch.as_mut_ptr(),
                    scratch.len(),
                    core::ptr::null_mut(),
                )
            },
            0
        );
        for (g, w) in got.iter().zip(&want) {
            assert_eq!(g.to_bits(), w.to_bits());
        }
        let mut variance = vec![0.0_f64; n];
        for j in 0..n {
            let mut basis = vec![0.0_f64; n];
            basis[j] = sigma[j];
            math::ispherical_bessel(&basis, mu, dln, offset, bias, &mut want, &mut scratch)
                .unwrap();
            for (v, w) in variance.iter_mut().zip(&want) {
                *v += w * w;
            }
        }
        for (s, v) in std.iter().zip(&variance) {
            assert!((s * s - v).abs() < 1e-9 * v.abs().max(1.0));
        }
        let sigma = [0.0_f64];
        // SAFETY: buffers have the declared sizes, are live and disjoint; detail is null.
        assert_eq!(
            // SAFETY: buffers are live, sized and disjoint; detail is null.
            unsafe {
                rm_fftlog_ispherical_bessel_u(
                    a.as_ptr(),
                    n,
                    sigma.as_ptr(),
                    sigma.len(),
                    mu,
                    dln,
                    offset,
                    bias,
                    got.as_mut_ptr(),
                    got.len(),
                    std.as_mut_ptr(),
                    std.len(),
                    scratch.as_mut_ptr(),
                    scratch.len(),
                    core::ptr::null_mut(),
                )
            },
            0
        );
        assert!(std.iter().all(|v| v.to_bits() == 0));
        rows += 1;
    }
    assert!(rows > 0);
}
#[test]
fn mellin_f64_values_and_variances_match_core_and_inverse() {
    for n in [1, 4, 5, 8] {
        let a = vec![1.0_f64; n];
        let sigma = [0.1_f64];
        let mut scratch = vec![Complex::ZERO; math::mellin_scratch_len(n).unwrap()];
        let mut want = vec![Complex::ZERO; n];
        let mut var = vec![[0.0_f64; 3]; n];
        math::mellin_u(&a, &sigma, 0.25, 0.3, &mut want, &mut var, &mut scratch).unwrap();
        let mut got = vec![Complex::ZERO; n];
        let mut std = vec![0.0_f64; 3 * n];
        // SAFETY: buffers have the declared sizes and are disjoint; detail is null.
        assert_eq!(
            // SAFETY: buffers are live, sized and disjoint; detail is null.
            unsafe {
                rm_fftlog_mellin_u(
                    a.as_ptr(),
                    n,
                    sigma.as_ptr(),
                    sigma.len(),
                    0.25,
                    0.3,
                    got.as_mut_ptr(),
                    got.len(),
                    std.as_mut_ptr(),
                    std.len(),
                    scratch.as_mut_ptr(),
                    scratch.len(),
                    core::ptr::null_mut(),
                )
            },
            0
        );
        for (g, w) in got.iter().zip(&want) {
            assert_eq!(g.re.to_bits(), w.re.to_bits());
            assert_eq!(g.im.to_bits(), w.im.to_bits());
        }
        assert_eq!(std, var.iter().flatten().copied().collect::<Vec<_>>());
        // SAFETY: buffers have the declared sizes and are disjoint; detail is null.
        assert_eq!(
            // SAFETY: buffers are live, sized and disjoint; detail is null.
            unsafe {
                rm_fftlog_mellin(
                    a.as_ptr(),
                    n,
                    0.25,
                    0.3,
                    got.as_mut_ptr(),
                    got.len(),
                    scratch.as_mut_ptr(),
                    scratch.len(),
                    core::ptr::null_mut(),
                )
            },
            0
        );
        let mut back = vec![0.0_f64; n];
        // SAFETY: buffers have the declared sizes and are disjoint; detail is null.
        assert_eq!(
            // SAFETY: buffers are live, sized and disjoint; detail is null.
            unsafe {
                rm_fftlog_inverse_mellin(
                    got.as_ptr(),
                    n,
                    0.25,
                    0.3,
                    back.as_mut_ptr(),
                    back.len(),
                    scratch.as_mut_ptr(),
                    scratch.len(),
                    core::ptr::null_mut(),
                )
            },
            0
        );
        for v in back {
            assert!((v - 1.0).abs() < 1e-12);
        }
    }
}
#[test]
fn fht_f32_fixture_inputs_match_core_bits_and_direct_variance() {
    let mut rows = 0;
    for line in include_str!("../../tests/fixtures/values.tsv")
        .lines()
        .skip(2)
    {
        let cols: Vec<_> = line.split('\t').collect();
        if cols[0] != "fht" {
            continue;
        }
        let fields: Vec<_> = cols[1].split(';').collect();
        let a: Vec<f32> = fields[4].split(',').map(|v| v.parse().unwrap()).collect();
        let [mu, dln, offset, bias]: [f32; 4] =
            [fields[0], fields[2], fields[3], fields[1]].map(|v| v.parse().unwrap());
        let n = a.len();
        let sigma = vec![0.125_f32; n];
        let mut want = vec![0.0_f32; n];
        let mut scratch = vec![Complex::ZERO; math::fht_u_scratch_len(n).unwrap()];
        math::fht(&a, mu, dln, offset, bias, &mut want, &mut scratch).unwrap();
        let mut got = vec![0.0_f32; n];
        // SAFETY: buffers have the declared sizes, are live and disjoint; detail is null.
        assert_eq!(
            // SAFETY: buffers are live, sized and disjoint; detail is null.
            unsafe {
                rm_fftlog_fht_f32(
                    a.as_ptr(),
                    n,
                    mu,
                    dln,
                    offset,
                    bias,
                    got.as_mut_ptr(),
                    got.len(),
                    scratch.as_mut_ptr(),
                    scratch.len(),
                    core::ptr::null_mut(),
                )
            },
            0
        );
        for (g, w) in got.iter().zip(&want) {
            assert_eq!(g.to_bits(), w.to_bits());
        }
        let mut std = vec![0.0_f32; n];
        // SAFETY: buffers have the declared sizes, are live and disjoint; detail is null.
        assert_eq!(
            // SAFETY: buffers are live, sized and disjoint; detail is null.
            unsafe {
                rm_fftlog_fht_u_f32(
                    a.as_ptr(),
                    n,
                    sigma.as_ptr(),
                    sigma.len(),
                    mu,
                    dln,
                    offset,
                    bias,
                    got.as_mut_ptr(),
                    got.len(),
                    std.as_mut_ptr(),
                    std.len(),
                    scratch.as_mut_ptr(),
                    scratch.len(),
                    core::ptr::null_mut(),
                )
            },
            0
        );
        for (g, w) in got.iter().zip(&want) {
            assert_eq!(g.to_bits(), w.to_bits());
        }
        let mut variance = vec![0.0_f32; n];
        for j in 0..n {
            let mut basis = vec![0.0_f32; n];
            basis[j] = sigma[j];
            math::fht(&basis, mu, dln, offset, bias, &mut want, &mut scratch).unwrap();
            for (v, w) in variance.iter_mut().zip(&want) {
                *v += w * w;
            }
        }
        for (s, v) in std.iter().zip(&variance) {
            assert!((s * s - v).abs() < 2e-4 * v.abs().max(1.0));
        }
        let sigma = [0.0_f32];
        // SAFETY: buffers have the declared sizes, are live and disjoint; detail is null.
        assert_eq!(
            // SAFETY: buffers are live, sized and disjoint; detail is null.
            unsafe {
                rm_fftlog_fht_u_f32(
                    a.as_ptr(),
                    n,
                    sigma.as_ptr(),
                    sigma.len(),
                    mu,
                    dln,
                    offset,
                    bias,
                    got.as_mut_ptr(),
                    got.len(),
                    std.as_mut_ptr(),
                    std.len(),
                    scratch.as_mut_ptr(),
                    scratch.len(),
                    core::ptr::null_mut(),
                )
            },
            0
        );
        assert!(std.iter().all(|v| v.to_bits() == 0));
        rows += 1;
    }
    assert!(rows > 0);
}
#[test]
fn ifht_f32_fixture_inputs_match_core_bits_and_direct_variance() {
    let mut rows = 0;
    for line in include_str!("../../tests/fixtures/values.tsv")
        .lines()
        .skip(2)
    {
        let cols: Vec<_> = line.split('\t').collect();
        if cols[0] != "fht" {
            continue;
        }
        let fields: Vec<_> = cols[1].split(';').collect();
        let a: Vec<f32> = fields[4].split(',').map(|v| v.parse().unwrap()).collect();
        let [mu, dln, offset, bias]: [f32; 4] =
            [fields[0], fields[2], fields[3], fields[1]].map(|v| v.parse().unwrap());
        let n = a.len();
        let sigma = vec![0.125_f32; n];
        let mut want = vec![0.0_f32; n];
        let mut scratch = vec![Complex::ZERO; math::fht_u_scratch_len(n).unwrap()];
        math::ifht(&a, mu, dln, offset, bias, &mut want, &mut scratch).unwrap();
        let mut got = vec![0.0_f32; n];
        // SAFETY: buffers have the declared sizes, are live and disjoint; detail is null.
        assert_eq!(
            // SAFETY: buffers are live, sized and disjoint; detail is null.
            unsafe {
                rm_fftlog_ifht_f32(
                    a.as_ptr(),
                    n,
                    mu,
                    dln,
                    offset,
                    bias,
                    got.as_mut_ptr(),
                    got.len(),
                    scratch.as_mut_ptr(),
                    scratch.len(),
                    core::ptr::null_mut(),
                )
            },
            0
        );
        for (g, w) in got.iter().zip(&want) {
            assert_eq!(g.to_bits(), w.to_bits());
        }
        let mut std = vec![0.0_f32; n];
        // SAFETY: buffers have the declared sizes, are live and disjoint; detail is null.
        assert_eq!(
            // SAFETY: buffers are live, sized and disjoint; detail is null.
            unsafe {
                rm_fftlog_ifht_u_f32(
                    a.as_ptr(),
                    n,
                    sigma.as_ptr(),
                    sigma.len(),
                    mu,
                    dln,
                    offset,
                    bias,
                    got.as_mut_ptr(),
                    got.len(),
                    std.as_mut_ptr(),
                    std.len(),
                    scratch.as_mut_ptr(),
                    scratch.len(),
                    core::ptr::null_mut(),
                )
            },
            0
        );
        for (g, w) in got.iter().zip(&want) {
            assert_eq!(g.to_bits(), w.to_bits());
        }
        let mut variance = vec![0.0_f32; n];
        for j in 0..n {
            let mut basis = vec![0.0_f32; n];
            basis[j] = sigma[j];
            math::ifht(&basis, mu, dln, offset, bias, &mut want, &mut scratch).unwrap();
            for (v, w) in variance.iter_mut().zip(&want) {
                *v += w * w;
            }
        }
        for (s, v) in std.iter().zip(&variance) {
            assert!((s * s - v).abs() < 2e-4 * v.abs().max(1.0));
        }
        let sigma = [0.0_f32];
        // SAFETY: buffers have the declared sizes, are live and disjoint; detail is null.
        assert_eq!(
            // SAFETY: buffers are live, sized and disjoint; detail is null.
            unsafe {
                rm_fftlog_ifht_u_f32(
                    a.as_ptr(),
                    n,
                    sigma.as_ptr(),
                    sigma.len(),
                    mu,
                    dln,
                    offset,
                    bias,
                    got.as_mut_ptr(),
                    got.len(),
                    std.as_mut_ptr(),
                    std.len(),
                    scratch.as_mut_ptr(),
                    scratch.len(),
                    core::ptr::null_mut(),
                )
            },
            0
        );
        assert!(std.iter().all(|v| v.to_bits() == 0));
        rows += 1;
    }
    assert!(rows > 0);
}
#[test]
fn spherical_bessel_f32_fixture_inputs_match_core_bits_and_direct_variance() {
    let mut rows = 0;
    for line in include_str!("../../tests/fixtures/values.tsv")
        .lines()
        .skip(2)
    {
        let cols: Vec<_> = line.split('\t').collect();
        if cols[0] != "fht" {
            continue;
        }
        let fields: Vec<_> = cols[1].split(';').collect();
        let a: Vec<f32> = fields[4].split(',').map(|v| v.parse().unwrap()).collect();
        let [mu, dln, offset, bias]: [f32; 4] =
            [fields[0], fields[2], fields[3], fields[1]].map(|v| v.parse().unwrap());
        let n = a.len();
        let sigma = vec![0.125_f32; n];
        let mut want = vec![0.0_f32; n];
        let mut scratch = vec![Complex::ZERO; math::fht_u_scratch_len(n).unwrap()];
        math::spherical_bessel(&a, mu, dln, offset, bias, &mut want, &mut scratch).unwrap();
        let mut got = vec![0.0_f32; n];
        // SAFETY: buffers have the declared sizes, are live and disjoint; detail is null.
        assert_eq!(
            // SAFETY: buffers are live, sized and disjoint; detail is null.
            unsafe {
                rm_fftlog_spherical_bessel_f32(
                    a.as_ptr(),
                    n,
                    mu,
                    dln,
                    offset,
                    bias,
                    got.as_mut_ptr(),
                    got.len(),
                    scratch.as_mut_ptr(),
                    scratch.len(),
                    core::ptr::null_mut(),
                )
            },
            0
        );
        for (g, w) in got.iter().zip(&want) {
            assert_eq!(g.to_bits(), w.to_bits());
        }
        let mut std = vec![0.0_f32; n];
        // SAFETY: buffers have the declared sizes, are live and disjoint; detail is null.
        assert_eq!(
            // SAFETY: buffers are live, sized and disjoint; detail is null.
            unsafe {
                rm_fftlog_spherical_bessel_u_f32(
                    a.as_ptr(),
                    n,
                    sigma.as_ptr(),
                    sigma.len(),
                    mu,
                    dln,
                    offset,
                    bias,
                    got.as_mut_ptr(),
                    got.len(),
                    std.as_mut_ptr(),
                    std.len(),
                    scratch.as_mut_ptr(),
                    scratch.len(),
                    core::ptr::null_mut(),
                )
            },
            0
        );
        for (g, w) in got.iter().zip(&want) {
            assert_eq!(g.to_bits(), w.to_bits());
        }
        let mut variance = vec![0.0_f32; n];
        for j in 0..n {
            let mut basis = vec![0.0_f32; n];
            basis[j] = sigma[j];
            math::spherical_bessel(&basis, mu, dln, offset, bias, &mut want, &mut scratch).unwrap();
            for (v, w) in variance.iter_mut().zip(&want) {
                *v += w * w;
            }
        }
        for (s, v) in std.iter().zip(&variance) {
            assert!((s * s - v).abs() < 2e-4 * v.abs().max(1.0));
        }
        let sigma = [0.0_f32];
        // SAFETY: buffers have the declared sizes, are live and disjoint; detail is null.
        assert_eq!(
            // SAFETY: buffers are live, sized and disjoint; detail is null.
            unsafe {
                rm_fftlog_spherical_bessel_u_f32(
                    a.as_ptr(),
                    n,
                    sigma.as_ptr(),
                    sigma.len(),
                    mu,
                    dln,
                    offset,
                    bias,
                    got.as_mut_ptr(),
                    got.len(),
                    std.as_mut_ptr(),
                    std.len(),
                    scratch.as_mut_ptr(),
                    scratch.len(),
                    core::ptr::null_mut(),
                )
            },
            0
        );
        assert!(std.iter().all(|v| v.to_bits() == 0));
        rows += 1;
    }
    assert!(rows > 0);
}
#[test]
fn ispherical_bessel_f32_fixture_inputs_match_core_bits_and_direct_variance() {
    let mut rows = 0;
    for line in include_str!("../../tests/fixtures/values.tsv")
        .lines()
        .skip(2)
    {
        let cols: Vec<_> = line.split('\t').collect();
        if cols[0] != "fht" {
            continue;
        }
        let fields: Vec<_> = cols[1].split(';').collect();
        let a: Vec<f32> = fields[4].split(',').map(|v| v.parse().unwrap()).collect();
        let [mu, dln, offset, bias]: [f32; 4] =
            [fields[0], fields[2], fields[3], fields[1]].map(|v| v.parse().unwrap());
        let n = a.len();
        let sigma = vec![0.125_f32; n];
        let mut want = vec![0.0_f32; n];
        let mut scratch = vec![Complex::ZERO; math::fht_u_scratch_len(n).unwrap()];
        math::ispherical_bessel(&a, mu, dln, offset, bias, &mut want, &mut scratch).unwrap();
        let mut got = vec![0.0_f32; n];
        // SAFETY: buffers have the declared sizes, are live and disjoint; detail is null.
        assert_eq!(
            // SAFETY: buffers are live, sized and disjoint; detail is null.
            unsafe {
                rm_fftlog_ispherical_bessel_f32(
                    a.as_ptr(),
                    n,
                    mu,
                    dln,
                    offset,
                    bias,
                    got.as_mut_ptr(),
                    got.len(),
                    scratch.as_mut_ptr(),
                    scratch.len(),
                    core::ptr::null_mut(),
                )
            },
            0
        );
        for (g, w) in got.iter().zip(&want) {
            assert_eq!(g.to_bits(), w.to_bits());
        }
        let mut std = vec![0.0_f32; n];
        // SAFETY: buffers have the declared sizes, are live and disjoint; detail is null.
        assert_eq!(
            // SAFETY: buffers are live, sized and disjoint; detail is null.
            unsafe {
                rm_fftlog_ispherical_bessel_u_f32(
                    a.as_ptr(),
                    n,
                    sigma.as_ptr(),
                    sigma.len(),
                    mu,
                    dln,
                    offset,
                    bias,
                    got.as_mut_ptr(),
                    got.len(),
                    std.as_mut_ptr(),
                    std.len(),
                    scratch.as_mut_ptr(),
                    scratch.len(),
                    core::ptr::null_mut(),
                )
            },
            0
        );
        for (g, w) in got.iter().zip(&want) {
            assert_eq!(g.to_bits(), w.to_bits());
        }
        let mut variance = vec![0.0_f32; n];
        for j in 0..n {
            let mut basis = vec![0.0_f32; n];
            basis[j] = sigma[j];
            math::ispherical_bessel(&basis, mu, dln, offset, bias, &mut want, &mut scratch)
                .unwrap();
            for (v, w) in variance.iter_mut().zip(&want) {
                *v += w * w;
            }
        }
        for (s, v) in std.iter().zip(&variance) {
            assert!((s * s - v).abs() < 2e-4 * v.abs().max(1.0));
        }
        let sigma = [0.0_f32];
        // SAFETY: buffers have the declared sizes, are live and disjoint; detail is null.
        assert_eq!(
            // SAFETY: buffers are live, sized and disjoint; detail is null.
            unsafe {
                rm_fftlog_ispherical_bessel_u_f32(
                    a.as_ptr(),
                    n,
                    sigma.as_ptr(),
                    sigma.len(),
                    mu,
                    dln,
                    offset,
                    bias,
                    got.as_mut_ptr(),
                    got.len(),
                    std.as_mut_ptr(),
                    std.len(),
                    scratch.as_mut_ptr(),
                    scratch.len(),
                    core::ptr::null_mut(),
                )
            },
            0
        );
        assert!(std.iter().all(|v| v.to_bits() == 0));
        rows += 1;
    }
    assert!(rows > 0);
}
#[test]
fn mellin_f32_values_and_variances_match_core_and_inverse() {
    for n in [1, 4, 5, 8] {
        let a = vec![1.0_f32; n];
        let sigma = [0.1_f32];
        let mut scratch = vec![Complex::ZERO; math::mellin_scratch_len(n).unwrap()];
        let mut want = vec![Complex::ZERO; n];
        let mut var = vec![[0.0_f32; 3]; n];
        math::mellin_u(&a, &sigma, 0.25, 0.3, &mut want, &mut var, &mut scratch).unwrap();
        let mut got = vec![Complex::ZERO; n];
        let mut std = vec![0.0_f32; 3 * n];
        // SAFETY: buffers have the declared sizes and are disjoint; detail is null.
        assert_eq!(
            // SAFETY: buffers are live, sized and disjoint; detail is null.
            unsafe {
                rm_fftlog_mellin_u_f32(
                    a.as_ptr(),
                    n,
                    sigma.as_ptr(),
                    sigma.len(),
                    0.25,
                    0.3,
                    got.as_mut_ptr(),
                    got.len(),
                    std.as_mut_ptr(),
                    std.len(),
                    scratch.as_mut_ptr(),
                    scratch.len(),
                    core::ptr::null_mut(),
                )
            },
            0
        );
        for (g, w) in got.iter().zip(&want) {
            assert_eq!(g.re.to_bits(), w.re.to_bits());
            assert_eq!(g.im.to_bits(), w.im.to_bits());
        }
        assert_eq!(std, var.iter().flatten().copied().collect::<Vec<_>>());
        // SAFETY: buffers have the declared sizes and are disjoint; detail is null.
        assert_eq!(
            // SAFETY: buffers are live, sized and disjoint; detail is null.
            unsafe {
                rm_fftlog_mellin_f32(
                    a.as_ptr(),
                    n,
                    0.25,
                    0.3,
                    got.as_mut_ptr(),
                    got.len(),
                    scratch.as_mut_ptr(),
                    scratch.len(),
                    core::ptr::null_mut(),
                )
            },
            0
        );
        let mut back = vec![0.0_f32; n];
        // SAFETY: buffers have the declared sizes and are disjoint; detail is null.
        assert_eq!(
            // SAFETY: buffers are live, sized and disjoint; detail is null.
            unsafe {
                rm_fftlog_inverse_mellin_f32(
                    got.as_ptr(),
                    n,
                    0.25,
                    0.3,
                    back.as_mut_ptr(),
                    back.len(),
                    scratch.as_mut_ptr(),
                    scratch.len(),
                    core::ptr::null_mut(),
                )
            },
            0
        );
        for v in back {
            assert!((v - 1.0).abs() < 1e-5);
        }
    }
}
#[test]
fn ogata_nodes_and_samples_match_core_bits() {
    let n = 40;
    let mut nodes = vec![0.0; n];
    let mut values = [0.0; 2];
    // SAFETY: nodes has n exclusive items; detail is null.
    assert_eq!(
        // SAFETY: buffers are live, sized and disjoint; detail is null.
        unsafe {
            rm_fftlog_hankel_ogata_nodes(
                0,
                1.0,
                n,
                0.05,
                nodes.as_mut_ptr(),
                nodes.len(),
                core::ptr::null_mut(),
            )
        },
        0
    );
    let samples: Vec<_> = nodes.iter().map(|x| (-0.5 * x * x).exp()).collect();
    // SAFETY: samples and values have the declared sizes and are disjoint; detail is null.
    assert_eq!(
        // SAFETY: buffers are live, sized and disjoint; detail is null.
        unsafe {
            rm_fftlog_hankel_ogata(
                samples.as_ptr(),
                samples.len(),
                0,
                1.0,
                n,
                0.05,
                values.as_mut_ptr(),
                values.len(),
                core::ptr::null_mut(),
            )
        },
        0
    );
    let (value, estimate) = math::hankel_ogata(|x| (-0.5 * x * x).exp(), 0, 1.0, n, 0.05).unwrap();
    assert_eq!(values[0].to_bits(), value.to_bits());
    assert_eq!(values[1].to_bits(), estimate.to_bits());
}
