#!/usr/bin/env bash
# The gate calls this script from the repository root: build the C library, then build and test the Fortran package.
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.local/rlang/bin:$PATH"
for tool in gfortran fpm; do
  if ! command -v "$tool" >/dev/null 2>&1; then
    echo "REQUIRED: $tool is not installed; Fortran checks cannot run" >&2
    exit 1
  fi
done
root="$PWD"
cargo build --offline --locked -j 2 --release --manifest-path capi/Cargo.toml
cd fortran
export RM_FIXTURES="$root/tests/fixtures/values.tsv"
link="-Wl,--whole-archive $root/target/release/libricemath_fftlog_capi.a -Wl,--no-whole-archive -ldl -lpthread -lm"
fpm test --flag "-Wall -Wextra -std=f2008" --link-flag "$link"
fpm run --example demo --flag "-Wall -Wextra -std=f2008" --link-flag "$link" > "$root/target/fortran-example.txt"
cat "$root/target/fortran-example.txt"
