#!/usr/bin/env bash
# Tool check of the gate. Source this file, then call: gate_require_tools NAME...
# Each name that is not on PATH prints "MISSING TOOL: NAME". The function returns 1 after it
# printed all of them, so that one run names every missing tool at one time.
gate_require_tools() {
  local missing=0 tool
  for tool in "$@"; do
    if ! command -v "$tool" >/dev/null 2>&1; then
      echo "MISSING TOOL: $tool" >&2
      missing=1
    fi
  done
  return "$missing"
}
