#!/usr/bin/env bash
# The Visual Basic gate. tools/gate.sh calls it. It works alone in a new clone.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."

command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
command -v cargo >/dev/null 2>&1 || { echo "FAILED: cargo is not installed; the Visual Basic checks cannot run" >&2; exit 1; }

export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
cargo build --release --offline --locked -p ricemath-fftlog-capi
case "$(uname -s)" in
  Darwin) native_file=libricemath_fftlog_capi.dylib ;;
  MINGW*|MSYS*|CYGWIN*) native_file=ricemath_fftlog_capi.dll ;;
  *) native_file=libricemath_fftlog_capi.so ;;
esac
library="$PWD/target/release/$native_file"
[ -f "$library" ] || { echo "FAILED: $library was not built" >&2; exit 1; }

# The replay data is tests/fixtures/values.tsv, in the repository: the C# step reads the same file.
[ -f tests/fixtures/values.tsv ] || { echo "FAILED: tests/fixtures/values.tsv is missing" >&2; exit 1; }

mkdir -p target/vb/nosrc
for project in vb/tests/RiceMath.Fftlog.Vb.Tests.vbproj vb/example/Example.vbproj; do
  dotnet restore "$project" -p:RestoreSources="$PWD/target/vb/nosrc" --nologo -v q
  dotnet build "$project" -c Release --no-restore -warnaserror --nologo -v q
done

export RICEMATH_FFTLOG_LIB="$library"
dotnet target/vb/bin/RiceMath.Fftlog.Vb.Tests/Release/net10.0/RiceMath.Fftlog.Vb.Tests.dll

# The page: run its example and compare the output.
python3 -I - <<'PY' > target/vb/page-expected.txt
import re
page = open("vb/README.md", encoding="utf-8").read()
example = page[page.index("\n## Example"):]
for block in re.findall(r"```text\n(.*?)```", example, re.S)[:1]:
    print(block, end="")
PY
python3 -I - <<'PY'
import re
page = open("vb/README.md", encoding="utf-8").read()
example = page[page.index("\n## Example"):]
code = re.search(r"```vb\n(.*?)```", example, re.S).group(1)
open("target/vb/page-example.vb", "w", encoding="utf-8").write(code)
PY
if ! cmp -s target/vb/page-example.vb vb/example/Program.vb; then
  echo "FAILED: the example of vb/README.md differs from vb/example/Program.vb" >&2
  exit 1
fi
dotnet target/vb/bin/Example/Release/net10.0/Example.dll > target/vb/page-actual.txt
if ! diff -u target/vb/page-expected.txt target/vb/page-actual.txt; then
  echo "FAILED: the output of the example differs from the page" >&2
  exit 1
fi
echo "Visual Basic package tests: ok"
