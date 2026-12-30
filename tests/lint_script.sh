#!/bin/sh
# Test of tools/lint.sh in a temporary git repository with two language folders (go and cobol)
# and a PATH of false linters, so that it needs no tool.
set -eu
ROOT=$(cd "$(dirname "$0")/.." && pwd)
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT
mkdir -p "$T/bin" "$T/repo/tools" "$T/repo/go" "$T/repo/cobol" "$T/home"
for tool in git sh mktemp grep sort cut rm cat touch tee dirname printf sed test env; do
    path=$(command -v "$tool") && ln -s "$path" "$T/bin/$tool" 2>/dev/null || true
done
# False linters: go and gofmt are quiet; cobc fails when FAKE_COBOL_FAIL is set; the others are not used.
printf '#!/bin/sh\nexit 0\n' >"$T/bin/gofmt"
printf '#!/bin/sh\nexit 0\n' >"$T/bin/go"
printf '#!/bin/sh\nexit 0\n' >"$T/bin/golangci-lint"
printf '#!/bin/sh\n[ -z "${FAKE_COBOL_FAIL-}" ]\n' >"$T/bin/cobc"
chmod +x "$T/bin/gofmt" "$T/bin/go" "$T/bin/golangci-lint" "$T/bin/cobc"
cp "$ROOT/tools/lint.sh" "$T/repo/tools/lint.sh"
cd "$T/repo"
git init -q -b main . && git config user.email t@example.com && git config user.name t
echo 'package a' >go/a.go
echo 'x' >cobol/a.cbl
git add -A && git commit -q -m base
git clone -q --bare . "$T/origin.git"
git remote add origin "$T/origin.git" && git fetch -q origin
run() { HOME="$T/home" PATH="$T/bin" /bin/sh tools/lint.sh "$@"; }

# Given a clean branch, when the script runs with no argument, then it names no language.
out=$(run)
[ -z "$out" ] || { echo "FAIL: clean branch printed: $out"; exit 1; }

# Given a new file that is not in git, when the script runs, then it lints only that language.
echo 'y' >cobol/b.cbl
out=$(run)
[ "$out" = "lint: cobol is done" ] || { echo "FAIL: new file printed: $out"; exit 1; }

# Given a finding, when the script runs, then it exits 1 and names the language.
status=0
out=$(FAKE_COBOL_FAIL=1 run) || status=$?
[ "$status" = 1 ] || { echo "FAIL: exit status $status"; exit 1; }
printf '%s\n' "$out" | grep -qx "lint: cobol has findings" || { echo "FAIL: no language named: $out"; exit 1; }
echo "lint script test passed"

# Given a tool that is not installed, when the script needs it, then it fails.
rm "$T/bin/cobc"
status=0
run cobol >/dev/null 2>&1 || status=$?
[ "$status" = 1 ] || { echo "FAIL: a missing tool gave status $status"; exit 1; }
echo "missing tool test passed"
