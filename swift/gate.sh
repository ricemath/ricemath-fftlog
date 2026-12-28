#!/usr/bin/env bash
# Swift package gate: tools/gate.sh runs this script at its end. It works alone in a new clone.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
for tool in gcc cargo python3; do
  if ! command -v "$tool" >/dev/null 2>&1; then
    echo "FAILED: Swift: $tool is not installed" >&2
    exit 1
  fi
done

cargo build --release --offline --locked -p ricemath-fftlog-capi
lib="$PWD/target/release"
test -f "$lib/libricemath_fftlog_capi.so" || { echo "FAILED: Swift: $lib/libricemath_fftlog_capi.so is missing" >&2; exit 1; }

out="$PWD/target/swift"
mkdir -p "$out"
# The replay data: the same command as the Java step, with its output in target/swift/.
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -I capi/include java/src/test/c/oracle.c \
  target/release/libricemath_fftlog_capi.a -ldl -lpthread -lm -o "$out/c-oracle"
"$out/c-oracle" > "$out/c-oracle.txt"

flags=(--package-path swift --scratch-path "$out" -Xswiftc -warnings-as-errors
  -Xlinker -L -Xlinker "$lib" -Xlinker -rpath -Xlinker "$lib")
log="$out/test.log"
RICEMATH_SWIFT_ORACLE="$out/c-oracle.txt" swift test "${flags[@]}" 2>&1 | tee "$log"
count="$(sed -n 's/.*Executed \([0-9][0-9]*\) tests\?, with 0 failures.*/\1/p' "$log" | tail -1)"
if [ -z "$count" ] || [ "$count" -lt 1 ]; then
  echo "FAILED: Swift: no executed XCTest test" >&2
  exit 1
fi
if grep -q "skipped" "$log"; then
  echo "FAILED: Swift: a test was skipped" >&2
  exit 1
fi

# The example of the page: same text as the example program, and its output as on the page.
swift build "${flags[@]}" --product RiceMathFftlogExample
python3 -I - "$out" <<'PY'
import pathlib, re, subprocess, sys
out = pathlib.Path(sys.argv[1])
page = pathlib.Path("swift/README.md").read_text(encoding="utf-8")
code = re.search(r"## Example\n.*?```swift\n(.*?)```", page, re.S)
want = re.search(r"\nOutput:\n\n```text\n(.*?)```", page, re.S)
if not code or not want:
    sys.exit("FAILED: Swift: the page has no example or no output")
source = pathlib.Path("swift/Sources/RiceMathFftlogExample/main.swift").read_text(encoding="utf-8")
if code.group(1) != source:
    sys.exit("FAILED: Swift: the example of the page is not the example program")
got = subprocess.run([str(out / "debug" / "RiceMathFftlogExample")], capture_output=True, text=True, check=True).stdout
if got != want.group(1):
    sys.exit("FAILED: Swift: the output of the example differs from the page:\n" + got)
print("Swift example: output as on the page")
PY
echo "SWIFT GATE GREEN: $count tests"
