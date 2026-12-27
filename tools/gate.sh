#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$HOME/.local/rlang/bin:$PATH"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

step "no compiled file or Fortran module file is tracked by git (build output stays ignored)"
BUILD_OUT=$(git ls-files | grep -E '^fortran/.*\.(mod|smod)$|\.(so|dylib|dll|o|a|mex|mexa64|mexw64|pyd|ali)$' || true)
if [ -n "$BUILD_OUT" ]; then
  echo "FAILED: git tracks build output (remove it with git rm, and see .gitignore):" >&2
  echo "$BUILD_OUT" >&2
  exit 1
fi

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "spec files cover every public function (standard-library check)"
python3 -I tools/check_specs.py

step "user page check: self-test (standard-library check)"
python3 -I tools/check_pages.py --self-test

step "user pages: mark, language line, footer and release notes (standard-library check)"
python3 -I tools/check_pages.py

step "bibliography register: every public function has its entry and method section"
python3 -I tools/bibliography.py --check

step "third-party notices: NOTICE has the licence texts of the compiled crates"
python3 -I tools/third_party_notices.py --check

step "each language folder has each function of the C header (standard-library check)"
python3 -I tools/check_language_functions.py
python3 -I tools/check_language_functions.py --self-test

step "C header and documented example source"
python3 -I tools/gen_capi.py --check

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "minimum Rust version: cargo check --workspace --lib"
MSRV=$(sed -n 's/^rust-version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
MSRV_TOOLCHAIN="${MSRV}.0"
if rustup run "$MSRV_TOOLCHAIN" rustc --version >/dev/null 2>&1; then
  RUSTUP_TOOLCHAIN="$MSRV_TOOLCHAIN" CARGO_TARGET_DIR=target/msrv cargo check --offline --locked --release --workspace --lib
elif [ "${CI:-}" = "true" ]; then
  echo "FAILED: Rust $MSRV_TOOLCHAIN is not installed" >&2
  exit 1
else
  echo "SKIPPED: Rust $MSRV_TOOLCHAIN is not installed"
fi

have() { command -v "$1" >/dev/null 2>&1 || { echo "SKIPPED: $1 is not installed"; return 1; }; }
step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
elif have gcc; then
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  gcc -std=c99 $W $C_INC capi/examples/grid.c target/release/libricemath_fftlog_capi.a -ldl -lpthread -lm -o target/release/capi-example
  python3 -I tools/gen_capi.py --check --example-output "$(target/release/capi-example)"
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES; fi
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"; fi
for f in $JS_FILES; do if have node; then node --check "$f"; fi; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ] && have tsc; then tsc -p tools/lint/tsconfig.lint.json; fi
step "wasm package: build, JavaScript types, fixture replay under Node"
if ! command -v node >/dev/null 2>&1; then
  echo "FAILED: node is not installed; the wasm bit replay cannot run" >&2
  exit 1
fi
if ! rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  echo "FAILED: the wasm32-unknown-unknown target is not installed; the wasm bit replay cannot run" >&2
  exit 1
fi
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-fftlog-wasm
cp target/wasm32-unknown-unknown/release/ricemath_fftlog_wasm.wasm wasm/js/ricemath_fftlog.wasm
if have tsc; then tsc -p wasm/js; fi
# The native results: the Rust calls of each reference row, as bits, for the Node replay.
mkdir -p target/wasm
cargo run --offline --locked $J --quiet -p ricemath-fftlog-wasm --example fixture_results > target/wasm/native_results.tsv
node wasm/js/test/replay.mjs
step "Java binding: compile, direct C replay, fixtures and Javadoc"
bash java/test.sh
python3 -I - <<'PY'
import re
import xml.etree.ElementTree as ET
ns = "{http://maven.apache.org/POM/4.0.0}"
root = ET.parse("java/pom.xml").getroot()
def field(path):
    node = root.find(path)
    assert node is not None and (node.text or "").strip(), "pom.xml lacks " + path
    return node.text.strip()
