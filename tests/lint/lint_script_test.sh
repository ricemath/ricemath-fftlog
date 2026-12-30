#!/bin/sh
# Test of tools/lint.sh in a temporary git repository with two language folders and a false linter.
set -eu
here=$(cd "$(dirname "$0")/../.." && pwd)
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT
mkdir -p "$T/repo/tools" "$T/bin" "$T/home"
cp "$here/tools/lint.sh" "$T/repo/tools/lint.sh"
# The false linter: it fails when the file it gets has the text BAD.
cat > "$T/bin/cc" <<'CC'
#!/bin/sh
for a; do [ -f "$a" ] && grep -q BAD "$a" && exit 1; done
exit 0
CC
cp "$T/bin/cc" "$T/bin/c++"
cp "$T/bin/cc" "$T/bin/node"
cp "$T/bin/cc" "$T/bin/tsc"
chmod +x "$T/bin/"*
cd "$T/repo"
export HOME="$T/home" PATH="$T/bin:$PATH" GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
git init -q .
mkdir capi wasm
echo 'int ok;' > capi/a.c
echo 'ok' > wasm/a.js
git add -A
git commit -q -m base
git update-ref refs/remotes/origin/main HEAD
# A clean branch names no language.
test -z "$(sh tools/lint.sh)" || { echo "FAIL: clean branch lints something"; exit 1; }
# A new file that is not in git: only that language.
echo 'int more;' > capi/b.c
out=$(sh tools/lint.sh)
case "$out" in *"lint: capi is done"*) ;; *) echo "FAIL: capi not linted"; exit 1 ;; esac
case "$out" in *wasm*) echo "FAIL: wasm linted"; exit 1 ;; esac
# A finding: exit 1 and the language name.
git add -A; git commit -q -m more
echo 'BAD' > capi/c.c
git add capi/c.c
if out=$(sh tools/lint.sh --all 2>&1); then echo "FAIL: a finding exits 0"; exit 1; fi
case "$out" in *"lint: capi has findings"*) ;; *) echo "FAIL: language not named"; exit 1 ;; esac
echo "lint script test: ok"
