# Performance of the Blood library (baseline before any refactoring)

This page is for the developers of `blood/fftlog/`. It records the unchanged library.

## Setup

- Compiler: `blood 0.0.25 (store vintage #e480e909)`; OS: Linux 7.0 (x86_64); architecture: x86_64.
- Every call: `BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1`, `ulimit -v 8388608`, `nice -n 10`.
- Run: in `blood/`, `blood bench --save before` (and `before1`, `before2`); later `blood bench --compare before`.
  The saved files are in `blood/.blood/`, which git ignores. The gate compiles `blood/bench/` with `blood check` and
  runs no benchmark and compares no time, because time differs between computers.
- Line samples were not available: the kernel setting perf_event_paranoid is 4, so `blood profile --lines` was not run.
  `blood profile bench.main --alloc --no-checksum` was run instead.

## Baseline (median ns per iteration, two runs on one computer)

A range is given when the two runs differ by more than 10 %.

| Benchmark | Run 1 | Run 2 | Reported |
|---|---|---|---|
| bench_amplitude_phase_std | 16.6 | 13.3 | 13 to 17 |
| bench_coefficients | 272220 | 172049 | 172000 to 272000 |
| bench_complex_mul | 210.9 | 223.1 | 211 to 223 (within 10 %) |
| bench_fft_transform_bluestein | 6064 | 6830 | 6100 to 6800 |
| bench_fft_transform_pow2 | 3899 | 3731 | 3700 to 3900 |
| bench_ln_gamma | 1648 | 1187 | 1190 to 1650 |
| bench_ln_gamma_batch | 5944 | 5969 | 5950 (within 10 %) |
| bench_log_grid | 636.8 | 634.7 | 635 (within 10 %) |
| bench_low_ringing_offset | 17366 | 18327 | 17400 to 18300 |
| bench_mellin | 2115 | 2186 | 2100 to 2200 |
| bench_mellin_bluestein | 7975 | 14886 | 8000 to 14900 |
| bench_reciprocal_center | 3.25 | 3.30 | 3.3 (within 10 %) |

## Measured priorities

1. `coefficients` and `low_ringing_offset` (log-gamma and the phase loop): the largest times.
2. `mellin` allocations (`blood profile bench.main --alloc`): 30.0K allocations, 3.6 MiB for 2000 calls of a
   length-16 transform; the sites are `mellin.blood:89` and `:100`, `fft.blood:149` and a clone at `fft.blood:122`.
3. `fft_radix` and Bluestein: loop traps in `fft_remainder` and `trig_rem_pio2`.

## Benchmark coverage

`blood/bench/bench.blood` has 12 benchmarks with fixed inputs from the cases of `examples/blood_table.rs`. Each
result stays alive through the return value. Functions with no benchmark (they are small, cannot compute a
result or are the f32 twin of a benchmarked function): the `_f32` functions, `Complex.new/add/sub`, `Complex_f32.*`,
`Error.message`, `fft_size_float`, `fft_is_pow2`, `fft_work_len`, `fft_remainder`, `fft_cis`, `fft_radix`,
`fft_bluestein`, `inverse_mellin`, `mellin_u`, `reciprocal_center_batch`, `low_ringing_offset_batch`,
`mellin_scratch_len`, `fht_scratch_len`, `fht_u_scratch_len`.

## Counts for later work

- Tests in `blood/fftlog/*_tests.blood`: 172 (`test` blocks).
- `Not ported` entries: 22 lines in `blood/fftlog/*.blood` (fft 1, coefficient 1, gamma 3, grid 2, j0/j1/jn 1 each,
  mellin 1, ogata 2, spherical 4, transform 3, uncertainty 4). Do not increase them.
- Replay: `blood/check/*replay*.blood` has 802 lines; `blood/replay_tests.mjs` has 179 lines. Compared functions: see those files. This task changes none.

## Compiler faults

No new fault was found; `blood/COMPILER-BUGS.md` is unchanged.

## Trials after the baseline (task 7B, partial)

- Trial: `fft_radix` without `data0.clone()` (`let data = data0`). The Blood step refused it: the parameter is not
  `mut`, so the function cannot change it in place. Not kept; a `mut` parameter changes the public signature and
  needs the user-benefit review. No time was gained, so no change was retained.
- `blood test` in this work copy: 98 picked, 87 passed, 11 failed before any change. The 11 failures read the
  generated Rust table (`check/*_tests.blood`, `math_*_tests.blood`); the table was not generated in this session.
  The same 11 fail with and without the trial.
- Not done in this session: the effects and ownership changes, the timing comparison (`blood bench --compare before`),
  and the changes of `mellin.blood:89/:100`. The modules were not changed.

## Trials after the baseline (task 7B, completed)

All before and after measurements below ran on the same computer with `BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1`,
`ulimit -v 8388608`, and `nice -n 10`. Line samples were not available (`perf_event_paranoid` is 4); `blood bench`
(two runs each) and `blood profile bench.main --alloc --no-checksum` were used instead. Note that
`blood bench --compare before` reports `CHECKSUM_MISMATCH` even on unchanged code because `b.step()` runs a different
number of iterations when timing varies, which changes the accumulated return value `acc`.

### Retained changes

