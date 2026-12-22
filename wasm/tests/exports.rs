//! The exports give the same bits as the Rust API, report errors and free their buffers.
use ricemath_fftlog::{self as math, Complex};
use ricemath_fftlog_wasm::{DETAIL_ITEMS, rm_alloc, rm_fht, rm_free, rm_log_grid};

#[cfg(test)]
fn numbers(s: &str) -> Vec<f64> {
    s.split(',').map(|v| v.parse().unwrap()).collect()
}

#[test]
fn fht_fixtures_have_identical_bits() {
    let mut rows = 0;
    for line in include_str!("../../tests/fixtures/values.tsv")
        .lines()
        .skip(2)
    {
        let cols: Vec<_> = line.split('\t').collect();
        if cols[0] != "fht" {
            continue;
        }
        let a: Vec<_> = cols[1].split(';').collect();
        let (mu, bias, dln, offset): (f64, f64, f64, f64) = (
            a[0].parse().unwrap(),
            a[1].parse().unwrap(),
            a[2].parse().unwrap(),
            a[3].parse().unwrap(),
        );
        let input = numbers(a[4]);
        let mut want = vec![0.0; input.len()];
        let mut scratch = vec![Complex::ZERO; math::fht_scratch_len(input.len()).unwrap()];
        math::fht(&input, mu, dln, offset, bias, &mut want, &mut scratch).unwrap();
        let n = input.len();
        let (pa, po) = (rm_alloc(n), rm_alloc(n));
        // SAFETY: both buffers hold n items from rm_alloc; detail is null.
        unsafe { core::slice::from_raw_parts_mut(pa, n) }.copy_from_slice(&input);
        // SAFETY: both buffers hold n items from rm_alloc; detail is null.
        let status = unsafe { rm_fht(pa, n, mu, dln, offset, bias, po, core::ptr::null_mut()) };
        assert_eq!(status, 0);
        // SAFETY: po holds n items.
        let got = unsafe { core::slice::from_raw_parts(po, n) }.to_vec();
        // SAFETY: the pairs come from rm_alloc.
        unsafe {
            rm_free(pa, n);
        }
        // SAFETY: the pair comes from rm_alloc.
        unsafe {
            rm_free(po, n);
        }
        for (g, w) in got.iter().zip(&want) {
            assert_eq!(g.to_bits(), w.to_bits());
        }
        rows += 1;
    }
    assert_eq!(rows, 18);
}

#[test]
fn error_names_the_argument_and_the_reason() {
    let out = rm_alloc(4);
    let detail = rm_alloc(DETAIL_ITEMS);
    // SAFETY: out has 4 items and detail has DETAIL_ITEMS items.
    let status = unsafe { rm_log_grid(-1.0, 0.5, out, 4, detail) };
    assert_eq!(status, 1);
    // SAFETY: detail has DETAIL_ITEMS items, that is 120 bytes.
    let bytes =
        unsafe { core::slice::from_raw_parts(detail.cast::<u8>(), DETAIL_ITEMS * 8) }.to_vec();
    let text = |from: usize, to: usize| {
        let part = &bytes[from..to];
        let end = part.iter().position(|b| *b == 0).unwrap_or(part.len());
        String::from_utf8(part[..end].to_vec()).unwrap()
    };
    assert_eq!(text(8, 40), "center");
    assert_ne!(text(40, 120), "");
    // SAFETY: the pairs come from rm_alloc.
    unsafe {
        rm_free(out, 4);
    }
    // SAFETY: the pair comes from rm_alloc.
    unsafe {
        rm_free(detail, DETAIL_ITEMS);
    }
}
