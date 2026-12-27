#!/usr/bin/env bash
# Kotlin package gate: tools/gate.sh runs this script at its end. It works alone in a new clone.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
for tool in javac java gcc cargo; do
  if ! command -v "$tool" >/dev/null 2>&1; then
    echo "FAILED: Kotlin: $tool is not installed" >&2
    exit 1
  fi
done
kotlinc_real="$(readlink -f "$(command -v kotlinc)")"
stdlib="$(dirname "$kotlinc_real")/../lib/kotlin-stdlib.jar"
if [ ! -f "$stdlib" ]; then
  echo "FAILED: Kotlin: kotlin-stdlib.jar is not in $(dirname "$kotlinc_real")/../lib" >&2
  exit 1
fi
stdlib="$(cd "$(dirname "$stdlib")" && pwd)/kotlin-stdlib.jar"

cargo build --release --offline --locked -p ricemath-fftlog-capi
case "$(uname -s)" in
  Darwin) native_file=libricemath_fftlog_capi.dylib ;;
  MINGW*|MSYS*|CYGWIN*) native_file=ricemath_fftlog_capi.dll ;;
  *) native_file=libricemath_fftlog_capi.so ;;
esac
native="$PWD/target/release/$native_file"

out=target/kotlin
rm -rf "$out"
mkdir -p "$out/java" "$out/classes" "$out/tests"

# The replay data: the same command as the Java step, with its output in target/kotlin/.
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -I capi/include java/src/test/c/oracle.c \
  target/release/libricemath_fftlog_capi.a -ldl -lpthread -lm -o "$out/c-oracle"
"$out/c-oracle" > "$out/c-oracle.txt"

javac --release 22 -d "$out/java" $(find java/src/main -name '*.java' | sort)
kotlinc -Werror -jvm-target 22 -cp "$out/java" -d "$out/classes" $(find kotlin/src/main -name '*.kt' | sort)
kotlinc -Werror -jvm-target 22 -cp "$out/java:$out/classes" -d "$out/tests" $(find kotlin/src/test -name '*.kt' | sort)

classpath="$PWD/$out/java:$PWD/$out/classes:$stdlib"
for name in coverage replay errors page; do
  java -XX:-UsePerfData --enable-native-access=ALL-UNNAMED \
    "-Dricemath.fftlog.lib=$native" \
    "-Dricemath.kotlin.oracle=$PWD/$out/c-oracle.txt" \
    "-Dricemath.kotlin.kotlinc=$(command -v kotlinc)" \
    "-Dricemath.kotlin.classpath=$classpath" \
    -cp "$PWD/$out/tests:$classpath" TestMainKt "$name"
done
echo "KOTLIN GATE GREEN"
