Status: draft for the owner. Not posted.

## Before a post, the owner checks:

- The repository is public.
- The tag or commit of the install line exists (`git tag -l` currently shows no Blood tag).
- The rules of the venue were read again on the day of the post.
- The Blood version of the text (`0.0.25`) is still the tested one.

## Venues

This run is offline, so web pages could not be read. Only `blood guide packages` and this repository were read in this run.

- **Blood first-party package list (`blood guide packages`)**
  - Link: none (built-in CLI documentation, `blood guide packages` in Blood `0.0.25`).
  - What it is: the list of first-party packages distributed with Blood itself (`source: .Blood`).
  - Who may post: Blood project maintainers (external packages are not listed here; `blood/README.md` notes that Blood has no central package registry and packages are added via `blood pkg add` with a Git URL).
  - Posting rules: not applicable / `not read in this run` (no external submission process documented in `blood guide packages`).
  - Account necessary: not applicable.
  - Form wanted: not applicable.
  - Date read: 2027-01-02.

- **Blood GitHub repository (README, contributing rules, discussions, chat/forum links)**
  - Link: `https://github.com/anomalyco/blood` (`not read in this run`).
  - What it is: main repository for the Blood language (`not read in this run`).
  - Who may post: `not read in this run`.
  - Posting rules: `not read in this run` (rules page `not read in this run`).
  - Account necessary: `not read in this run`.
  - Form wanted: `not read in this run`.
  - Date read: `not read in this run`.

## Texts

### Short text (at most 280 characters)

`ricemath_fftlog` 0.1.0: native Blood 0.0.25 FFTLog port (`caps: []`, no C). 45 functions, bit-identical to Rust. MIT/Apache-2.0. Pre-alpha Blood, no release: `blood pkg add https://github.com/ricemath/ricemath-fftlog --rev TAG-OR-COMMIT --path blood/fftlog`

### One-paragraph text

`ricemath_fftlog` (version 0.1.0) is a native Blood package for the FFTLog method, which transforms function values on a logarithmic grid to a partner grid. It has `caps: []`, uses no C or Rust library, and exposes 45 public functions (including `ln_gamma`, `coefficients`, `low_ringing_offset`, `log_grid`, `reciprocal_center`, `mellin`, `inverse_mellin`, `mellin_u`, `amplitude_phase_std`, batch forms, and `_f32` variants). Functions not in this language are `fht`, `ifht`, `fht_u`, `ifht_u`, `spherical_bessel`, `ispherical_bessel`, `spherical_bessel_u`, `ispherical_bessel_u`, `hankel_ogata`, `hankel_ogata_f32`, `low_ringing_offset_ratio`, `ln_gamma_ratio`, `reciprocal_center_ratio`, other `_ratio`/`_i64`/`_u`/`_propagate` forms except `mellin_u`, `ln_gamma_u`, `reciprocal_center_u`, `y0`, `y1`, and `yn`. In repository tests on Blood 0.0.25, all 1459 compared lines match the Rust library bit-for-bit. Blood is pre-alpha and this package is young (no release yet). Licensed under MIT or Apache-2.0. Add it with `blood pkg add https://github.com/ricemath/ricemath-fftlog --rev TAG-OR-COMMIT --path blood/fftlog` and report faults at `https://github.com/ricemath/ricemath-fftlog`.

### Long text

**Title:** `ricemath_fftlog`: a native Blood 0.0.25 port of FFTLog

`ricemath_fftlog` (version 0.1.0) is a native Blood package that turns function values on a logarithmic grid into values on a partner grid using the FFTLog method. It declares `caps: []` and is written in Blood only, with no C library and no Rust library.

The package defines 45 public functions. These cover the complex log-gamma function (`ln_gamma`), transform coefficients (`coefficients`), low-ringing offset (`low_ringing_offset`), logarithmic grids (`log_grid`, `reciprocal_center`), the Mellin transform and its inverse (`mellin`, `inverse_mellin`), uncertainty propagation for Mellin (`mellin_u`, `amplitude_phase_std`), batch functions (`ln_gamma_batch`, `reciprocal_center_batch`, `low_ringing_offset_batch`), and `_f32` forms.

Some functions from the Rust library are not in this language: `fht`, `ifht`, `fht_u`, `ifht_u`, `spherical_bessel`, `ispherical_bessel`, `spherical_bessel_u`, `ispherical_bessel_u`, `hankel_ogata`, `hankel_ogata_f32`, `low_ringing_offset_ratio`, `ln_gamma_ratio`, `reciprocal_center_ratio`, every `_ratio`, `_i64`, `_u`, and `_propagate` form except `mellin_u`, `ln_gamma_u`, `reciprocal_center_u`, and `y0`, `y1`, `yn`.

This package is tested with Blood 0.0.25 only. In the repository tests, 98 Blood unit and native tests pass, and 1459 comparison lines match the Rust library bit-for-bit. On Linux x86_64 with Blood 0.0.25, `mellin` on a 16-point input is 11 % to 29 % faster with 92 % fewer library allocations than the baseline, and Bluestein FFT (`bench_fft_transform_bluestein`) is 11 % to 53 % faster.

Blood itself is pre-alpha and this package is young, with no release yet. It is licensed under MIT or Apache-2.0, at your option. Add it with:

```text
blood pkg add https://github.com/ricemath/ricemath-fftlog --rev TAG-OR-COMMIT --path blood/fftlog
```

Please report any faults in the repository at `https://github.com/ricemath/ricemath-fftlog`.

## Proof of statements and numbers

- Package name `ricemath_fftlog`, version `0.1.0`, `caps: []`: `blood/fftlog/package.blood`
- Native Blood only, no C or Rust library, Blood 0.0.25, pre-alpha, no release yet, install command, fault/repo URL, MIT or Apache-2.0 licence, `Not in this language` list: `blood/README.md`
- 45 public functions, 98 Blood unit and native tests passing, 1459 bit-identical comparison lines, `mellin` 11 % to 29 % faster with 92 % fewer library allocations on Linux x86_64 with Blood 0.0.25, `bench_fft_transform_bluestein` 11 % to 53 % faster: `blood/PERFORMANCE.md`
- No Blood tag exists yet: `git tag -l` (only `py-v0.1.0`)
