# Worker Notes: FFTLOG-BLOOD-7B (demand-1edb9882b1d84cc49a08fe9d85c0ae8a)

- Plan: Read PLAN.md, blood/PERFORMANCE.md, Blood gate step, and Blood compiler guides (`effects`, `ownership`, `perf`, `style`, `naming`, `traps`).
- Verify unchanged baseline with `blood bench` and `blood profile --alloc`, and check current `blood test` + Rust comparison replay.
- Apply Blood features (effects, ownership, style/naming) and measured hotspot optimizations one kind at a time, preserving bit-for-bit Rust results.
- Document all measurements, gains, unsuccessful trials, and any compiler bugs in `blood/PERFORMANCE.md` and `blood/COMPILER-BUGS.md`, then run all required checks.
- 2027-01-02T07:51:58Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: blood/fftlog/fft.blood, docs/worker-notes/demand-1edb9882b1d84cc49a08fe9d85c0ae8a.md.
- Restored `blood/fftlog/fft.blood` to base commit, verified `blood/gate.sh` green (98 tests, 1459 compared lines), saved `before` bench baseline, and captured alloc profile (30.0K allocs, 3.6MiB, 2.0K buf-copies).
- Kind 1 edit: simplified `catch` arms in `blood/fftlog/batch.blood` to idiomatic single-arm `e =>` binding with `move e`. Testing with `blood/gate.sh`.
- 2027-01-02T07:53:29Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: blood/fftlog/batch.blood, blood/fftlog/fft.blood, docs/worker-notes/demand-1edb9882b1d84cc49a08fe9d85c0ae8a.md.
- Kind 1 (`batch.blood` `catch { e => ... }`) passed `blood/gate.sh` (98 tests, 1459 lines, 0 lint).
- Kind 2 edit: ownership & zero-copy in-place FFT (`fft_radix_in_place`, `fft_bluestein_in_place`, `fft_transform_in_place` + `_f32`), reused `twiddle` capped at `min(n/2, 64)`, in-place `mellin` rotation, pre-allocated `Vec.with_capacity` across `fft`, `mellin`, `uncertainty`, `grid`, `batch`, `coefficient`. Running `blood/gate.sh`, alloc profile, and bench.
- Kind 2 passed `blood/gate.sh` (98 tests, 1459 lines, 0 lint). Alloc profile: wall 8.38ms -> 5.08ms, allocs 30.0K -> 10.0K, bytes 3.6MiB -> 1.3MiB, buf-copies 2.0K -> 0.
- Kind 3 edit: `@inline` hints on hot helpers (`coefficient`, `grid`, `complex`, `gamma`, `fft`), trig CSE in `cf_coefficients`, and stack array `[Complex_ZERO; 64]` for `twiddle` in `fft_radix_in_place`. Running `blood/gate.sh`, alloc profile, and 2 bench runs.
- 2027-01-02T07:57:03Z launcher: no commit for 60 s; 426 s elapsed. Files changed so far: blood/fftlog/batch.blood, blood/fftlog/coefficient.blood, blood/fftlog/complex.blood, blood/fftlog/fft.blood, blood/fftlog/gamma.blood, blood/fftlog/grid.blood, blood/fftlog/mellin.blood, blood/fftlog/uncertainty.blood, docs/worker-notes/demand-1edb9882b1d84cc49a08fe9d85c0ae8a.md.
- Reverted `@inline` hints (no gain above tool noise at `-O3`, slightly higher `low_ringing_offset` variance); kept stack `[Complex_ZERO; 64]` twiddle array and trig CSE in `cf_coefficients`.
- Running final `blood bench --save after`, second `blood bench`, `blood profile bench.main --alloc --no-checksum`, and `blood/gate.sh`.
- 2027-01-02T07:59:37Z launcher: no commit for 61 s; 580 s elapsed. Files changed so far: blood/PERFORMANCE.md, blood/fftlog/batch.blood, blood/fftlog/coefficient.blood, blood/fftlog/fft.blood, blood/fftlog/grid.blood, blood/fftlog/mellin.blood, blood/fftlog/uncertainty.blood, docs/worker-notes/demand-1edb9882b1d84cc49a08fe9d85c0ae8a.md.
- Updated `blood/PERFORMANCE.md` with same-machine before/after bench and alloc numbers, retained changes, and reverted `@inline` trial.
- Verified `blood/gate.sh` (98/98 Blood tests, 0 lint, 1459/1459 bit-identical replay lines, example output match, 0 foreign, 29/29 names), `cargo test --workspace --offline -j 2 --no-fail-fast`, `tools/parts.py --write`, `tools/bibliography.py --check`, `tools/check_exact_numbers.py`, and all `tools/gen_*.py --check` green. Done.
