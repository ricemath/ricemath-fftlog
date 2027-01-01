#!/usr/bin/env bash
# Run the native checks with a fresh compiler store outside the source tree.
set -euo pipefail
command -v blood >/dev/null || { echo 'MISSING TOOL: blood' >&2; exit 1; }
BLOOD_SOURCE=$(cd "$(dirname "$0")" && pwd)
BLOOD_WORK=$(python3 -I - "$BLOOD_SOURCE" <<'PY'
import shutil
import sys
import tempfile
from pathlib import Path

source = Path(sys.argv[1])
work = Path(tempfile.mkdtemp(prefix="fftlog-blood-")) / "blood"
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
  nice -n 10 blood lint
  BLOOD_RESULT=$(nice -n 10 blood test --engine native)
  printf '%s\n' "$BLOOD_RESULT"
  if ! printf '%s\n' "$BLOOD_RESULT" | grep -Eq 'executed=[1-9][0-9]* passed=[1-9][0-9]* failed=0 skipped=0 refused=0$'; then
    echo 'ERROR: Blood tests did not all execute and pass' >&2
    exit 1
  fi
  nice -n 10 blood build check.main -o "$BLOOD_WORK/check-main"
  "$BLOOD_WORK/check-main"
)
