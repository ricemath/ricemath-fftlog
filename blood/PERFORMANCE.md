# Performance of the Blood library

This page is for the developers of `blood/fftlog/`. It records the before-and-after measurements for the Blood 0.0.25 optimization work.

## Setup and how to run

- Compiler: `blood 0.0.25 (store vintage #e480e909)`
- Operating system: Linux 7.0.0-44-generic
- Processor architecture: x86_64
- Environment for every `blood` command: `BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1`, `ulimit -v 8388608`, and `nice -n 10`.
- Run benchmarks from `blood/`:
  ```sh
  (
    cd blood
    ulimit -v 8388608
    export BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1
    nice -n 10 blood bench --save before
    nice -n 10 blood bench --compare before
    nice -n 10 blood bench --save after
    nice -n 10 blood profile bench.main --alloc --no-checksum
  )
  ```
- Saved benchmark files stay in `blood/.blood/`, which git ignores.
- The Blood step of the gate compiles `blood/bench/` with `blood check`. It runs no benchmark and compares no time, because time differs between computers.
- Line samples were not available: the kernel setting `perf_event_paranoid` is 4, so `blood profile --lines` was not run. `blood bench` (two runs or more) and `blood profile bench.main --alloc --no-checksum` were used instead.
- Note: `blood bench --compare before` reports `CHECKSUM_MISMATCH` even on unchanged code because `b.step()` runs a different number of iterations when timing varies, which changes the accumulated return value `acc`.

## Before-and-after benchmark measurements (median ns/iter)

All measurements ran on one computer: two runs on the unchanged baseline (`49f46fa`) with `blood bench --save before` and `before2`, and four runs on the final library (`blood bench --compare before` twice and `blood bench --save after` / `after2` twice). When runs of the same code differ by more than 10 %, the table gives the range.

| Benchmark | Before (ns/iter) | After (ns/iter) | Result |
|---|---:|---:|---|
| `bench_amplitude_phase_std` | 13.9 to 21.5 | 12.4 to 23.6 | within noise (unchanged function) |
| `bench_coefficients` | 116364 to 134855 | 123817 to 140649 | within noise (trig CSE kept; identical bits) |
| `bench_complex_mul` | 186 to 223 | 198 to 224 | within noise (unchanged function) |
| `bench_fft_transform_bluestein` | 10607 (10375 to 10838) | 4861 to 9672 | 11 % to 53 % faster |
| `bench_fft_transform_pow2` | 5422 to 7092 | 3195 to 6628 | up to 41 % faster on quiet runs |
| `bench_ln_gamma` | 1073 to 1217 | 1038 to 1288 | within noise (unchanged function) |
| `bench_ln_gamma_batch` | 7132 to 10179 | 6918 (6670 to 7248) | faster (pre-allocated output `Vec`s) |
| `bench_log_grid` | 809 (779 to 838) | 735 to 1353 | within load noise in timing (0 alloc on error, no `src.clone()`) |
| `bench_low_ringing_offset` | 16164 to 19886 | 15695 to 20387 | within noise (unchanged hot loop) |
| `bench_mellin` | 3014 to 3805 | 2684 to 3366 | 11 % to 29 % faster (-92 % library allocs) |
| `bench_mellin_bluestein` | 11508 to 13290 | 10119 (9731 to 10386) | 10 % to 27 % faster |
| `bench_reciprocal_center` | 2.53 to 3.41 | 2.56 to 3.28 | within noise (unchanged function) |

## Allocation profile (`blood profile bench.main --alloc --no-checksum`)

`bench.main` runs 2000 calls of `mellin` on a 16-point input.

| Metric | Before (unchanged) | After (final) | Change |
|---|---:|---:|---|
| Wall time (median of 6 + 1 warmup) | 8.38 ms | 6.93 ms | -17 % |
| Total allocations | 30.0K | 8.0K | -73 % |
| Library allocations (`ricemath_fftlog`) | 24.0K | 2.0K | -92 % (1 alloc/call: returned `Vec`) |
| Total allocated bytes | 3.6 MiB | 1.0 MiB | -72 % |
| Library allocated bytes | 3.1 MiB | 515.6 KiB | -84 % |
| Buffer copies | 2.0K | 0 | -100 % |
| Runtime allocation sites | 5 | 2 | -60 % (harness `bench.data64` + returned `Vec`) |

## Retained changes and gains

