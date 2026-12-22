# Changelog

## Unreleased

- Add the Python package `pyrmathfftlog` in `python/`: ctypes over the C library,
  typed functions, `FftlogError` with kind, name and reason, and tests that replay the fixtures.

- Add the C library in `capi/`, a generated header, and C99 tests.
  Cover both precisions, fixture bits, errors, and concurrent calls.

- Add `log_grid` and `reciprocal_center` for both float types.

- Add `fht_scratch_len`, `fht`, and `ifht` for both float types.
  Use radix two and Bluestein transforms with caller-owned scratch.

- Add `coefficients` and `low_ringing_offset`. Both support f32 and f64.

- Seed: `ln_gamma`, type `Complex`, the error type, the fixtures and the gate.
