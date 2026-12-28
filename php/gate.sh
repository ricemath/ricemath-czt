#!/usr/bin/env bash
# Gate of the PHP package: generator check, syntax, tests and the example of the page.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || { echo "ERROR: PHP is older than 8.2: $(php -r 'echo PHP_VERSION;')"; exit 1; }
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || { echo "ERROR: the PHP extension ffi is not loaded"; exit 1; }

echo "PHP $(php -r 'echo PHP_VERSION;')"
python3 -I tools/gen_php.py --check

cargo build --release --offline --locked -p ricemath-czt-capi
case "$(uname -s)" in
  Darwin) LIB_FILE=libricemath_czt_capi.dylib ;;
  MINGW*|MSYS*|CYGWIN*) LIB_FILE=ricemath_czt_capi.dll ;;
  *) LIB_FILE=libricemath_czt_capi.so ;;
esac
export RICEMATH_CZT_LIB="$PWD/target/release/$LIB_FILE"
[ -f "$RICEMATH_CZT_LIB" ] || { echo "ERROR: the C library was not built: $RICEMATH_CZT_LIB"; exit 1; }

# The replay data is the committed file tests/fixtures/values.tsv, as in the Java step of tools/gate.sh.
mkdir -p target/php

find php/src php/tests -name '*.php' | sort | while read -r file; do php -l "$file" >/dev/null; done

for test in coverage replay errors loader page; do
  echo "php/tests/$test.php"
  php -d ffi.enable=1 "php/tests/$test.php"
done
echo "PHP gate: ok"
