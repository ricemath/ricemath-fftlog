#!/usr/bin/env bash
set -euo pipefail

root="$PWD"
bin="$root/target/language-gate-tools/bin"
mkdir -p "$bin"
for name in bash dirname readlink; do
  ln -sf "$(command -v "$name")" "$bin/$name"
done

scripts=(kotlin/gate.sh php/gate.sh swift/gate.sh vb/gate.sh)
tools=(kotlinc php swift dotnet)
for index in "${!scripts[@]}"; do
  output="$root/target/language-gate-tools/${tools[$index]}.out"
  status=0
  PATH="$bin" bash "$root/${scripts[$index]}" >"$output" 2>&1 || status=$?
  if [ "$status" -ne 1 ] || ! grep -Fxq "MISSING TOOL: ${tools[$index]}" "$output"; then
    echo "FAILED: ${scripts[$index]} did not fail with MISSING TOOL: ${tools[$index]}" >&2
    cat "$output" >&2
    exit 1
  fi
done
if grep -n 'S[K]IPPED' "${scripts[@]/#/$root/}"; then
  echo "FAILED: a language gate still contains a skipped-tool message" >&2
  exit 1
fi
echo "Language gate missing-tool checks: ok"