for path in ("groupId", "artifactId", "version", "name", "description", "url",
             "licenses/" + "license/name", "developers/developer/name", "scm/url", "scm/connection"):
    field("/".join(ns + part for part in path.split("/")))
assert len(root.findall(ns + "licenses/" + ns + "license")) == 2, "pom.xml needs two licences"
assert root.find(ns + "dependencies") is None, "pom.xml must have no dependency"
cargo = re.search(r'^version = "([^"]*)"', open("Cargo.toml").read(), re.M).group(1)
assert field(ns + "version") == cargo, "pom.xml version differs from Cargo.toml"
print("pom.xml ok, version " + cargo)
PY
step "C# binding: build without a package source, format check, tests over the C library"
if ! command -v dotnet >/dev/null 2>&1; then
  echo "REQUIRED: dotnet is not installed; the C# checks cannot run" >&2
  exit 1
fi
cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
case "$(uname -s)" in
  Darwin) cs_native=libricemath_fftlog_capi.dylib ;;
  MINGW*|MSYS*|CYGWIN*) cs_native=ricemath_fftlog_capi.dll ;;
  *) cs_native=libricemath_fftlog_capi.so ;;
esac
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
dotnet restore csharp/tests/RiceMath.Fftlog.Tests.csproj -p:RestoreSources= --nologo -v q
dotnet build csharp/tests/RiceMath.Fftlog.Tests.csproj --no-restore --nologo -v q
dotnet format csharp/tests/RiceMath.Fftlog.Tests.csproj --verify-no-changes --no-restore
RICEMATH_FFTLOG_LIB="$PWD/target/release/$cs_native" dotnet target/csharp/bin/RiceMath.Fftlog.Tests/Debug/net10.0/RiceMath.Fftlog.Tests.dll
step "C# NuGet package: pack for this platform, replay against the package only"
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) cs_rid=linux-x64 ;;
  Linux-aarch64|Linux-arm64) cs_rid=linux-arm64 ;;
  Darwin-x86_64) cs_rid=osx-x64 ;;
  Darwin-arm64) cs_rid=osx-arm64 ;;
  MINGW*-aarch64|MINGW*-arm64) cs_rid=win-arm64 ;;
  MINGW*|MSYS*|CYGWIN*) cs_rid=win-x64 ;;
  *) echo "REQUIRED: unknown platform for the NuGet package check" >&2; exit 1 ;;
esac
cs_version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
rm -rf target/nuget-stage target/nupkg target/nuget-packages target/csharp/obj/RiceMath.Fftlog.PackageTests target/csharp/bin/RiceMath.Fftlog.PackageTests
mkdir -p "target/nuget-stage/runtimes/$cs_rid/native"
cp "target/release/$cs_native" "target/nuget-stage/runtimes/$cs_rid/native/"
python3 - "$cs_version" <<'PY'
import re, sys
text = open("csharp/src/RiceMath.Fftlog.csproj").read()
cargo = sys.argv[1]
assert re.search(r"<Version>" + re.escape(cargo) + "</Version>", text), "csproj Version differs from Cargo.toml"
for tag in ("PackageLicenseExpression", "PackageReadmeFile", "RepositoryUrl", "PackageId", "PackageProjectUrl"):
    assert re.search("<" + tag + ">[^<]+</" + tag + ">", text), "csproj lacks " + tag
