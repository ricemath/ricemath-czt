#!/usr/bin/env bash
# Gate of the Visual Basic package: build the example and the tests, run them, compare the page example.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
command -v python3 >/dev/null 2>&1 || { echo "ERROR: Visual Basic: required tool python3 is not installed"; exit 1; }

cargo build --release --offline --locked -p ricemath-czt-capi
case "$(uname -s)" in Darwin) EXT=dylib ;; *) EXT=so ;; esac
LIB="$PWD/target/release/libricemath_czt_capi.$EXT"
[ -f "$LIB" ] || { echo "ERROR: Visual Basic: $LIB was not built"; exit 1; }

# The replay data is the committed file tests/fixtures/values.tsv, the file that the C# replay reads.
# The C# step of tools/gate.sh writes no data, so no command runs here to make it.
OUT=target/vb
mkdir -p "$OUT/nosrc"
for project in vb/tests/RiceMath.Czt.Vb.Tests.vbproj vb/example/Example.vbproj; do
  dotnet build "$project" -c Release --nologo -warnaserror -p:RestoreSources="$PWD/$OUT/nosrc"
done

RICEMATH_CZT_LIB="$LIB" dotnet "$OUT/bin/RiceMath.Czt.Vb.Tests/Release/net10.0/RiceMath.Czt.Vb.Tests.dll" "$PWD"

# The example and its output come from the page.
python3 -I - <<'PY'
import pathlib
import re

text = pathlib.Path("vb/README.md").read_text(encoding="utf-8")
section = text.split("\n## Example", 1)[1].split("\n## ", 1)[0]
code = re.search(r"```vb\n(.*?)```", section, re.S).group(1)
shown = re.search(r"```text\n(.*?)```", section, re.S).group(1)
if code != pathlib.Path("vb/example/Program.vb").read_text(encoding="utf-8"):
    raise SystemExit("ERROR: Visual Basic: vb/example/Program.vb differs from the example of the page")
pathlib.Path("target/vb/example-expected.txt").write_text(shown, encoding="utf-8")
PY
RICEMATH_CZT_LIB="$LIB" dotnet "$OUT/bin/Example/Release/net10.0/Example.dll" > "$OUT/example-actual.txt"
diff -u "$OUT/example-expected.txt" "$OUT/example-actual.txt" || { echo "ERROR: Visual Basic: the example output differs from the page"; exit 1; }
echo "Visual Basic: tests and example passed"
