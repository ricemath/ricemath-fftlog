KEY_TAIL: SVERIF-FIX-1-GRID-RECIPROCAL
TITLE: Fftlog fix: reciprocal_center accuracy for a centre far from 1
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md. `reciprocal_center` computes exp(offset - ln(center)) and loses about 300 eps at center 1e-30. Compute exp(offset) / center in f64 and round once to T (spec/grid.yaml formula). Turn on the ignored test `finding_f1_reciprocal_center_extreme_center` in tests/sverif.rs by removing its `#[ignore]`. Files it may change: src/grid.rs, tests/sverif.rs, CHANGELOG.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given center 1.0000000031710769e-30 and offset 10 in f64, when `reciprocal_center` runs, then the result is within 4 eps of 2.2026465724959102e34 (tests/sverif.rs, finding_f1_reciprocal_center_extreme_center).
2. Given f32 inputs where exp(offset)/center overflows f32, when `reciprocal_center` runs, then it returns Overflow (tests/sverif.rs, log_grid_edges_and_errors).
3. Given the gate, when it runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-2-COEFF-LARGE-PHASE
TITLE: Fftlog fix: coefficients accuracy at a large phase
SIZE: m
DEPENDS_ON: none
TEXT: Finding F2 of docs/sverif/report.md. `coefficients` exceeds 128 eps scale when y = 2 pi m / (n dln) is above 100 (mu 3.5, bias -0.25, n 33, dln 0.01, m 8: error 3.6e-14). Either reduce the phase error in src/coefficient.rs (for example reduce the phase of exp(-i y offset) and the gamma phase together) or, if that cannot meet the limit, change the stated limit in spec/coefficients.yaml with the proof and ask the owner. Turn on the ignored test `finding_f2_coefficients_large_phase` in tests/sverif.rs. Files it may change: src/coefficient.rs, spec/coefficients.yaml, tests/sverif.rs. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given mu 3.5, bias -0.25, n 33, dln 0.01 and offset 0.9225136637687683, when `coefficients` runs in f64, then item 8 is within the spec limit of the oracle value 0.22564444480004917 (tests/sverif.rs, finding_f2_coefficients_large_phase).
2. Given the fixtures, when tests/coefficient.rs runs, then it still passes.
3. Given the gate, when it runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-3-WASM-UNCERTAINTY
TITLE: Fftlog fix: wasm exports of the uncertainty functions
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 of docs/sverif/report.md. wasm/js/index.d.ts lacks `fhtU`, `ifhtU`, `sphericalBesselU`, `isphericalBesselU` and `mellinU`. Add them to wasm/ (source, index.js, index.d.ts) over the Rust functions, with a replay in wasm/js/test. Do this only if no open wasm row adds them. Turn on the ignored test `finding_f3_wasm_exports_uncertainty_functions` in tests/sverif.rs. Files it may change: wasm/, tests/sverif.rs. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given wasm/js/index.d.ts, when it is read, then it declares the five `_u` functions (tests/sverif.rs, finding_f3_wasm_exports_uncertainty_functions).
2. Given the wasm replay in wasm/js/test, when it runs, then each new function returns the same bits as the plain transform (spec/uncertainty.yaml range_note).
3. Given the gate, when it runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-4-DOCS-TESTS
TITLE: Fftlog fix: README function list and missing tests
SIZE: m
DEPENDS_ON: none
TEXT: Findings F4 and F5 of docs/sverif/report.md (grade B). Add the function names to README.md. Add tests in tests/sverif.rs for the SKIPPED statements: 30 ln_gamma points, 20 points for the other functions, the NaN, inf and empty-input probes for each function of D3, and a python test that names `mellin_scratch_len` and `fht_u_scratch_len`. Limits: tests only, apart from README.md. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, python/tests/, README.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given README.md, when each public function name of src/lib.rs is searched, then each name is found.
2. Given tests/sverif/generated/fresh_points.tsv, when tests/sverif.rs runs, then it checks at least 30 ln_gamma points and 20 points for each other function.
3. Given a NaN, an inf or an empty `a`, when each function of D3 runs, then it returns the error of its range_note and leaves `out` unchanged (tests/sverif.rs).
4. Given the gate, when it runs, then it exits 0 and its last line is GATE GREEN.