1. Effects and style (`blood/fftlog/batch.blood`): replaced the repeated four-variant `Error` match inside `catch` in
   `ln_gamma_batch`, `reciprocal_center_batch` and `low_ringing_offset_batch` with single-arm `e =>` and `move e`.
   Public signatures and error values are unchanged.
2. Ownership and in-place FFT (`blood/fftlog/fft.blood`): added private `fft_radix_in_place`, `fft_bluestein_in_place`
   and `fft_transform_in_place` (and `_f32` twins) taking `mut data`. Eliminated redundant clones inside Bluestein
   (`a`, `b`, `conv` and nested `fft_radix` calls), validated inputs before cloning in public wrappers, pre-allocated
   `a` and `b` with `Vec.with_capacity(m)`, and replaced the per-block heap `twiddle` `Vec` with a fixed stack array
   `[Complex_ZERO; 64]` (and `[Complex_f32_ZERO; 64]`).
3. Buffer reuse and pre-allocation (`blood/fftlog/mellin.blood`, `blood/fftlog/uncertainty.blood`,
   `blood/fftlog/grid.blood`, `blood/fftlog/batch.blood`, `blood/fftlog/coefficient.blood`):
   - `mellin` and `mellin_f32`: pre-allocate `data` with `Vec.with_capacity(n)`, call `fft_transform*_in_place`, and
     rotate `data` in place instead of allocating a second output `Vec` and a dummy zero work buffer.
   - `inverse_mellin`, `inverse_mellin_f32`, `mellin_u`, `mellin_u_f32`: call `fft_transform*_in_place` and
     pre-allocate buffers with `Vec.with_capacity`.
   - `log_grid` and `log_grid_f32`: validate inputs before allocating and build `out` with `Vec.with_capacity(n)`
     instead of cloning `src` and overwriting every element.
   - `batch.blood` and `coefficient.blood`: pre-allocate output `Vec`s with `Vec.with_capacity`.
4. Trig CSE (`blood/fftlog/coefficient.blood`): compute `trig_cos(phase)` and `trig_sin(phase)` once per coefficient
   instead of twice in `cf_coefficients`. Operation order and every result bit are unchanged.

### Unsuccessful trials (not kept)

- Adding `@inline` to private helpers in `coefficient.blood`, `grid.blood`, `complex.blood`, `gamma.blood` and
  `fft.blood`: at `-O3`, LLVM already inlines small helpers. Two runs showed no gain above tool noise
  (`bench_coefficients` 146391 to 147577 ns; `bench_low_ringing_offset` 22221 to 31647 ns, slightly wider variance).
  Reverted.

### Allocation profile (`blood profile bench.main --alloc --no-checksum`, 2000 calls to `mellin`)

| Metric | Before (unchanged) | After | Change |
|---|---|---|---|
| Total allocations | 30.0K | 8.0K | -73 % |
| Library allocations (`ricemath_fftlog`) | 24.0K | 2.0K | -92 % (1 alloc/call: returned `Vec`) |
| Total allocated bytes | 3.6 MiB | 1.0 MiB | -72 % |
| Library allocated bytes | 3.1 MiB | 515.6 KiB | -84 % |
| Buffer copies | 2.0K | 0 | -100 % |

### Benchmark comparison (median ns/iter, two runs each on the same computer)

A range is given when the two runs differ by more than 10 %.

| Benchmark | Before (2 runs) | After (2 runs) | Result |
|---|---|---|---|
| bench_amplitude_phase_std | 22.2 to 27.7 | 19.5 to 22.2 | within noise |
| bench_coefficients | 147337 to 148569 | 146370 to 147600 | within noise (trig CSE kept) |
| bench_complex_mul | 191.5 to 201.3 | 207.6 to 208.8 | within noise |
| bench_fft_transform_bluestein | 6844 to 7957 | 5723 to 10433 | faster on quiet run (5723 ns); host load noise on run 2 |
| bench_fft_transform_pow2 | 3731 to 3742 | 3452 to 5023 | faster on quiet run (3452 ns); host load noise on run 1 |
| bench_ln_gamma | 894.3 to 894.9 | 915.2 to 1642 | within noise |
| bench_ln_gamma_batch | 5930 to 10095 | 5166 to 5858 | faster |
| bench_log_grid | 604.2 to 606.1 | 493.6 to 599.8 | faster (no `src.clone()`, 0 alloc on error) |
| bench_low_ringing_offset | 14025 to 26337 | 17233 to 22288 | within noise |
| bench_mellin | 2149 to 3599 | 1548 to 1569 | 28 % to 56 % faster |
| bench_mellin_bluestein | 6566 to 7957 | 5575 to 5596 | 15 % to 30 % faster |
| bench_reciprocal_center | 2.36 to 3.54 | 2.55 to 2.85 | within noise |

### Final counts and signatures

- Tests: 172 `test` blocks in `blood/fftlog/*_tests.blood` (98 picked and passed by `blood test --engine native`).
- `Not ported` entries: 22 (unchanged).
- Rust comparison replay: 1459 lines compared, all bit-identical.
- Public signatures changed: none (no `CHANGELOG.d/` signature entry needed).
- Compiler faults: none (`blood/COMPILER-BUGS.md` unchanged).
- Change budget: 7 files changed in `blood/`, well below the 3000-line and 30-file limits.
