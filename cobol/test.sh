#!/usr/bin/env bash
# The gate calls this script from the repository root: build the C library, then build and run the COBOL tests.
set -euo pipefail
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
lib="$root/target/release/libricemath_fftlog_capi.a"
for prog in test/check example/demo; do
  cobc -x -free -fstatic-call -I cobol/copy -o "$root/target/cobol/$(basename "$prog")" "cobol/$prog.cob" \
    "$lib" -ldl -lpthread -lm
done
RM_FIXTURES="$root/tests/fixtures/values.tsv" "$root/target/cobol/check"
"$root/target/cobol/demo" | tee "$root/target/cobol-example.txt"
