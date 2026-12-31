#!/usr/bin/env bash
# Run each task guide in both languages and compare its printed result with the page.
set -euo pipefail
cd "$(dirname "$0")/.."
guide_dir=${1:-docs/guide}
guide_tmp=$(mktemp -d)
cargo build --offline --locked -j 2 --release -p ricemath-fftlog-capi
python3 -I tools/check_examples.py --guides "$guide_tmp" "$guide_dir"
export PYTHONPATH="$PWD/python${PYTHONPATH:+:$PYTHONPATH}"
for source in "$guide_tmp"/*.rs; do
  guide=${source%.rs}
  cargo run --offline -j 2 --quiet --manifest-path "$guide_tmp/Cargo.toml" \
    --bin "$(basename "$guide")" > "$guide.rust.actual"
  diff -u "$guide.expected" "$guide.rust.actual"
  python3 "$guide.py" > "$guide.python.actual"
  diff -u "$guide.expected" "$guide.python.actual"
done
printf 'guide examples: Rust and Python results match\n'
