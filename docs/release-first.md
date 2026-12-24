# First release: the steps of the owner

The files for the first release are in this repository. The owner does each step by hand. No
workflow stores a secret. The version is `0.1.0` and `publish = false` in `Cargo.toml` stays until step 1 of
crates.io is done. Do the steps in this order: crates.io, npm, CPAN, Go.

## crates.io

Tag: `v<version>`, for example `v0.1.0`. Workflow: `.github/workflows/release.yml`.

1. Set the version in `Cargo.toml` and remove `publish = false`. Merge the change.
2. On crates.io, add the crate `ricemath-fftlog` with a trusted publisher: repository
   `ricemath/ricemath-fftlog`, workflow `release.yml`, environment `crates-io`. For a new name, the
   first upload is made by hand with `cargo publish`; then add the trusted publisher.
3. On GitHub, create the environment `crates-io`.
4. Push the tag `v<version>`. The check job tests the crate and checks that the tag equals `v` plus the version.
   The publish job gets a short-lived token and runs `cargo publish --locked`. It does nothing when the
   version is already on crates.io.
5. Check: `curl -s https://index.crates.io/ri/ce/ricemath-fftlog` lists `"vers":"<version>"`, and
   `https://crates.io/crates/ricemath-fftlog` shows the version.

## npm

Tag: `npm-v<version>`. Workflow: `.github/workflows/npm.yml`. Package: `@ricemath/fftlog`.

1. Set `version` in `wasm/js/package.json`. Merge the change.
2. On npmjs.com, add a trusted publisher for the package: repository `ricemath/ricemath-fftlog`,
   workflow `npm.yml`, environment `npm`. On GitHub, create the environment `npm`.
3. Start the workflow by hand (workflow_dispatch). It is a dry run: it builds, runs `wasm/tests/package.mjs` and runs `npm publish --dry-run`.
4. Push the tag `npm-v<version>`. The publish job runs `npm publish --provenance --access public`.
5. Check: `npm view @ricemath/fftlog version` prints the version, and the package page shows the provenance badge.

## CPAN

Tag: `perl-v<version>`. Workflow: `.github/workflows/cpan.yml`. Distribution: `Math-RiceMath-Fftlog`.

1. Set `$VERSION` in `perl/lib/Math/RiceMath/Fftlog.pm`. Merge the change.
2. Push the tag `perl-v<version>`, or start the workflow by hand. It builds and tests the distribution and keeps
   the tarball as the artifact `perl-dist`. PAUSE has no trusted publishing, so the workflow does not upload.
3. Download the artifact and upload the tarball with your PAUSE account: `cpan-upload Math-RiceMath-Fftlog-<version>.tar.gz`.
4. Check: `https://metacpan.org/release/Math-RiceMath-Fftlog` shows the version.

## Go

Tag: `go/v<version>` (the module is in the folder `go/`). Module path: `ricemath.com/fftlog`.

1. Serve the import path `ricemath.com/fftlog` with a `go-import` meta tag that points to the repository, and
   keep `go/LICENSE-MIT`, `go/LICENSE-APACHE` and `go/NOTICE` equal to the files of the root.
2. Push the tag `go/v<version>`.
3. Check: `GOPROXY=https://proxy.golang.org go list -m ricemath.com/fftlog@v<version>` prints the module, and
   `https://pkg.go.dev/ricemath.com/fftlog` shows the licence and the package.
