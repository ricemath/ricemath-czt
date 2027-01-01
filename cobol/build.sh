#!/usr/bin/env bash
# Build and run the COBOL tests and the example (GnuCOBOL 3 or later; no network).
# Usage: cobol/build.sh [output-dir]
# Build the C library first: cargo build --release --manifest-path capi/Cargo.toml
set -euo pipefail
cd "$(dirname "$0")/.."
OUT="${1:-target/cobol}"
LIB="target/release/libricemath_czt_capi.a"
command -v cobc >/dev/null 2>&1 || { echo "ERROR: required tool cobc (GnuCOBOL 3 or later) is not installed"; exit 1; }
[ -f "$LIB" ] || { echo "ERROR: $LIB is missing; build capi/ in release mode first"; exit 1; }
# cobc needs the C compiler that has the GMP headers: use the system one when it exists.
if [ -z "${COB_CC:-}" ] && [ -x /usr/bin/gcc ]; then export COB_CC=/usr/bin/gcc; fi
mkdir -p "$OUT"
CC_FLAGS="-x -free -Wall -Werror -fstatic-call -I cobol/copy"
# shellcheck disable=SC2086
cobc $CC_FLAGS -o "$OUT/test_binding" cobol/tests/test_binding.cob cobol/tests/oracle.c cobol/src/rm_czt_cobol.c -I capi/include "$LIB" -ldl -lpthread -lm
# shellcheck disable=SC2086
cobc $CC_FLAGS -o "$OUT/test_fixtures" cobol/tests/test_fixtures.cob cobol/src/rm_czt_cobol.c -I capi/include "$LIB" -ldl -lpthread -lm
# shellcheck disable=SC2086
cobc $CC_FLAGS -o "$OUT/test_fresh_extensions" cobol/tests/test_fresh_extensions.cob cobol/src/rm_czt_cobol.c -I capi/include "$LIB" -ldl -lpthread -lm
cobc $CC_FLAGS -o "$OUT/spectrum" cobol/examples/spectrum.cob "$LIB" -ldl -lpthread -lm
"$OUT/test_binding"
"$OUT/test_fixtures"
"$OUT/test_fresh_extensions"
"$OUT/spectrum"
