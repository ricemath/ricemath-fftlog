#!/usr/bin/env bash
# The gate calls this script from the repository root.
set -euo pipefail
for tool in javac java javadoc gcc; do
  if ! command -v "$tool" >/dev/null 2>&1; then
    echo "REQUIRED: $tool is not installed; Java checks cannot run" >&2
    exit 1
  fi
done
cargo build --offline --locked -j 2 --release --manifest-path capi/Cargo.toml
mkdir -p target/java target/java-doc
javac --release 22 -Xlint:all -Werror -d target/java $(find java/src -name '*.java' | sort)
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -I capi/include java/src/test/c/oracle.c \
  target/release/libricemath_fftlog_capi.a -ldl -lpthread -lm -o target/java-c-oracle
target/java-c-oracle > target/java-c-oracle.txt
case "$(uname -s)" in
  Darwin) native_file=libricemath_fftlog_capi.dylib ;;
  MINGW*|MSYS*|CYGWIN*) native_file=ricemath_fftlog_capi.dll ;;
  *) native_file=libricemath_fftlog_capi.so ;;
esac
for program in Examples Replay FloatReplay CReplay; do
  java -XX:-UsePerfData --enable-native-access=ALL-UNNAMED \
    "-Dricemath.fftlog.lib=$PWD/target/release/$native_file" \
    -cp target/java "com.ricemath.fftlog.$program" target/java-c-oracle.txt
done
java -XX:-UsePerfData -cp target/java com.ricemath.fftlog.LoaderTest "$PWD/target/release/$native_file"
java -XX:-UsePerfData -cp target/java com.ricemath.fftlog.PageExample "$PWD/target/release/$native_file"
javadoc -quiet --release 22 -Xdoclint:all -Werror -d target/java-doc java/src/main/java/com/ricemath/fftlog/*.java
# Jar check: classes plus native/<os>-<arch>/<file>, replay with no property and no library path.
case "$(uname -s)" in
  Darwin) os_name=macos ;;
  MINGW*|MSYS*|CYGWIN*) os_name=windows ;;
  *) os_name=linux ;;
esac
case "$(uname -m)" in
  arm64|aarch64) arch_name=aarch64 ;;
  *) arch_name=x86_64 ;;
esac
rm -rf target/java-jar
mkdir -p "target/java-jar/native/$os_name-$arch_name"
cp "target/release/$native_file" "target/java-jar/native/$os_name-$arch_name/"
jar --create --file target/ricemath-fftlog-test.jar -C target/java com -C target/java-jar native
env -u RICEMATH_FFTLOG_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH \
  java -XX:-UsePerfData --enable-native-access=ALL-UNNAMED \
  -cp target/ricemath-fftlog-test.jar com.ricemath.fftlog.Replay target/java-c-oracle.txt
