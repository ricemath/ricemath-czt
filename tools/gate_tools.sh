#!/usr/bin/env bash
# Tool check of the gate. tools/gate.sh sources this file. No other code runs here.
# require_tools NAME...: prints one line "MISSING TOOL: NAME" for each program that is not on PATH,
# and returns 1 when any is missing. It names all of them at one time.
require_tools() {
  local missing=0 tool
  for tool in "$@"; do
    if ! command -v "$tool" >/dev/null 2>&1; then
      echo "MISSING TOOL: $tool" >&2
      missing=1
    fi
  done
  return "$missing"
}
