#!/usr/bin/env bash
# Run native checks and replay in a fresh compiler store.
set -euo pipefail
# The same required-tool function is used by tools/gate.sh.
case ${BASH_SOURCE[0]} in
  */*) BLOOD_SOURCE=${BASH_SOURCE[0]%/*} ;;
  *) BLOOD_SOURCE=. ;;
esac
# shellcheck source=tools/gate_tools.sh
. "$BLOOD_SOURCE/../tools/gate_tools.sh"
have() { gate_require_tools "$1" || exit 1; }
have blood
command -v node >/dev/null || { echo 'MISSING TOOL: node' >&2; exit 1; }
BLOOD_SOURCE=$(cd "$(dirname "$0")" && pwd)
cd "$BLOOD_SOURCE/.."
BLOOD_EXPECTED=$(node blood/validate.mjs "$PWD")
BLOOD_OUTPUT="$PWD/target/blood"
BLOOD_WORK=$(python3 -I - "$BLOOD_SOURCE" "$BLOOD_OUTPUT" <<'PY'
import shutil
import sys
from pathlib import Path

source, output = map(Path, sys.argv[1:])
# A second run must have no old table, result, executable or compiler store.
if output.exists():
    shutil.rmtree(output)
output.mkdir(parents=True)
work = output / "work"
shutil.copytree(source, work, ignore=shutil.ignore_patterns(".blood"))
print(work)
PY
)
# No foreign code, and every public name of src/ is in the package or on the page.
python3 -I tools/check_blood.py foreign
python3 -I tools/check_blood.py names
python3 -I tools/check_blood.py page target/blood
cargo run --offline --locked --quiet --example blood_table > target/blood/table.tsv
# The trigonometric table: two runs must be identical. The Blood tests read it as text.
cargo run --offline --locked --quiet --example blood_table trig > target/blood/trig.tsv
cargo run --offline --locked --quiet --example blood_table trig | cmp - target/blood/trig.tsv
# The inverse tangent, hypotenuse and logarithm table: two runs must be identical.
cargo run --offline --locked --quiet --example blood_table atanlog > target/blood/atanlog.tsv
cargo run --offline --locked --quiet --example blood_table atanlog | cmp - target/blood/atanlog.tsv
# The exponential table: two runs must be identical.
cargo run --offline --locked --quiet --example blood_table exp > target/blood/exp.tsv
cargo run --offline --locked --quiet --example blood_table exp | cmp - target/blood/exp.tsv
cargo run --offline --locked --quiet --example blood_table bessel > target/blood/bessel.tsv
cargo run --offline --locked --quiet --example blood_table bessel | cmp - target/blood/bessel.tsv
cargo run --offline --locked --quiet --example blood_table remaining > target/blood/remaining.tsv
cargo run --offline --locked --quiet --example blood_table remaining | cmp - target/blood/remaining.tsv
(
  cd "$BLOOD_WORK"
  ulimit -v 8388608
  export BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 BLOOD_TRIG_TABLE="$BLOOD_OUTPUT/trig.tsv" BLOOD_ATANLOG_TABLE="$BLOOD_OUTPUT/atanlog.tsv" BLOOD_EXP_TABLE="$BLOOD_OUTPUT/exp.tsv" BLOOD_BESSEL_TABLE="$BLOOD_OUTPUT/bessel.tsv" BLOOD_REMAINING_TABLE="$BLOOD_OUTPUT/remaining.tsv"
  nice -n 10 blood --version
  nice -n 10 blood check
  BLOOD_RESULT=$(nice -n 10 blood test --engine native)
  printf '%s\n' "$BLOOD_RESULT"
  printf '%s\n' "$BLOOD_RESULT" | node "$BLOOD_SOURCE/validate.mjs" --summary "$BLOOD_EXPECTED"
  nice -n 10 blood lint
  nice -n 10 blood build check.main -o "$BLOOD_OUTPUT/check-main"
  "$BLOOD_OUTPUT/check-main" "$BLOOD_OUTPUT/table.tsv"
  # The example of the page: build it, run it and compare its output with the page.
  nice -n 10 blood build example.main -o "$BLOOD_OUTPUT/example-main"
  "$BLOOD_OUTPUT/example-main" > "$BLOOD_OUTPUT/page-actual.txt"
  if ! diff -u "$BLOOD_OUTPUT/page-expected.txt" "$BLOOD_OUTPUT/page-actual.txt"; then
    echo "FAILED: the output of blood/example differs from blood/README.md" >&2
    exit 1
  fi
)
node blood/replay_tests.mjs "$BLOOD_OUTPUT/check-main" "$BLOOD_OUTPUT/table.tsv" "$BLOOD_OUTPUT"
node --test blood/gate_tests.mjs
node --test blood/bessel_tests.mjs
node --test blood/remaining_math_tests.mjs
