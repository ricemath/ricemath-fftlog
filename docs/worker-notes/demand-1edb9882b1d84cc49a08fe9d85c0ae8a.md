# Worker Notes: FFTLOG-BLOOD-7B (demand-1edb9882b1d84cc49a08fe9d85c0ae8a)

- Plan: Read PLAN.md, blood/PERFORMANCE.md, Blood gate step, and Blood compiler guides (`effects`, `ownership`, `perf`, `style`, `naming`, `traps`).
- Verify unchanged baseline with `blood bench` and `blood profile --alloc`, and check current `blood test` + Rust comparison replay.
- Apply Blood features (effects, ownership, style/naming) and measured hotspot optimizations one kind at a time, preserving bit-for-bit Rust results.
- Document all measurements, gains, unsuccessful trials, and any compiler bugs in `blood/PERFORMANCE.md` and `blood/COMPILER-BUGS.md`, then run all required checks.
