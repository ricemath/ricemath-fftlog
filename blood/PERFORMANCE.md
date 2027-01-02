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
