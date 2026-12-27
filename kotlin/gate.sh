#!/usr/bin/env bash
# Gate of the Kotlin package: compile the Java and Kotlin sources, run the tests and the page example.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
for tool in javac java python3; do
  command -v "$tool" >/dev/null 2>&1 || { echo "ERROR: Kotlin: required tool $tool is not installed"; exit 1; }
done
KOTLINC_REAL="$(readlink -f "$(command -v kotlinc)")"
STDLIB="$(dirname "$KOTLINC_REAL")/../lib/kotlin-stdlib.jar"
[ -f "$STDLIB" ] || { echo "ERROR: Kotlin: kotlin-stdlib.jar is not in $(dirname "$KOTLINC_REAL")/../lib"; exit 1; }

cargo build --release --offline --locked -p ricemath-czt-capi
LIB="$PWD/target/release/libricemath_czt_capi.so"
[ -f "$LIB" ] || { echo "ERROR: Kotlin: $LIB was not built"; exit 1; }

# The replay data is the committed file tests/fixtures/values.tsv, the file that the Java replay reads.
# The Java step of tools/gate.sh writes no data, so no command runs here to make it.
OUT=target/kotlin
mkdir -p "$OUT/java" "$OUT/classes" "$OUT/example-src" "$OUT/example-classes"
javac --release 22 -d "$OUT/java" $(find java/src/main/java -name '*.java' | sort)
kotlinc -Werror -jvm-target 22 -cp "$OUT/java" -d "$OUT/classes" \
  $(find kotlin/src/main/kotlin kotlin/src/test/kotlin -name '*.kt' | sort)

CP="$OUT/classes:$OUT/java:$STDLIB"
run() {
  java --enable-native-access=ALL-UNNAMED -Dricemath.czt.lib="$LIB" -Drepo.root="$PWD" "$@"
}
for name in coverage replay errors page; do
  run -cp "$CP" TestMainKt "$name"
done

# The example and its output come from the page.
python3 -I - <<'PY'
import pathlib
import re

text = pathlib.Path("kotlin/README.md").read_text(encoding="utf-8")
section = text.split("\n## Example", 1)[1].split("\n## ", 1)[0]
code = re.search(r"```kotlin\n(.*?)```", section, re.S).group(1)
shown = re.search(r"```text\n(.*?)```", section, re.S).group(1)
out = pathlib.Path("target/kotlin")
(out / "example-src" / "Example.kt").write_text(code, encoding="utf-8")
(out / "example-expected.txt").write_text(shown, encoding="utf-8")
PY
kotlinc -Werror -jvm-target 22 -cp "$OUT/classes:$OUT/java" -d "$OUT/example-classes" "$OUT/example-src/Example.kt"
run -cp "$OUT/example-classes:$CP" ExampleKt > "$OUT/example-actual.txt"
diff -u "$OUT/example-expected.txt" "$OUT/example-actual.txt" || { echo "ERROR: Kotlin: the example output differs from the page"; exit 1; }
echo "Kotlin: tests and example passed"
