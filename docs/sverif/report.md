# SVERIF-2 report: ricemath-fftlog 0.1.0

Base commit 41ab084. Statements: docs/sverif/dod.md (129 ids). Code under src/ is not changed.

## Method

- tools/sverif/fresh_points.py draws fresh points (route O: mpmath 1.3.0 at 50 digits; route X: scipy 1.16.3) and writes tests/sverif/generated/fresh_points.tsv. No point equals a row of tests/fixtures/ after rounding to f32 or f64. Every input is exact in f32.
- tests/sverif.rs replays them with the tolerances of the spec (64, 128, 128, 512 eps; grid 2 eps, reciprocal_center 4 eps). For `fht` the oracle value is the scipy value (route X).
- Only part of the 129 statements is checked. The time limit of the run was 40 minutes. Each unchecked statement is SKIPPED, never yes.

## Findings

Recheck 1 (base d1cb5ca). Command: `cargo test --offline --test sverif` -> 27 passed, 0 failed, 0 ignored.

- F1 (was C), D2.17: closed. `finding_f1_reciprocal_center_extreme_center` passes without `#[ignore]` (FIX-1).
- F2 (was C), D2.4: closed. `finding_f2_coefficients_large_phase` passes without `#[ignore]` (FIX-2).
- F3 (was C), D5.6: closed. `finding_f3_wasm_exports_uncertainty_functions` passes without `#[ignore]`; wasm/js/index.d.ts declares `fhtU` and the other `_u` functions (FIX-3).
- F4 (was B), D6.6: closed. README.md names `fht_u`, `ifht_u`, `spherical_bessel_u`, `ispherical_bessel_u`, `mellin_u`, `amplitude_phase_std`, `fht_u_scratch_len`, `ln_gamma`; `for each pub fn name of src/*.rs, grep README.md` -> no name missing.
- F5 (was B): closed for the statements it named. `fresh_point_counts_reach_the_statement_limits` checks 30 ln_gamma points and 20 points for each other function; the `d3_*` tests probe empty, NaN and inf `a`; python/tests/test_uncertainty.py:110-112 names `mellin_scratch_len` and `fht_u_scratch_len`. The other statements stay SKIPPED in the table (time limit); they are not findings.

No finding is open. No code was changed in this row.

## Missing tools

- `cargo public-api`: not installed. The `pub use` lines of src/lib.rs were read instead.
- Coverage (`cargo llvm-cov --summary-only`): SKIPPED (not run; coverage is not correctness evidence).
- mpmath: `python3 -I -c 'import mpmath'` works.
- Not run: the binding test suites; the fuzz of D3.24; the mutation tests.

## Ignored tests

None. No test of tests/sverif.rs is ignored.

## Gate

`tools/gate.sh` ran with run-local temporary and cache folders. The Rust, lint (standard v1, ruff on tools/sverif), C, Java, C# and Go steps passed. It stopped at the Python step: `python/tests/test_wheel_contract.py` test_loader_prefers_bundled_library_and_keeps_fallbacks failed (`ImportError not raised`, line 70). This row changes nothing under python/; the failure comes from the environment of this machine or from the base, and the steps after it did not run. GATE GREEN was not reached in this run.

## Statements

