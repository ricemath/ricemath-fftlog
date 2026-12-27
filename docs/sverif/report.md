# SVERIF-2 report: ricemath-fftlog 0.1.0

Base commit 41ab084. Statements: docs/sverif/dod.md (129 ids). Code under src/ is not changed.

## Method

- tools/sverif/fresh_points.py draws fresh points (route O: mpmath 1.3.0 at 50 digits; route X: scipy 1.16.3) and writes tests/sverif/generated/fresh_points.tsv. No point equals a row of tests/fixtures/ after rounding to f32 or f64. Every input is exact in f32.
- tests/sverif.rs replays them with the tolerances of the spec (64, 128, 128, 512 eps; grid 2 eps, reciprocal_center 4 eps). For `fht` the oracle value is the scipy value (route X).
- Only part of the 129 statements is checked. The time limit of the run was 40 minutes. Each unchecked statement is SKIPPED, never yes.

## Findings

- F1 (grade C), D2.17: `reciprocal_center` computes `exp(offset - ln(center))`, so it loses accuracy when `center` is far from 1. Input center = 1.0000000031710769e-30 (f32 value), offset = 10. Expected 2.2026465724959102e34 (mpmath exp(10)/center, 50 digits). Actual 2.2026465724958955e34 (relative error 6.6e-14, about 300 eps). Ignored test: `finding_f1_reciprocal_center_extreme_center`.
- F2 (grade C), D2.4: `coefficients` exceeds 128 eps scale when the phase y = 2 pi m / (n dln) is above 100. Input mu = 3.5, bias = -0.25, n = 33, dln = 0.009999999776482582, offset = 0.9225136637687683, item m = 8 (y = 152). Expected re 0.22564444480004917 (mpmath, 50 digits), actual 0.2256444448000854, error 3.6e-14 against the limit 2.8e-14. The phase of the result is near 330, so one ulp of it is 5.7e-14: the cause may be the spec limit and not only the code. Ignored test: `finding_f2_coefficients_large_phase`.
- F3 (grade C), D5.6: wasm/js/index.d.ts lacks `fhtU`, `ifhtU`, `sphericalBesselU`, `isphericalBesselU`, `mellinU`. If an open wasm row adds them, this is not a finding. Ignored test: `finding_f3_wasm_exports_uncertainty_functions`.
- F4 (grade B), D6.6: README.md names only some public functions; the list is in docs/pages/functions.md.
- F5 (grade B): the SKIPPED statements. They are all statements not marked yes or no in the table. Reasons: time limit; fewer fresh points than the statement asks (D2.1, D2.6, D2.8, D2.9, D2.16, D4.1); only `fht` checked among the functions of the statement (D3.11, D3.12, D3.18). The python tests do not name `mellin_scratch_len` or `fht_u_scratch_len` (D5, B).

## Missing tools

- `cargo public-api`: not installed. The `pub use` lines of src/lib.rs were read instead.
- Coverage (`cargo llvm-cov --summary-only`): SKIPPED (not run; coverage is not correctness evidence).
- No network was used. mpmath and scipy came from the local Python.
- Not run: the binding test suites; the fuzz of D3.24; the mutation tests.

## Ignored tests

F2 update: The gamma phase now keeps a second part through coefficient phase reduction.
`finding_f2_coefficients_large_phase` is enabled. It checks the fresh points and item 8
of the original F2 input, with the same limit of 128 eps scale for both components.
`tools/sverif/large_phase.py` generates the added oracle values with mpmath at 60 digits.
The reported real value 0.22564444480004917 uses `dln = 0.009999999776482582`.
At `dln = 0.01`, the oracle real value is 0.22564687000626416. The test checks both inputs.
The commands below record the original verification run.

Command: `cargo test --offline --test sverif -- --ignored`. Result: 3 tests run, 3 FAILED, as stated: `finding_f1_reciprocal_center_extreme_center` (reciprocal_center: got 22026465724958955000000000000000000 want 22026465724959100000000000000000000), `finding_f2_coefficients_large_phase` (got 0.2256444448000854 want 0.22564444480004917), `finding_f3_wasm_exports_uncertainty_functions` (wasm does not export fhtU).
Command: `cargo test --offline --test sverif` -> 20 passed, 0 failed, 3 ignored.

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
| D2.1 | SKIPPED | 8 fresh points (not 30) pass in f64 and f32 (tests/sverif.rs fresh_ln_gamma_*); the count asked is not reached |
| D2.2 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D2.3 | yes | tests/sverif.rs ln_gamma_real_axis_identities (ln Gamma(0.5) compared with libm closed form) |
| D2.4 | no | F2: tests/sverif.rs finding_f2_coefficients_large_phase; items with y = 2 pi m/(n dln) <= 100 pass (fresh_coefficients_*) |
| D2.5 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D2.6 | SKIPPED | 6 fresh points (not 20) agree with the oracle formula and scipy (fresh_low_ringing_offset_*) |
| D2.7 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D2.8 | SKIPPED | 6 fresh points (not 20) agree with scipy.fft.fhtoffset |
| D2.9 | SKIPPED | 9 fresh points (not 20), n = 1..5, 31, 255, 256, 257, pass in f64 and f32 (fresh_fht_*) |
| D2.10 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D2.11 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D2.12 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D2.13 | yes | tests/sverif.rs scratch_len_formula_and_edges, n = 1..4096 |
| D2.14 | yes | tests/sverif.rs fht_exact_scratch_and_round_trip (exact scratch, 10 sizes) |
| D2.15 | yes | tests/sverif.rs fht_exact_scratch_and_round_trip (10 sizes, bias 0, one offset) |
| D2.16 | SKIPPED | 6 fresh grids (not 20) pass in f64 and f32 (fresh_grid_*) |
| D2.17 | no | F1: tests/sverif.rs finding_f1_reciprocal_center_extreme_center; interior points pass within 4 eps |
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
| D3.11 | SKIPPED | only `fht` checked (fht_input_errors_leave_out_unchanged) |
| D3.12 | SKIPPED | only `fht` checked: NaN names `a`, Length expected/found, out unchanged |
| D3.13 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D3.14 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D3.15 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D3.16 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D3.17 | SKIPPED | not checked in this run (40-minute limit); no evidence |
| D3.18 | SKIPPED | only `fht_scratch_len` checked (scratch_len_formula_and_edges) |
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
| D5.6 | no | F3: wasm/js/index.d.ts has no fhtU, ifhtU, sphericalBesselU, isphericalBesselU, mellinU (unless an open wasm row adds them) |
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
| D6.6 | no | F4: README.md names ln_gamma and a few functions only; it links to docs/pages/functions.md for the list |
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

SVERIF: C 2026-12-26 41ab084