1. **Effects and error forwarding (`blood/fftlog/batch.blood`)**: Replaced the repeated four-variant `Error` match inside `catch` in `ln_gamma_batch`, `reciprocal_center_batch`, and `low_ringing_offset_batch` with single-arm `e =>` and `move e`. Public signatures and error values are unchanged. Timing impact is neutral; code is shorter and idiomatic.
2. **Ownership and in-place FFT (`blood/fftlog/fft.blood`)**: Added private `fft_radix_in_place`, `fft_bluestein_in_place`, and `fft_transform_in_place` (and `_f32` twins) taking `mut data`. Removed redundant clones inside Bluestein (`a`, `b`, `conv`, and nested `fft_radix` calls), validated inputs before cloning in public wrappers, pre-allocated `a` and `b` with `Vec.with_capacity(m)`, and replaced the per-block heap `twiddle` `Vec` with a fixed stack array `[Complex_ZERO; 64]` (and `[Complex_f32_ZERO; 64]`). Gain: removes 10.0K heap allocations and 2.0K buffer copies per 2000 `mellin` calls; `bench_fft_transform_bluestein` is 11 % to 53 % faster and `bench_fft_transform_pow2` is up to 41 % faster on quiet runs.
3. **Buffer reuse and pre-allocation (`blood/fftlog/mellin.blood`, `blood/fftlog/uncertainty.blood`, `blood/fftlog/grid.blood`, `blood/fftlog/batch.blood`, `blood/fftlog/coefficient.blood`)**:
   - `mellin` and `mellin_f32`: pre-allocate `data` with `Vec.with_capacity(n)`, call `fft_transform*_in_place`, and rotate `data` in place instead of allocating a second output `Vec` and a dummy zero work buffer.
   - `inverse_mellin`, `inverse_mellin_f32`, `mellin_u`, `mellin_u_f32`: call `fft_transform*_in_place` and pre-allocate buffers with `Vec.with_capacity`.
   - `log_grid` and `log_grid_f32`: validate inputs before allocating and build `out` with `Vec.with_capacity(n)` instead of cloning `src` and overwriting every element.
   - `batch.blood` and `coefficient.blood`: pre-allocate output `Vec`s with `Vec.with_capacity`.
   - Gain: `mellin` library allocations drop by 92 % (24.0K to 2.0K) and library allocated bytes drop by 84 % (3.1 MiB to 515.6 KiB); `bench_mellin` is 11 % to 29 % faster, `bench_mellin_bluestein` is 10 % to 27 % faster, `bench_ln_gamma_batch` is faster, and `log_grid` performs zero allocations on invalid input.
4. **Trigonometric common subexpression elimination (`blood/fftlog/coefficient.blood`)**: Compute `trig_cos(phase)` and `trig_sin(phase)` once per coefficient instead of twice in `cf_coefficients`. Operation order and every result bit are unchanged. Timing change is within measurement noise; kept because it removes duplicate trig calls with no downside.

## Unsuccessful trials (not kept)

1. **Removing `data0.clone()` in public `fft_radix`**: Changing `fft_radix` to mutate `data0` without cloning was refused by the Blood ownership checker because the public parameter is not `mut`. Changing the public parameter to `mut` would change the public signature with no measured gain over the private in-place helper. Not kept.
2. **Adding `@inline` to private helpers**: Added `@inline` to private helpers in `coefficient.blood`, `grid.blood`, `complex.blood`, `gamma.blood`, and `fft.blood`. At `-O3`, LLVM already inlines small helpers; two runs showed no gain above tool noise (`bench_coefficients` 146391 to 147577 ns; `bench_low_ringing_offset` 22221 to 31647 ns). Reverted.

## Functions slower for clearer code

None. No function was made slower for clearer code.

## Benchmark coverage and excluded functions

`blood/fftlog/` defines 45 public functions (more than 40). `blood/bench/bench.blood` has 12 benchmarks covering 10 distinct public functions (`Complex.mul`, `ln_gamma`, `fft_transform` for power-of-two and Bluestein lengths, `mellin` for power-of-two and Bluestein lengths, `coefficients`, `low_ringing_offset`, `log_grid`, `reciprocal_center`, `amplitude_phase_std`, and `ln_gamma_batch`) with fixed inputs from `examples/blood_table.rs`.

The 35 excluded public functions (small accessors/constructors, scratch-length helpers, wrappers over benchmarked kernels, or `_f32` twins of benchmarked functions) are:
`Complex.new`, `Complex.add`, `Complex.sub`, `Complex_f32.new_f32`, `Complex_f32.add`, `Complex_f32.sub`, `Complex_f32.mul`, `Error.message`, `fft_size_float`, `fft_is_pow2`, `fft_work_len`, `fft_remainder`, `fft_cis`, `fft_cis_f32`, `fft_radix`, `fft_radix_f32`, `fft_bluestein`, `fft_bluestein_f32`, `fft_transform_f32`, `ln_gamma_f32`, `coefficients_f32`, `low_ringing_offset_f32`, `log_grid_f32`, `reciprocal_center_f32`, `mellin_scratch_len`, `mellin_f32`, `inverse_mellin`, `inverse_mellin_f32`, `fht_scratch_len`, `fht_u_scratch_len`, `mellin_u`, `mellin_u_f32`, `amplitude_phase_std_f32`, `reciprocal_center_batch`, `low_ringing_offset_batch`.

## Budget and unchanged modules

The cumulative size limit (3000 changed/added lines, 30 changed/new files) was not reached. No module was omitted for budget reasons. The unchanged modules (`complex.blood`, `error.blood`, `gamma.blood`, `transform.blood`, `ogata.blood`, `spherical.blood`, `math_*.blood`) had no allocation or ownership hotspot in profiling, and `trig_rem_pio2` / `fft_remainder` loop-trap findings were left unchanged to preserve exact Rust bit-for-bit operation order.

## Verification summary

- Blood unit and native tests (`blood test --engine native`): 98 picked, 98 executed, 98 passed, 0 failed, 0 skipped, 0 refused.
- `Not ported` entries in `blood/fftlog/*.blood`: 24 lines (unchanged from before 7A).
- Rust comparison replay (`blood/check/`): 1459 lines compared, all bit-identical.
- Public signatures changed: none.
- Compiler faults: none (`blood/COMPILER-BUGS.md` unchanged).