assert "PackageReference" not in text, "package must have no dependency"
print("csproj ok, version " + cargo)
PY
dotnet pack csharp/src/RiceMath.Fftlog.csproj -c Release -p:NativeStage="$PWD/target/nuget-stage" --nologo -v q
test -f "target/nupkg/RiceMath.Fftlog.$cs_version.nupkg"
python3 - "target/nupkg/RiceMath.Fftlog.$cs_version.nupkg" "$cs_rid" "$cs_native" "$cs_version" <<'PY'
import re, sys, zipfile
z = zipfile.ZipFile(sys.argv[1])
names = z.namelist()
assert f"runtimes/{sys.argv[2]}/native/{sys.argv[3]}" in names, "library missing from the package"
assert "README.md" in names, "readme missing from the package"
nuspec = z.read([n for n in names if n.endswith(".nuspec")][0]).decode()
assert f"<version>{sys.argv[4]}</version>" in nuspec, "package version differs from Cargo.toml"
assert "MIT OR Apache-2.0" in nuspec and "<repository " in nuspec and "<readme>" in nuspec, "nuspec fields"
assert "<dependency " not in nuspec, "package has a dependency"
print("nupkg ok")
PY
export NUGET_PACKAGES="$PWD/target/nuget-packages"
env -u RICEMATH_FFTLOG_LIB dotnet restore csharp/package-tests -p:RestoreSources="$PWD/target/nupkg" -p:FftlogPackageVersion="$cs_version" --nologo -v q
env -u RICEMATH_FFTLOG_LIB dotnet build csharp/package-tests --no-restore -p:FftlogPackageVersion="$cs_version" --nologo -v q
env -u RICEMATH_FFTLOG_LIB dotnet target/csharp/bin/RiceMath.Fftlog.PackageTests/Debug/net10.0/RiceMath.Fftlog.PackageTests.dll
unset NUGET_PACKAGES
step "Python package: tests over the C library, ruff, mypy"
if have python3; then
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  cp LICENSE-MIT LICENSE-APACHE NOTICE python/
  for f in LICENSE-MIT LICENSE-APACHE NOTICE; do cmp "$f" "python/$f"; done
  RICEMATH_FFTLOG_LIB="$PWD/target/release/libricemath_fftlog_capi.so" python3 python/tests/run.py
  if have ruff; then ruff check python; fi
  if have mypy; then MYPYPATH=python mypy --strict python/pyrmathfftlog; fi
