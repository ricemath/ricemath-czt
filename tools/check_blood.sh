#!/bin/sh
# The Blood step of the gate: rules, Rust table, check, test, lint, build and bit for bit replay.
# It reads the output of each command directly and keeps no log file.
set -eu
cd "$(dirname "$0")/.."
command -v blood >/dev/null 2>&1 || { echo 'MISSING TOOL: blood (Blood 0.0.25 is required)' >&2; exit 1; }
python3 -I tools/check_blood_rules.py --self-test
python3 -I tools/check_blood_rules.py
python3 -I tools/check_blood_names.py --self-test
python3 -I tools/check_blood_names.py
python3 -I -c 'import shutil, sys; shutil.rmtree("target/blood", ignore_errors=True)'
mkdir -p target/blood
cargo run --offline --locked --quiet --example blood_table > target/blood/table.tsv
cargo run --offline --locked --quiet --example blood_table > target/blood/table-repeat.tsv
cmp target/blood/table.tsv target/blood/table-repeat.tsv
echo 'Blood comparison table: deterministic'
python3 -I -c 'import shutil; shutil.copytree("blood", "target/blood/work", ignore=shutil.ignore_patterns(".blood"))'

# Compile the same private sources in the replay namespace. No public test hook.
python3 -I - <<'PY_STAGE'
from pathlib import Path
for source in Path("blood/czt").glob("math_*.blood"):
    if source.name.endswith("_tests.blood"):
        continue
    text = source.read_text().replace("namespace ricemath_czt", "namespace check", 1)
    Path("target/blood/work/check", source.name).write_text(text)
PY_STAGE

# Each Blood call has a memory limit, no network, no toolchain download and a low priority.
blood_run() { (cd target/blood/work && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood "$@"); }

blood_run --version
blood_run check
tests=$(python3 -I -c 'import pathlib, re; print(sum(len(re.findall(r"(?m)^\s*test \"", p.read_text())) for p in pathlib.Path("blood").rglob("*.blood") if ".blood" not in p.parts))')
[ "$tests" -gt 0 ] || { echo 'ERROR: no Blood test found' >&2; exit 1; }
summary=$(blood_run test)
printf '%s\n' "$summary"
want="picked=$tests executed=$tests passed=$tests failed=0 skipped=0 refused=0"
case "$summary" in
  *cached*) echo 'ERROR: Blood test summary reports cached tests' >&2; exit 1 ;;
esac
case "$(printf '%s\n' "$summary" | tail -n 1)" in
  "ok listed=0 $want") ;;
  *) echo "ERROR: Blood test summary differs from: $want" >&2; exit 1 ;;
esac
lint=$(blood_run lint)
printf '%s\n' "$lint"
case "$lint" in
  *"0 lint findings"*) ;;
  *) echo 'ERROR: blood lint has findings' >&2; exit 1 ;;
esac
blood_run build check.main -o "$PWD/target/blood/check-main"
target/blood/check-main target/blood/table.tsv

# The example program and its output come from the page blood/README.md.
python3 -I - <<'PY_PAGE'
import pathlib
import re
import sys

text = pathlib.Path("blood/README.md").read_text(encoding="utf-8")
section = text.split("\n## Example", 1)[1].split("\n## ", 1)[0]
code = re.search(r"```blood\n(.*?)```", section, re.S).group(1)
shown = re.search(r"```text\n(.*?)```", section, re.S).group(1)
pathlib.Path("target/blood/example-expected.txt").write_text(shown, encoding="utf-8")
if code != pathlib.Path("blood/example/main.blood").read_text(encoding="utf-8"):
    sys.exit("ERROR: the Blood example program differs from blood/README.md")
PY_PAGE
blood_run build example.main -o "$PWD/target/blood/example-main"
target/blood/example-main > target/blood/example-actual.txt
cmp target/blood/example-expected.txt target/blood/example-actual.txt \
  || { echo 'ERROR: the Blood example output differs from blood/README.md' >&2; exit 1; }
echo 'Blood example: same as the page'

# Disposable tables must each fail with the specified line.
python3 -I - <<'PY'
import pathlib
import subprocess
import sys

base = pathlib.Path("target/blood")
lines = (base / "table.tsv").read_text().splitlines()
index = next(i for i, line in enumerate(lines) if line.startswith("Complex.add\t"))
fields = lines[index].split("\t")
flipped = fields[-1][:-1] + ("1" if fields[-1][-1] == "0" else "0")
variants = {
    "removed": lines[:index] + lines[index + 1 :],
    "duplicated": lines[: index + 1] + lines[index:],
    "changed": lines[:index] + ["\t".join(fields[:-1] + [flipped])] + lines[index + 1 :],
    "unknown": ["Unknown\t0"] + lines,
    "malformed": lines[:index] + ["Complex.add\tmalformed field"] + lines[index + 1 :],
    "absent": [line for line in lines if not line.startswith("Complex.add\t")],
}
for name, rows in variants.items():
    path = base / f"table-{name}.tsv"
    path.write_text("\n".join(rows) + "\n")
    run = subprocess.run([str(base / "check-main"), str(path)], capture_output=True, text=True)
    last = run.stdout.strip().splitlines()[-1:] or [""]
    if run.returncode == 0 or not last[0].startswith("ERROR: the Blood functions and the table"):
        sys.exit(f"ERROR: the {name} table was not rejected: {last[0]!r}")
    print(f"rejected {name} table: {last[0]}")
PY
echo 'Blood native package: ok'
