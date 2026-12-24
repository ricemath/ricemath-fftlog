#!/usr/bin/env bash
# The gate calls this script from the repository root: build the C library, then build and run the COBOL tests.
set -euo pipefail
# The R toolchain on the gate path has its own gcc without gmp.h: cobc must use the system compiler.
PATH=$(printf %s "$PATH" | tr ':' '\n' | grep -v rlang | paste -sd: -)
export PATH
if ! command -v cobc >/dev/null 2>&1; then
  echo "REQUIRED: cobc is not installed; COBOL checks cannot run" >&2
  exit 1
fi
case "$(cobc --version | head -n 1)" in
  *"GnuCOBOL) "[3-9]*) ;;
  *) echo "REQUIRED: cobc must be GnuCOBOL 3 or later" >&2; exit 1 ;;
esac
root="$PWD"
cargo build --offline --locked -j 2 --release --manifest-path capi/Cargo.toml
mkdir -p "$root/target/cobol"
libdir="$root/target/release"
for prog in test/check example/demo; do
  cobc -x -free -I cobol/copy -o "$root/target/cobol/$(basename "$prog")" "cobol/$prog.cob" \
    -L"$libdir" -Q -Wl,--no-as-needed -lricemath_fftlog_capi
done
export LD_LIBRARY_PATH="$libdir${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
RM_FIXTURES="$root/tests/fixtures/values.tsv" "$root/target/cobol/check"
"$root/target/cobol/demo" | tee "$root/target/cobol-example.txt"