| id | result | evidence |
|---|---|---|
| D1.1 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D1.2 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D1.3 | yes | src/transform.rs:31 `pub fn fht_scratch_len(n: usize) -> Option<usize>` |
| D1.4 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D1.5 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D1.6 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D1.7 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D1.8 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D1.9 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D1.10 | yes | `grep -rnE 'todo!|unimplemented!|panic!' src/` -> no output |
| D1.11 | yes | `grep -L 'status: implemented' spec/*.yaml` -> no output |
| D1.12 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D1.13 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D1.14 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D1.15 | yes | src/complex.rs:9 `#[repr(C)]`, :31 `pub const fn new` |
| D1.16 | yes | src/lib.rs:4 `#![no_std]`; `cargo tree --offline -e normal` lists libm only |
| D1.17 | yes | Cargo.toml:2-3 name ricemath-fftlog, version 0.1.0 |
| D2.1 | yes | tests/sverif.rs fresh_ln_gamma_f64/f32 and fresh_point_counts_reach_the_statement_limits (30 points) |
| D2.2 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D2.3 | yes | tests/sverif.rs ln_gamma_real_axis_identities (ln Gamma(0.5) compared with libm closed form) |
| D2.4 | yes | tests/sverif.rs finding_f2_coefficients_large_phase passes (recheck 1) |
| D2.5 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D2.6 | yes | tests/sverif.rs fresh_low_ringing_offset_* with 20 points (fresh_point_counts_reach_the_statement_limits) |
| D2.7 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D2.8 | yes | tests/sverif.rs fresh_low_ringing_offset_* with 20 points; oracle formula and scipy |
| D2.9 | yes | tests/sverif.rs fresh_fht_f64/f32 with 20 points (fresh_point_counts_reach_the_statement_limits) |
| D2.10 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D2.11 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D2.12 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D2.13 | yes | tests/sverif.rs scratch_len_formula_and_edges, n = 1..4096 |
| D2.14 | yes | tests/sverif.rs fht_exact_scratch_and_round_trip (exact scratch, 10 sizes) |
| D2.15 | yes | tests/sverif.rs fht_exact_scratch_and_round_trip (10 sizes, bias 0, one offset) |
| D2.16 | yes | tests/sverif.rs fresh_grid_f64/f32 with 20 points (fresh_point_counts_reach_the_statement_limits) |
| D2.17 | yes | tests/sverif.rs finding_f1_reciprocal_center_extreme_center passes (recheck 1) |
| D2.18 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D2.19 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D2.20 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D2.21 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D2.22 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D2.23 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D2.24 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D2.25 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D2.26 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D2.27 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D3.1 | yes | tests/sverif.rs ln_gamma_range_ends |
| D3.2 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D3.3 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D3.4 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D3.5 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D3.6 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D3.7 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D3.8 | yes | tests/sverif.rs log_grid_edges_and_errors (f32 overflow; reciprocal_center f32 error, f64 ok) |
| D3.9 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D3.10 | yes | tests/sverif.rs log_grid_edges_and_errors |
| D3.11 | yes | tests/sverif.rs d3_real_transforms_reject_bad_a_and_leave_out_unchanged, d3_mellin_functions_reject_bad_input_and_leave_out_unchanged |
| D3.12 | yes | tests/sverif.rs d3_real_transforms_reject_bad_a_and_leave_out_unchanged, d3_mellin_functions_reject_bad_input_and_leave_out_unchanged |
| D3.13 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D3.14 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D3.15 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D3.16 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D3.17 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D3.18 | yes | tests/sverif.rs d3_scratch_len_functions_follow_the_range_note |
| D3.19 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D3.20 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D3.21 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D3.22 | SKIPPED | InvalidInput, Length, Overflow reached; Write reached through Display (error_write_variant_is_reachable_through_display); public-call reachability of Write not read |
| D3.23 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D3.24 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D4.1 | SKIPPED | 4 points (not 30): ln_gamma_conjugate_symmetry |
| D4.2 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D4.3 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D4.4 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D4.5 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D4.6 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D4.7 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D4.8 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D4.9 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D4.10 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D4.11 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D4.12 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D4.13 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D4.14 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D4.15 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D4.16 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D4.17 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D4.18 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D4.19 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D4.20 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D4.21 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D5.1 | SKIPPED | header has 59 `rm_fftlog_` lines; each name was not compared one by one |
| D5.2 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D5.3 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D5.4 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D5.5 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D5.6 | yes | tests/sverif.rs finding_f3_wasm_exports_uncertainty_functions passes; wasm/js/index.d.ts declares fhtU |
| D5.7 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D5.8 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D5.9 | SKIPPED | every public function name appears in go/*_test.go and go/cgo test; export list and error variants not compared |
| D5.10 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D5.11 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D5.12 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D5.13 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D5.14 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D5.15 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D5.16 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D5.17 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D5.18 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D5.19 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D6.1 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D6.2 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D6.3 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D6.4 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D6.5 | SKIPPED | `cargo test --offline --doc` -> 21 passed; count against 25 items not compared |
| D6.6 | yes | README.md names the public functions (see F4) |
| D6.7 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D6.8 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D6.9 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D6.10 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D6.11 | yes | `grep -rn /home/ .` hits only docs/sverif/dod.md (quotes the command) and tools/check_pages.py:27 (a banned-pattern regex) |
| D7.1 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D7.2 | yes | gate step "fixtures match tests/fixtures/MANIFEST" ran before the stop of the gate (see Gate) |
| D7.3 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D7.4 | yes | `grep -rn '#\[ignore' tests/ capi/tests/` has a reason string on each hit |
| D7.5 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D7.6 | yes | values.tsv counts: 36 coefficients, 72 ln_gamma, 18 low_ringing_offset, 18 fht, 2 gaussian_pair |
| D7.7 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D7.8 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D7.9 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D7.10 | SKIPPED | not checked in this run (40-minute limit); no evidence |


SVERIF: A 2026-12-26 d1cb5ca
