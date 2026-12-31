# Benchmarks

## Radix-two butterfly, sin and cos moved out of the loop

Method: the radix-two transform in `src/fft.rs` was timed against a copy of the
old code (sin and cos for every butterfly) in the same test binary. Each code runs
2000 calls per round on the same 1,024 complex inputs, five rounds, and the best
round is kept. Run it with:

    cargo test --release --lib -- --include-ignored --nocapture bench_

Results, f64, 1,024 points, per call:

| Size | Before (old code) | After (new code) | Speed-up |
|-----:|------------------:|-----------------:|---------:|
| 1,024 | 125.4 µs | 56.8 µs | 2.21 times |

The results are equal bit for bit (see the `old_compare` tests in `src/fft.rs`),
so only the time changes. Times depend on the machine and on load; the ratio is
the figure to compare.

## Batch calls and SIMD

Each batch call in `ricemath_fftlog::batch` runs one plain `f64` function over a table
and writes into a slice of the caller. The scalar function is the definition: each
result has its bits. No fused multiply-add and no changed order of a sum.

The library has few plain `f64` functions that a user calls for each row. The rest are
whole-array transforms (`fht`, `mellin`, `spherical_bessel` and their inverses), which
work on one array and are not row calls. Three functions are chosen. Their C exports use the same names with the `rm_fftlog_`
prefix. Python exposes the same names and accepts native double buffers, including
read-only inputs and strided buffers. Output buffers must be writable.

Each call processes all rows. It writes NaN for each failed row and reports the first
failed index and the scalar error. Length errors preserve outputs. No batch timing
was measured in this run.

The choice excludes `hankel_ogata`, which sums an input array, and
`amplitude_phase_std`, which is a helper for measured numbers. Float conversions
and complex constructors are type helpers, rather than table formulas.

Three functions are chosen:

| Function | Batch call | SIMD candidate | Reason |
|---|---|---|---|
| `ln_gamma` | `ln_gamma_batch` | No | It calls `ln`, which is built on `libm` log, atan2 and hypot; the number of steps of the shift loop depends on the row. |
| `reciprocal_center` | `reciprocal_center_batch` | No | The main work is `exp`, and a check of the input for each row. |
| `low_ringing_offset` | `low_ringing_offset_batch` | No | It evaluates two complex log-gamma values through `ln_gamma_split`; logarithms and argument-dependent shifts dominate. |

No chosen function is a SIMD candidate, so this task writes no SIMD kernel. This run
measured no speed of the batch calls, so the page states none.
