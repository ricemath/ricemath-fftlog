#!/usr/bin/env bash
# Run each task guide in both languages and compare its printed result with the page.
set -euo pipefail
cd "$(dirname "$0")/.."
guide_dir=${1:-docs/guide}
guide_tmp=$(mktemp -d)
cargo build --offline --locked -j 2 --lib
cargo build --offline --locked -j 2 --release -p ricemath-fftlog-capi
python3 -I tools/check_examples.py --guides "$guide_tmp" "$guide_dir"
guide_target=${CARGO_TARGET_DIR:-target}
export PYTHONPATH="$PWD/python${PYTHONPATH:+:$PYTHONPATH}"
for source in "$guide_tmp"/*.rs; do
  guide=${source%.rs}
  rustc --edition=2024 -L "dependency=$guide_target/debug/deps" \
    --extern "ricemath_fftlog=$guide_target/debug/libricemath_fftlog.rlib" \
    "$source" -o "$guide"
  "$guide" > "$guide.rust.actual"
  diff -u "$guide.expected" "$guide.rust.actual"
  python3 "$guide.py" > "$guide.python.actual"
  diff -u "$guide.expected" "$guide.python.actual"
done
printf 'guide examples: Rust and Python results match\n'
