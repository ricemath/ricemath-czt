#!/usr/bin/env bash
set -euo pipefail

ROOT="$(pwd)"
BIN="$ROOT/target/language-gate-tools/bin"
mkdir -p "$BIN"
for name in bash dirname readlink; do
  ln -sf "$(command -v "$name")" "$BIN/$name"
done

red=0
for entry in "kotlin kotlinc" "php php" "swift swift" "vb dotnet"; do
  read -r script tool <<< "$entry"
  output="$(PATH="$BIN" bash "$ROOT/$script/gate.sh" 2>&1)" && status=0 || status=$?
  if [ "$status" -ne 1 ] || ! grep -Fxq "MISSING TOOL: $tool" <<< "$output"; then
    echo "ERROR: $script did not report missing tool $tool with status 1" >&2
    red=1
  fi
  if grep -q 'S[K]IPPED' "$ROOT/$script/gate.sh"; then
    echo "ERROR: $script contains a skipped-tool check" >&2
    red=1
  fi
done

if [ "$red" -ne 0 ]; then
  exit 1
fi
echo "Language gate scripts fail clearly when their tool is missing"
