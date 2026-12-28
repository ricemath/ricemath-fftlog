#!/usr/bin/env bash
# The PHP package gate. tools/gate.sh calls it. It works alone in a new clone.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
if ! php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);'; then
  echo "FAILED: PHP is older than 8.2: $(php -r 'echo PHP_VERSION;')" >&2
  exit 1
fi
if ! php -r 'exit(extension_loaded("ffi") ? 0 : 1);'; then
  echo "FAILED: the PHP extension ffi is not loaded" >&2
  exit 1
fi
for tool in cargo gcc python3; do
  if ! command -v "$tool" >/dev/null 2>&1; then
    echo "FAILED: $tool is not installed; the PHP checks cannot run" >&2
    exit 1
  fi
done

python3 -I tools/gen_php.py --check
cargo build --release --offline --locked -p ricemath-fftlog-capi
case "$(uname -s)" in
  Darwin) native_file=libricemath_fftlog_capi.dylib ;;
  MINGW*|MSYS*|CYGWIN*) native_file=ricemath_fftlog_capi.dll ;;
  *) native_file=libricemath_fftlog_capi.so ;;
esac
library="$PWD/target/release/$native_file"

# The replay data: the same command as the Java step (java/test.sh), with its output in target/php/.
mkdir -p target/php
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -I capi/include java/src/test/c/oracle.c \
  target/release/libricemath_fftlog_capi.a -ldl -lpthread -lm -o target/php/c-oracle
target/php/c-oracle > target/php/c-oracle.txt

for file in php/src/*.php php/tests/*.php; do
  php -l "$file" >/dev/null
done

export RICEMATH_FFTLOG_LIB="$library"
run() { php -d ffi.enable=1 -d error_reporting=E_ALL "$@"; }
run php/tests/coverage.php
run php/tests/replay.php target/php/c-oracle.txt
run php/tests/errors.php
run php/tests/loader.php
run php/tests/page.php
echo "PHP package tests: ok"
