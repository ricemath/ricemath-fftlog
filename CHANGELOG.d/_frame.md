# Changelog

## Unreleased
<!-- parts -->
- Verified a `no_std` consumer with a local path dependency and `default-features = false` using `cargo check --offline --target thumbv7em-none-eabihf`.
- Pages for Kotlin, PHP, Swift and Visual Basic (each "in preparation"), with the Languages line, a self-test in `tools/check_pages.py` and one gate step for each language.
- The shared C library names itself (its SONAME on Linux, its install name on macOS), not a folder of the build machine, so a program linked with it starts on another computer. The release workflow checks the name and runs the library from a folder with no build folder.
- `NOTICE` has the licence texts of the crates that the compiled packages contain (libm, MIT). `tools/third_party_notices.py --check` runs in the gate. The wheel, the npm package and the C archive carry `NOTICE`, `LICENSE-MIT` and `LICENSE-APACHE`; the Python copies are not tracked by git.
- `coefficients` and `low_ringing_offset` compute the gamma logarithm with a second part (an internal two-part function in `src/gamma.rs`), form `y = 2 pi m / (n dln)` with a second part and reduce the full phase by a multiple of 2 pi before the sine and cosine. The finding F2 case (`finding_f2_coefficients_large_phase`) now meets the limit of 128 eps scale. `ln_gamma` is unchanged.
- `reciprocal_center` computes `exp(offset) / center` in f64 and rounds once to `T`. It was `exp(offset - ln(center))`, which lost about 300 eps at center 1e-30 (SVERIF F1). The ignored test `finding_f1_reciprocal_center_extreme_center` now runs.
- Each user page has the mark, the language line, the footer and release notes. `tools/check_pages.py` checks them in the gate, `docs/pages/under-construction.md` lists the languages without a folder, and `go/README.md` is the page of the Go package. The README has Install, Quick start, Functions and Release notes. No result changes.
- The Windows job compiles `capi/tests/smoke.c` with the Microsoft compiler: under `_WIN32` the smoke program starts and joins its four threads with CreateThread and WaitForSingleObject from windows.h, and it uses pthread on all other systems. The emulated job reads the binfmt version from both standard output and standard error (`2>&1`) and prints the whole text when no version is found. `tests/binfmt_version.rs` runs that step with a `docker` stand-in that writes to standard error (it passes), with one that writes nothing (it fails) and with version 7 (it fails).

- The Alpine job of `platform-tests.yml` finds the `.crate` file with star expansion on (`set +f` before the search; `set -f` only around the split of `EXTRA_ARGS`), so it no longer ends with "expected exactly one .crate file". The emulated job registers all emulators with `tonistiigi/binfmt --install all` before the tests and, for s390x and powerpc64le, fails unless the binfmt version has major number 8 or later. `tests/platform_workflow.rs` runs the finder with sh on zero, one and two `.crate` files and checks the step order. The file is left out of the package. The other steps of the workflow already had the right form and are unchanged.
- The gate and the platform run (`platform-tests.yml`, called by `release-ci.yml`) test the crate package as a user gets it: `cargo package`, unpack, `cargo test` with no python3, node or git. `Cargo.toml` `include` leaves out the repository tests (`bibliography`, `c_release_workflow`, `maven_workflow`, `nuget_workflow`, `pypi_workflow`, `release_files`, `validation_report_coverage`); they still run in the gate.
- The WebAssembly check compares bits, with no tolerance. The gate writes the native Rust results of each reference row and entry point to `target/wasm/native_results.tsv` (the example `fixture_results`), and `wasm/js/test/replay.mjs` makes the same calls through the `.wasm` file and compares the 16 hex digits of each result (a NaN is compared as "NaN"). It fails when a row is missing or extra, or when a row differs by one bit. The existing comparison with the reference values stays. The gate now fails, and no longer skips, when node or the `wasm32-unknown-unknown` target is missing. Proof of the one-bit failure: one native result of `fht:129` was changed by one bit in a copy, and the replay failed with `fht:129 differs in bits`. No result changed.
- Stop tracking the Fortran module file `fortran/ricemath_fftlog_c.mod`: fpm makes it in the build and it stays ignored (`/fortran/**/*.mod`, `/fortran/build/`). The gate's first check fails when git tracks a Fortran module file or a compiled file (`.so`, `.dylib`, `.dll`, `.o`, `.a`, `.mex*`, `.pyd`, `.ali`).
- The gate's Ada gnatcheck step now prints each finding (file, line, column and rule) from gnatcheck.out when it fails, and removes an old gnatcheck.out before it runs.
- Add the bibliography register (`docs/bibliography/`, `docs/methods/`, `docs/missing-citations.txt`) for the public functions, `tools/bibliography.py` with its check in the gate, and a `# References` part in each rustdoc. No result changes.
- Add `tools/check_language_functions.py` and `docs/language-coverage.md`: the gate fails when a language folder lacks a function of the C header.
- Add `spec/*.yaml`, one spec file for the public functions of each module, `tools/check_specs.py`, the example `validation_report` and `docs/validation-report.json`. The gate checks the specs and makes the report again.
- Own copy of the build workflows: wheels.yml and release-ci.yml call platform-wheels.yml and platform-tests.yml of this repository.
- Add COBOL bindings (GnuCOBOL, `cobol/`) over the C library, with copybooks, replay tests and a user page.
- Add the first release files: the workflows release.yml, npm.yml and cpan.yml (a tag publishes, a manual
  start is a dry run), the licence files and the changelog in go/, the Go module path
  ricemath.com/fftlog, and docs/release-first.md.

