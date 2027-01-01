#!/usr/bin/env bash
# Run native checks and replay in a fresh compiler store.
set -euo pipefail
command -v blood >/dev/null || { echo 'MISSING TOOL: blood' >&2; exit 1; }
command -v node >/dev/null || { echo 'MISSING TOOL: node' >&2; exit 1; }
BLOOD_SOURCE=$(cd "$(dirname "$0")" && pwd)
cd "$BLOOD_SOURCE/.."
mkdir -p target/blood
cargo run --offline --locked --quiet --example blood_table > target/blood/table.tsv
BLOOD_OUTPUT="$PWD/target/blood"
BLOOD_WORK=$(python3 -I - "$BLOOD_SOURCE" "$BLOOD_OUTPUT" <<'PY'
import shutil
import sys
import tempfile
from pathlib import Path

source, output = map(Path, sys.argv[1:])
# Move an earlier run aside, so work always starts without a .blood store.
work = output / "work"
if work.exists():
    previous = Path(tempfile.mkdtemp(prefix="blood-previous-", dir=output))
    work.rename(previous / "work")
shutil.copytree(source, work, ignore=shutil.ignore_patterns(".blood"))
print(work)
PY
)
(
  cd "$BLOOD_WORK"
  ulimit -v 8388608
  export BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1
  nice -n 10 blood --version
  nice -n 10 blood check
  BLOOD_RESULT=$(nice -n 10 blood test --engine native)
  printf '%s\n' "$BLOOD_RESULT"
  if ! printf '%s\n' "$BLOOD_RESULT" | grep -Eq 'executed=[1-9][0-9]* passed=[1-9][0-9]* failed=0 skipped=0 refused=0$'; then
    echo 'ERROR: Blood tests did not all execute and pass' >&2
    exit 1
  fi
  nice -n 10 blood lint
  nice -n 10 blood build check.main -o "$BLOOD_OUTPUT/check-main"
  "$BLOOD_OUTPUT/check-main" "$BLOOD_OUTPUT/table.tsv"
)
node blood/replay_tests.mjs "$BLOOD_OUTPUT/check-main" "$BLOOD_OUTPUT/table.tsv" "$BLOOD_OUTPUT"
