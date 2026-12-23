#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$HOME/.local/rlang/bin:$PATH"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

have() { command -v "$1" >/dev/null 2>&1 || { echo "SKIPPED: $1 is not installed"; return 1; }; }
step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C header matches the exports"
python3 -I tools/gen_capi.py --check

step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
elif have gcc; then
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  python3 -I tools/gen_capi.py --example target/release/doc-example
  gcc -std=c99 $W $C_INC target/release/doc-example/example.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/doc-example/example
  target/release/doc-example/example | diff - target/release/doc-example/example.out
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES; fi
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"; fi
for f in $JS_FILES; do if have node; then node --check "$f"; fi; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ] && have tsc; then tsc -p tools/lint/tsconfig.lint.json; fi
step "WebAssembly package, strict types and Node fixtures"
bash wasm/build.sh
tsc -p tools/lint/tsconfig.lint.json
tsc -p wasm/tests/tsconfig.json
node wasm/tests/package.mjs

step "Python lint v1"
if have ruff; then ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort); fi
step "Python package pyrmathczt (local build, no network)"
cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
cp target/release/libricemath_czt_capi.so python/pyrmathczt/ 2>/dev/null || true
if have ruff; then ruff check --config python/ruff.toml python; fi
if have mypy; then mypy --config-file python/pyproject.toml python/pyrmathczt; fi
python3 -I python/tests/test_czt.py
python3 -I python/tests/test_wheel_contract.py

step "R package ricemathczt (local build, testthat)"
if have Rscript; then
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  R_LIB="$(mktemp -d)"
  R CMD INSTALL --no-docs --library="$R_LIB" r >/dev/null
  RICEMATH_ROOT="$PWD" R_LIBS="$R_LIB" Rscript -e 'library(testthat); library(ricemathczt); test_dir("r/tests/testthat", reporter = "summary", stop_on_failure = TRUE)'
fi

step "Fortran module (fpm, both precisions and C comparisons)"
for tool in gfortran fpm; do
  command -v "$tool" >/dev/null 2>&1 || { echo "ERROR: required tool $tool is not installed"; exit 1; }
done
cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
(
  cd fortran
  F_LINK="-L$PWD/../target/release -Wl,-rpath,$PWD/../target/release"
  fpm test --compiler gfortran --profile debug --flag '-Wall -Wextra -Werror -fcheck=all' --c-flag '-std=c99 -Wall -Wextra -Werror -Wpedantic' --link-flag "$F_LINK"
  fpm run --example spectrum --compiler gfortran --profile debug --flag '-Wall -Wextra -Werror -fcheck=all' --c-flag '-std=c99 -Wall -Wextra -Werror -Wpedantic' --link-flag "$F_LINK"
)

step "Java package com.ricemath.czt (javac, tests, javadoc)"
for tool in javac java javadoc; do
  command -v "$tool" >/dev/null 2>&1 || { echo "ERROR: required tool $tool is not installed"; exit 1; }
done
cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
JAVA_OUT=target/java
mkdir -p "$JAVA_OUT/classes" "$JAVA_OUT/test" "$JAVA_OUT/doc"
javac --release 22 -Xlint:all -Werror -d "$JAVA_OUT/classes" $(find java/src/main/java -name '*.java' | sort)
javac --release 22 -Xlint:all -Werror -cp "$JAVA_OUT/classes" -d "$JAVA_OUT/test" $(find java/src/test/java -name '*.java' | sort)
java --enable-native-access=ALL-UNNAMED -Dricemath.czt.lib="$PWD/target/release/libricemath_czt_capi.so" -Drepo.root="$PWD" -cp "$JAVA_OUT/classes:$JAVA_OUT/test" CztTest
JAVADOC_LOG="$(javadoc -Xdoclint:all -d "$JAVA_OUT/doc" -sourcepath java/src/main/java com.ricemath.czt 2>&1)" || { echo "$JAVADOC_LOG"; exit 1; }
if printf '%s\n' "$JAVADOC_LOG" | grep -qi 'warning'; then printf '%s\n' "$JAVADOC_LOG"; exit 1; fi

step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
if rustup target list --installed 2>/dev/null | grep -qx thumbv7em-none-eabihf; then
  cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf
else
  echo "SKIPPED: rust target thumbv7em-none-eabihf is not installed on this host"
fi

PATH="$PATH:$HOME/perl5/bin"; export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
PERL_FILES="$(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) | sort)"

step "Perl: perl -c and podchecker (perl/)"
for f in $PERL_FILES; do perl -Iperl/lib -c "$f"; done
for f in $(find perl -type f -name '*.pm' | sort); do
  POD_OUT="$(podchecker -warnings -warnings "$f" 2>&1)" || { printf '%s\n' "$POD_OUT"; exit 1; }
  if printf '%s\n' "$POD_OUT" | grep -q '^\*\*\* \(ERROR\|WARNING\)'; then printf '%s\n' "$POD_OUT"; exit 1; fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
if grep -rnE '##[[:space:]]*no critic' perl --include='*.pm' --include='*.t' --include='*.pl' --include='Makefile.PL' \
  | grep -vE '##[[:space:]]*no critic[[:space:]]*\([A-Za-z:]+\)[[:space:]]+--[[:space:]]+[^[:space:]]'; then
  echo "a no critic line needs a named policy and a reason"; exit 1
fi
if command -v perlcritic >/dev/null 2>&1; then
  perlcritic --profile perl/.perlcriticrc $PERL_FILES
else
  echo "SKIPPED: perlcritic is not installed on this host"
fi

step "Perl: perltidy -st shows no change"
if command -v perltidy >/dev/null 2>&1; then
  for f in $PERL_FILES; do perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -; done
else
  echo "SKIPPED: perltidy is not installed on this host"
fi

step "Perl: tests under prove"
if ! perl -MFFI::Platypus=2.00 -e1 2>/dev/null; then
  echo "SKIPPED: perl module FFI::Platypus 2.00 is not installed on this host"
elif ! perl -MTest2::V0 -e1 2>/dev/null; then
  echo "SKIPPED: perl module Test2::V0 is not installed on this host"
else
  cargo build --offline --locked $J --release -p ricemath-czt-capi
  mkdir -p target/perl
  if [ -f wasm/examples/fixture_results.rs ]; then
    cargo run --offline --locked $J --quiet -p ricemath-czt-wasm --example fixture_results > target/perl/fixture_results.tsv
  else
    : > target/perl/fixture_results.tsv
  fi
  RICEMATH_CZT_LIB="$PWD/target/release/libricemath_czt_capi.so" RICEMATH_CZT_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t
fi

printf '\nGATE GREEN\n'