fi
step "R package: build over the C library, fixture replay with testthat"
if have Rscript && Rscript -e 'quit(status = !requireNamespace("testthat", quietly = TRUE))' >/dev/null 2>&1; then
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  R_LIB=$(mktemp -d)
  RM_ROOT="$PWD" R CMD INSTALL --no-test-load -l "$R_LIB" r
  rm -f r/src/*.o r/src/*.so
  R_LIBS="$R_LIB" Rscript -e 'library(testthat); library(ricemathfftlog); test_dir("r/tests/testthat", stop_on_failure = TRUE)'
  rm -rf "$R_LIB"
else
  echo "SKIPPED: Rscript or the R package testthat is not installed"
fi
step "Fortran package: build over the C library, fixture replay with fpm"
if have gfortran && have fpm; then
  bash fortran/test.sh
else
  echo "SKIPPED: gfortran or fpm is not installed"
fi
step "COBOL package: build over the C library, fixture replay with GnuCOBOL"
if ! have cobc; then
  echo "REQUIRED: cobc (GnuCOBOL 3 or later) is not installed; COBOL checks cannot run" >&2
  exit 1
fi
bash cobol/test.sh
step "Python lint v1"
if have ruff; then ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort); fi
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "crate package: unpack the .crate file and run its tests with no python3, node or git"
rm -rf target/package
cargo package --no-verify --allow-dirty --offline $J
PKG_CRATES=(target/package/ricemath-fftlog-*.crate)
if [ "${#PKG_CRATES[@]}" -ne 1 ] || [ ! -f "${PKG_CRATES[0]}" ]; then
  echo "FAILED: expected exactly one .crate file of ricemath-fftlog" >&2
  exit 1
fi
PKG_TMP=$(python3 -I -c 'import tempfile; print(tempfile.mkdtemp(prefix="fftlog-package-"))')
PKG_BIN="$PKG_TMP/bin"
mkdir -p "$PKG_BIN" "$PKG_TMP/unpacked"
for tool in cargo rustc cc gcc ld as ar; do
  if tool_path=$(type -P "$tool"); then ln -s "$tool_path" "$PKG_BIN/$tool"; fi
done
for tool in python3 node git; do
  printf '#!/bin/sh\necho "%s is not available in the package test" >&2\nexit 127\n' "$tool" >"$PKG_BIN/$tool"
  chmod +x "$PKG_BIN/$tool"
done
python3 -I -c 'import sys, tarfile; tarfile.open(sys.argv[1]).extractall(sys.argv[2], filter="data")' "${PKG_CRATES[0]}" "$PKG_TMP/unpacked"
PKG_TARGET="$PWD/target/package-test"
PKG_LOG="$PKG_TMP/test.log"
pkg_status=0
(
  cd "$PKG_TMP"/unpacked/ricemath-fftlog-*
  PATH="$PKG_BIN" CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}" RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}" \
    CARGO_TARGET_DIR="$PKG_TARGET" cargo test --offline
) >"$PKG_LOG" 2>&1 || pkg_status=$?
if [ "$pkg_status" -ne 0 ]; then
  cat "$PKG_LOG" >&2
  rm -rf "$PKG_TMP"
  echo "FAILED: tests of the unpacked package" >&2
  exit 1
fi
PKG_SUM=$(python3 -I -c '
import re, sys
print(sum(int(n) for n in re.findall(r"^test result: ok\. (\d+) passed", open(sys.argv[1]).read(), re.M)))
' "$PKG_LOG")
rm -rf "$PKG_TMP"
echo "package tests passed: $PKG_SUM"
if [ "$PKG_SUM" -eq 0 ]; then
  echo "FAILED: the unpacked package ran no test" >&2
  exit 1
fi

step "validation report: the example output equals docs/validation-report.json"
cargo run --offline --locked $J --quiet --example validation_report -- target/validation-report.json
cmp docs/validation-report.json target/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
if rustup target list --installed 2>/dev/null | grep -qx thumbv7em-none-eabihf; then
  cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf
else
  echo "SKIPPED: rust target thumbv7em-none-eabihf is not installed on this host"
fi

PATH="$PATH:$HOME/perl5/bin"; export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"

step "Perl: perl -c and podchecker (perl/)"
perl_files=$(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)
for f in $perl_files; do
  perl -Iperl/lib -c "$f"
done
for f in $(printf '%s\n' $perl_files | grep '\.pm$'); do
  pod_out=$(podchecker -warnings -warnings "$f" 2>&1) || { printf '%s\n' "$pod_out"; exit 1; }
  if printf '%s\n' "$pod_out" | grep -Eq '^\*\*\* (ERROR|WARNING)'; then
    printf '%s\n' "$pod_out"; exit 1
  fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
if grep -rnE '## *no critic' perl --include='*.pm' --include='*.t' --include='*.pl' --include=Makefile.PL \
  | grep -vE '## *no critic \([A-Za-z:]+\) -- .+'; then
  echo "FAIL: a no critic line needs a named policy and a reason"; exit 1
fi
if perlcritic --version >/dev/null 2>&1; then
  perlcritic --profile perl/.perlcriticrc $perl_files
else
  echo "SKIPPED: perlcritic is not installed on this host"
fi

step "Perl: perltidy -st shows no change"
if perltidy --version >/dev/null 2>&1; then
  for f in $perl_files; do
    perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
  done
else
  echo "SKIPPED: perltidy is not installed on this host"
fi

step "Perl: tests under prove"
if ! perl -MFFI::Platypus=2.00 -e1 2>/dev/null; then
  echo "SKIPPED: Perl module FFI::Platypus 2.00 is not installed on this host"
elif ! perl -MTest2::V0 -e1 2>/dev/null; then
  echo "SKIPPED: Perl module Test2::V0 is not installed on this host"
else
  cargo build --offline --locked $J --release -p ricemath-fftlog-capi
  mkdir -p target/perl
  if [ -f wasm/examples/fixture_results.rs ]; then
    cargo run --offline --locked $J --quiet -p ricemath-fftlog-wasm --example fixture_results > target/perl/fixture_results.tsv
  else
    echo "NOTE: wasm/examples/fixture_results.rs is not on this base; the results file is empty"
    : > target/perl/fixture_results.tsv
  fi
  RICEMATH_FFTLOG_LIB="$PWD/target/release/libricemath_fftlog_capi.so" \
    RICEMATH_FFTLOG_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t
fi

JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"; PATH="$JS_TOOLS/node_modules/.bin:$PATH"
need() { command -v "$1" >/dev/null 2>&1 || { echo "FAILED: the tool $1 is missing"; exit 1; }; }
step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then need node; node excel/tools/addin.mjs functions-json --check; else echo "SKIPPED: excel/tools/addin.mjs does not exist yet"; fi
step "Excel: tsc --strict --noEmit"
need tsc
tsc -p excel/tsconfig.json --noEmit
if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
  tsc --noEmit --target es2023 --lib es2023,dom --module nodenext --moduleResolution nodenext --strict \
    --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess \
    --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
fi
step "Excel: eslint (typescript-eslint strict) and prettier --check"
need eslint
need prettier
[ -d "$JS_TOOLS/node_modules/typescript-eslint" ] || { echo "FAILED: the tool typescript-eslint is missing"; exit 1; }
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel
if grep -rnE 'eslint-disable' excel --include='*.ts' --include='*.mjs' | grep -vE 'eslint-disable-next-line [@a-z/-]+ -- .+'; then
  echo "FAILED: an eslint-disable needs a rule and ' -- <reason>'"; exit 1
fi
step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then need node; node excel/tools/addin.mjs check-manifest; else echo "SKIPPED: excel/manifest.xml does not exist yet"; fi
step "Excel: custom functions under Node over the wasm module"
need node
[ -f wasm/js/ricemath_fftlog.wasm ] || { echo "FAILED: the wasm module is missing (built by the wasm step)"; exit 1; }
RICEMATH_FFTLOG_WASM="$PWD/wasm/js/ricemath_fftlog.wasm" node --experimental-strip-types --test excel/tests/*.test.ts
step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then need tsc; node excel/tools/addin.mjs build target/excel/dist; else echo "SKIPPED: excel/tools/addin.mjs does not exist yet"; fi

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check

step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
if grep -rnE 'mh:ignore_style' matlab --include='*.m' | grep -vE 'mh:ignore_style -- .+'; then
  echo "FAILED: mh:ignore_style needs ' -- <reason>'"; exit 1
fi
if grep -rnE 'pragma Justify' matlab --include='*.m' | grep -vE 'pragma Justify\(mh_metric, "[a-z_]+", ".+"\)'; then
  echo "FAILED: pragma Justify needs a metric and a reason"; exit 1
fi
need mh_style
need mh_lint
need mh_metric
mh_style matlab
mh_lint matlab
mh_metric --ci matlab

step "MATLAB: MEX gateway C lint"
need mkoctfile
need gcc
M_FLAGS="-U_FORTIFY_SOURCE -Icapi/include -Imatlab/src -Imatlab/generated -isystem $(mkoctfile -p OCTINCLUDEDIR)"
M_WARN="-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer"
gcc -std=c99 $M_WARN $M_FLAGS -c matlab/src/mex_core.c -o /dev/null
need clang-tidy
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_FLAGS
need cppcheck
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet --suppress=missingIncludeSystem -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c

step "MATLAB: mkoctfile --mex build and Octave tests"
need octave
need mkoctfile
cargo build --offline --locked $J --release -p ricemath-fftlog-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -O2 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_fftlog_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_fftlog_mex.mex
if [ -f wasm/examples/fixture_results.rs ]; then
  cargo run --offline --locked $J --quiet -p ricemath-fftlog-wasm --example fixture_results > target/matlab/fixture_results.tsv
else
  echo "NOTE: wasm/examples/fixture_results.rs is not on this base; the results file is empty"
  : > target/matlab/fixture_results.tsv
fi
RICEMATH_FFTLOG_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"

export PATH="$PATH:$HOME/.local/go/bin:$HOME/.local/bin:$HOME/go/bin"
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=
have_go() { command -v go >/dev/null 2>&1 && return 0; echo "SKIPPED: go is not installed; $1"; return 1; }
step "Go: build, vet, standard library only (go/)"
if have_go "no Go build and vet"; then
  test ! -e go/go.sum
  ! grep -q '^require' go/go.mod
  (cd go && go build ./... && go vet ./...)
fi
step "Go: gofumpt -l and goimports -l print nothing"
if have_go "no Go format check"; then
  for tool in gofumpt goimports; do
    if command -v "$tool" >/dev/null 2>&1; then
      out=$("$tool" -l go)
      if [ -n "$out" ]; then echo "FAILED: $tool -l lists:"; echo "$out"; exit 1; fi
    else echo "SKIPPED: $tool is not installed"; fi
  done
fi
step "Go: staticcheck and golangci-lint"
if have_go "no Go lint"; then
  if command -v staticcheck >/dev/null 2>&1; then (cd go && staticcheck ./...); else echo "SKIPPED: staticcheck is not installed"; fi
  if command -v golangci-lint >/dev/null 2>&1; then (cd go && golangci-lint run ./...); else echo "SKIPPED: golangci-lint is not installed"; fi
fi
step "Go: tests with the race detector, benchmarks once"
if have_go "no Go tests"; then
  if command -v cc >/dev/null 2>&1; then
    (cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
  else
    echo "SKIPPED: cc is not installed; Go race detector and cgo package"
    (cd go && CGO_ENABLED=0 go test -count=1 ./... && CGO_ENABLED=0 go test -run '^$' -bench . -benchtime 1x ./...)
  fi
fi
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
if have_go "no Go cross builds"; then
  for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    goos="${pair%/*}"
    goarch="${pair#*/}"
    (cd go && CGO_ENABLED=0 GOOS="$goos" GOARCH="$goarch" go build ./...)
  done
  (cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
fi

# Ada: the tools are required; a missing tool fails the gate with its name.
[ -d "$HOME/.local/opt/gnatcheck/gate-bin" ] && export PATH="$PATH:$HOME/.local/opt/gnatcheck/gate-bin"
export GPR_PROJECT_PATH="${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}/usr/share/gpr"
export RICEMATH_FFTLOG_OBJ="$PWD/target/ada"
ada_need() {
  for tool in gnat gprbuild gnatformat gnatcheck gnatprove; do need "$tool"; done
  gprls -P aunit >/dev/null 2>&1 || { echo "FAILED: the tool AUnit is missing"; exit 1; }
}
step "Ada: build with warnings as errors"
ada_need
mkdir -p target/ada/lib target/ada/tests
gprbuild -q -P ada/ricemath_fftlog.gpr
step "Ada: gnatformat --check"
ada_need
gnatformat --check -P ada/ricemath_fftlog.gpr
gnatformat --check -P ada/tests/ricemath_fftlog_tests.gpr
step "Ada: gnatcheck"
ada_need
# gnatcheck -q prints nothing on a finding; its findings are in gnatcheck.out in the object folder.
gnatcheck_out="$RICEMATH_FFTLOG_OBJ/lib/gnatcheck.out"
gnatcheck_log="$RICEMATH_FFTLOG_OBJ/lib/gnatcheck.stdout"
rm -f "$gnatcheck_out" "$gnatcheck_log"
if ! gnatcheck -q -P ada/ricemath_fftlog.gpr -rules -from="$PWD/ada/gnatcheck.rules" >"$gnatcheck_log" 2>&1; then
  if [ -f "$gnatcheck_out" ] && grep -Eq ':[0-9]+:[0-9]+:' "$gnatcheck_out"; then
    echo "FAILED: gnatcheck found a broken rule. Each finding (file:line:column: rule):"
    grep -E ':[0-9]+:[0-9]+:' "$gnatcheck_out"
  else
    echo "FAILED: gnatcheck found a broken rule, but no finding with a file, line and column."
    echo "It looked for: $gnatcheck_out"
    echo "gnatcheck output:"
    cat "$gnatcheck_log"
  fi
  exit 1
fi
step "Ada: gnatprove level 2 (silver)"
ada_need
gnatprove -P ada/ricemath_fftlog.gpr --level=2 --mode=silver -j2 --warnings=error
step "Ada: AUnit tests"
ada_need
gprbuild -q -P ada/tests/ricemath_fftlog_tests.gpr
target/ada/tests/test_runner | tee target/ada/tests/result.txt
grep -q 'Failed Assertions: 0' target/ada/tests/result.txt
grep -q 'Unexpected Errors: 0' target/ada/tests/result.txt
step "Ada: the build left no file under ada/"
test -z "$(git status --porcelain --untracked-files=all -- ada | grep '^??' || true)"

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
# Fails and names the missing tool or Rust target (gate tools are required).
xll_need() {
  need "$XLL_CC"
  if ! rustup target list --installed 2>/dev/null | grep -qx "$XLL_TARGET"; then
    echo "FAILED: the Rust target $XLL_TARGET is missing"; exit 1
  fi
}
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -Icapi/include -Iexcel-xll/src"
XLL_LIB="target/$XLL_TARGET/release/libricemath_fftlog_capi.a"
step "XLL: capi static library (windows-gnu)"
xll_need
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-fftlog-capi
step "XLL: cross build with -Werror"
xll_need
mkdir -p target/xll
XLL_NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-fftlog-capi --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p' | tail -n 1 || true)
[ -n "$XLL_NATIVE" ] || XLL_NATIVE="-lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt"
# shellcheck disable=SC2086
"$XLL_CC" $XLL_FLAGS -shared -static-libgcc excel-xll/src/xll.c "$XLL_LIB" $XLL_NATIVE -o target/xll/ricemath_fftlog.xll
# shellcheck disable=SC2086
"$XLL_CC" $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c "$XLL_LIB" $XLL_NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
xll_need
need clang-tidy
need cppcheck
XLL_MINGW_INC=$("$XLL_CC" -print-file-name=include)/../../../../x86_64-w64-mingw32/include
[ -d "$XLL_MINGW_INC" ] || XLL_MINGW_INC=/usr/x86_64-w64-mingw32/include
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -isystem "$XLL_MINGW_INC" -Icapi/include -Iexcel-xll/src
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -D_WIN64 -DWIN32 -I capi/include -I excel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
step "XLL: UDF harness under wine"
xll_need
need wine
mkdir -p target/xll
if [ -f wasm/examples/fixture_results.rs ]; then
  cargo run --offline --locked $J --quiet -p ricemath-fftlog-wasm --example fixture_results > target/xll/fixture_results.tsv
else
  echo "NOTE: wasm/examples/fixture_results.rs is not on this base; the results file is empty"
  : > target/xll/fixture_results.tsv
fi
mkdir -p target/xll/wine target/xll/tmp target/xll/run
chmod 700 target/xll/run
TMPDIR="$PWD/target/xll/tmp" XDG_RUNTIME_DIR="$PWD/target/xll/run" WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_fftlog.xll target/xll/fixture_results.tsv tests/fixtures

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi

step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi

step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi

step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

printf '\nGATE GREEN\n'
