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

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "C header and documented example source"
python3 -I tools/gen_capi.py --check

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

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
if rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown && have node; then
  cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-fftlog-wasm
  cp target/wasm32-unknown-unknown/release/ricemath_fftlog_wasm.wasm wasm/js/ricemath_fftlog.wasm
  if have tsc; then tsc -p wasm/js; fi
  node wasm/js/test/replay.mjs
else
  echo "SKIPPED: the wasm32-unknown-unknown target or node is not installed"
fi
step "Java binding: compile, direct C replay, fixtures and Javadoc"
bash java/test.sh
step "Python package: tests over the C library, ruff, mypy"
if have python3; then
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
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
step "Python lint v1"
if have ruff; then ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort); fi
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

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

printf '\nGATE GREEN\n'