- Add C# bindings (`RiceMath.Fftlog`, `net10.0`) over the C library, with replay tests and a user page.

- Faster radix-two transforms: the sine and cosine values are computed once per block of
  up to 64 and not for every butterfly. The results are the same bits. 1,024 points run about
  2.2 times faster.

- Add a Java jar with the C library for each platform under `native/<os>-<arch>/`, a `pom.xml`
  for Maven Central and the `maven.yml` workflow. A `v*` tag publishes it.

- Add prebuilt C library archives for Linux, macOS and Windows (x86_64 and aarch64).
  A `v*` or `c-v*` tag publishes them with a `SHA256SUMS` file.

- Add Java 22 bindings over the C library. Include both precisions, uncertainty
  methods, Ogata callbacks, C error details, fixture replay and a user page.

- Put the Python package beside the library folder used by the wheel workflow.
  Load the bundled library first. Test wheel contents and an isolated call offline.

- Expose spherical Bessel, Mellin, inverse Mellin and Ogata transforms in C,
  JavaScript and Python. Add scratch size and amplitude/phase uncertainty helpers.
- Add C `_u` exports in both precisions. Add optional Python `std_dev` and
  JavaScript `stdDev`. Test exact variance sums, value bits and input errors.
- Add language examples with sample uncertainties and document their units.

- Add the Python package `pyrmathfftlog` in `python/`: ctypes over the C library,
  typed functions, `FftlogError` with kind, name and reason, and tests that replay the fixtures.

- Add the C library in `capi/`, a generated header, and C99 tests.
  Cover both precisions, fixture bits, errors, and concurrent calls.

- Add `log_grid` and `reciprocal_center` for both float types.

- Add `fht_scratch_len`, `fht`, and `ifht` for both float types.
  Use radix two and Bluestein transforms with caller-owned scratch.

- Add `coefficients` and `low_ringing_offset`. Both support f32 and f64.

- Seed: `ln_gamma`, type `Complex`, the error type, the fixtures and the gate.

## 0.1.0 - 2026-12-24

- Add Java 22 bindings over the C library. Include both precisions, uncertainty
  methods, Ogata callbacks, C error details, fixture replay and a user page.

- Add `spherical_bessel`, `ispherical_bessel`, `mellin`, `inverse_mellin`, `hankel_ogata` (integer order).
- Add `fht_u`, `ifht_u`, `spherical_bessel_u`, `ispherical_bessel_u`, `mellin_u` and `amplitude_phase_std`.
- Add `docs/spectral-methods.md` with the measured error of the two methods.
