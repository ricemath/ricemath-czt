#!/bin/sh
# Check Blood without writing compiler stores into the source tree.
set -eu
cd "$(dirname "$0")/.."
command -v blood >/dev/null || { echo 'Blood 0.0.25 is required' >&2; exit 1; }
work=$(mktemp -d -t czt-blood-XXXXXXXX)
trap 'python3 -I -c '\''import shutil, sys; shutil.rmtree(sys.argv[1])'\'' "$work"' EXIT HUP INT TERM
python3 -I -c 'import shutil, sys; shutil.copytree("blood", sys.argv[1], dirs_exist_ok=True, ignore=shutil.ignore_patterns(".blood"))' "$work"
cd "$work"
ulimit -v 8388608
BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood --version
BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood check
BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood test --slowest 20
BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood lint
BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood build check.main -o "$work/check-main"
"$work/check-main"
echo 'Blood native package: ok'
