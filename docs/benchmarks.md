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
