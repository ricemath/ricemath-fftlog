#!/usr/bin/env bash
# Builds the wasm module and stages the files of the npm package in wasm/js.
# Run from anywhere: bash wasm/build-npm.sh
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked --release --target wasm32-unknown-unknown -p ricemath-fftlog-wasm
cp target/wasm32-unknown-unknown/release/ricemath_fftlog_wasm.wasm wasm/js/ricemath_fftlog.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
