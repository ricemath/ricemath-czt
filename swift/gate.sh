#!/usr/bin/env bash
# Gate of the Swift package: build the C library, run the XCTest tests, then run the page example.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
command -v python3 >/dev/null 2>&1 || { echo "ERROR: Swift: required tool python3 is not installed"; exit 1; }

cargo build --release --offline --locked -p ricemath-czt-capi
LIB_DIR="$PWD/target/release"
[ -f "$LIB_DIR/libricemath_czt_capi.so" ] || { echo "ERROR: Swift: $LIB_DIR/libricemath_czt_capi.so was not built"; exit 1; }

# The replay data is the committed file tests/fixtures/values.tsv, the file that the Java replay reads.
# The Java step of tools/gate.sh writes no data, so no command runs here to make it.
OUT="$PWD/target/swift"
mkdir -p "$OUT"
FLAGS=(--package-path swift --scratch-path "$OUT" -Xswiftc -warnings-as-errors
  -Xlinker -L -Xlinker "$LIB_DIR" -Xlinker -rpath -Xlinker "$LIB_DIR")

LOG="$OUT/test.log"
swift test "${FLAGS[@]}" 2>&1 | tee "$LOG"
if grep -q "skipped" "$LOG"; then echo "ERROR: Swift: a test was skipped"; exit 1; fi
COUNT="$(grep -E 'Executed [0-9]+ tests?, with' "$LOG" | tail -n 1 | sed -E 's/.*Executed ([0-9]+) tests?.*/\1/')"
if [ -z "$COUNT" ] || [ "$COUNT" -lt 1 ]; then echo "ERROR: Swift: no XCTest test ran"; exit 1; fi
grep -E 'Executed [0-9]+ tests?, with 0 failures' "$LOG" | tail -n 1 >/dev/null \
  || { echo "ERROR: Swift: the XCTest run has failures"; exit 1; }
echo "Swift: $COUNT XCTest tests ran"

# The example and its output come from the page.
python3 -I - <<'PY'
import pathlib
import re

text = pathlib.Path("swift/README.md").read_text(encoding="utf-8")
section = text.split("\n## Example", 1)[1].split("\n## ", 1)[0]
code = re.search(r"```swift\n(.*?)```", section, re.S).group(1)
shown = re.search(r"```text\n(.*?)```", section, re.S).group(1)
out = pathlib.Path("target/swift")
(out / "example-page.swift").write_text(code, encoding="utf-8")
(out / "example-expected.txt").write_text(shown, encoding="utf-8")
PY
diff -u "$OUT/example-page.swift" swift/Sources/RiceMathCztExample/main.swift \
  || { echo "ERROR: Swift: the example program differs from the page"; exit 1; }
swift build "${FLAGS[@]}" --product RiceMathCztExample
"$OUT/debug/RiceMathCztExample" > "$OUT/example-actual.txt"
diff -u "$OUT/example-expected.txt" "$OUT/example-actual.txt" \
  || { echo "ERROR: Swift: the example output differs from the page"; exit 1; }
echo "Swift: tests and example passed"
