#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$HOME/.local/rlang/bin:$PATH"
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then export PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"; fi
cd "$(dirname "$0")/.."
PWD_GATE="$PWD"
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "NOTICE matches compiled crate licence texts"
python3 -I tools/third_party_notices.py --check

step "each language folder has each function of the C header"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

have() { command -v "$1" >/dev/null 2>&1 || { echo "SKIPPED: $1 is not installed"; return 1; }; }
step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "sources and methods register (standard library only)"
python3 -I tools/bibliography.py --check
python3 -I tests/bibliography/test_bibliography.py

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
cp NOTICE LICENSE-MIT LICENSE-APACHE python/
if have ruff; then ruff check --config python/ruff.toml python; fi
if command -v mypy >/dev/null 2>&1; then mypy --config-file python/pyproject.toml python/pyrmathczt; else echo "FAILED: mypy is not installed"; exit 1; fi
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

step "COBOL (GnuCOBOL 3 or later: copybooks, fixtures, C comparisons, example)"
command -v cobc >/dev/null 2>&1 || { echo "ERROR: required tool cobc is not installed"; exit 1; }
COBC_MAJOR="$(cobc --version | sed -n '1s/.* \([0-9][0-9]*\)\..*/\1/p')"
[ "${COBC_MAJOR:-0}" -ge 3 ] || { echo "ERROR: cobc is GnuCOBOL $COBC_MAJOR; version 3 or later is required"; exit 1; }
cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
bash cobol/build.sh target/cobol

step "Java package com.ricemath.czt (javac, tests, javadoc)"
for tool in javac java javadoc; do
  command -v "$tool" >/dev/null 2>&1 || { echo "ERROR: required tool $tool is not installed"; exit 1; }
done
cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
JAVA_OUT=target/java
mkdir -p "$JAVA_OUT/classes" "$JAVA_OUT/test" "$JAVA_OUT/doc"
javac --release 22 -Xlint:all -Werror -d "$JAVA_OUT/classes" $(find java/src/main/java -name '*.java' | sort)
javac --release 22 -Xlint:all -Werror -cp "$JAVA_OUT/classes" -d "$JAVA_OUT/test" $(find java/src/test/java -name '*.java' | sort)
java -cp "$JAVA_OUT/classes:$JAVA_OUT/test" com.ricemath.czt.NativeTest
# Jar for this platform: classes plus native/<os>-<arch>/<file>. The replay runs from the jar alone.
case "$(uname -s)" in Darwin) JAR_OS=macos; JAR_EXT=dylib ;; *) JAR_OS=linux; JAR_EXT=so ;; esac
case "$(uname -m)" in arm64|aarch64) JAR_ARCH=aarch64 ;; *) JAR_ARCH=x86_64 ;; esac
command -v jar >/dev/null 2>&1 || { echo "ERROR: required tool jar is not installed"; exit 1; }
JAR_STAGE="$JAVA_OUT/jar-stage"
mkdir -p "$JAR_STAGE/native/$JAR_OS-$JAR_ARCH"
cp "target/release/libricemath_czt_capi.$JAR_EXT" "$JAR_STAGE/native/$JAR_OS-$JAR_ARCH/"
jar --create --file "$JAVA_OUT/ricemath-czt.jar" -C "$JAVA_OUT/classes" . -C "$JAR_STAGE" native
env -u RICEMATH_CZT_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH java --enable-native-access=ALL-UNNAMED -Drepo.root="$PWD" -cp "$JAVA_OUT/ricemath-czt.jar:$JAVA_OUT/test" CztTest
python3 -I java/check_pom.py "$PWD"
JAVADOC_LOG="$(javadoc -Xdoclint:all -d "$JAVA_OUT/doc" -sourcepath java/src/main/java com.ricemath.czt 2>&1)" || { echo "$JAVADOC_LOG"; exit 1; }
if printf '%s\n' "$JAVADOC_LOG" | grep -qi 'warning'; then printf '%s\n' "$JAVADOC_LOG"; exit 1; fi

step "C# assembly RiceMath.Czt (dotnet build, format, tests)"
command -v dotnet >/dev/null 2>&1 || { echo "ERROR: required tool dotnet is not installed"; exit 1; }
cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
case "$(uname -s)" in Darwin) CS_EXT=dylib ;; *) CS_EXT=so ;; esac
# The nuget.config of csharp/ lists no package source, so the restore needs no network.
dotnet build csharp/tests/RiceMath.Czt.Tests.csproj -c Release --nologo -warnaserror
dotnet format csharp/src/RiceMath.Czt.csproj --verify-no-changes --no-restore
dotnet format csharp/tests/RiceMath.Czt.Tests.csproj --verify-no-changes --no-restore
RICEMATH_CZT_LIB="$PWD/target/release/libricemath_czt_capi.$CS_EXT" dotnet target/csharp/bin/RiceMath.Czt.Tests/Release/net10.0/RiceMath.Czt.Tests.dll "$PWD"

step "C# NuGet package (dotnet pack, replay from the local package)"
CS_VERSION="$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)"
case "$(uname -s)" in Darwin) CS_OS=osx ;; *) CS_OS=linux ;; esac
case "$(uname -m)" in arm64|aarch64) CS_RID="$CS_OS-arm64" ;; *) CS_RID="$CS_OS-x64" ;; esac
CS_NATIVE="$PWD/target/nuget-native"
rm -rf "$CS_NATIVE" target/nuget target/nuget-cache
mkdir -p "$CS_NATIVE/runtimes/$CS_RID/native" target/nuget
cp "target/release/libricemath_czt_capi.$CS_EXT" "$CS_NATIVE/runtimes/$CS_RID/native/"
dotnet pack csharp/src/RiceMath.Czt.csproj -c Release --nologo -p:CztNativeRoot="$CS_NATIVE" -o target/nuget
test -s "target/nuget/RiceMath.Czt.$CS_VERSION.nupkg" || { echo "ERROR: package version is not $CS_VERSION"; exit 1; }
python3 -I - "target/nuget/RiceMath.Czt.$CS_VERSION.nupkg" "$CS_VERSION" "$CS_RID" "$CS_EXT" <<'PY'
import sys, zipfile, re
pkg, version, rid, ext = sys.argv[1:5]
z = zipfile.ZipFile(pkg)
names = z.namelist()
spec = z.read(next(n for n in names if n.endswith(".nuspec"))).decode()
for need in (f"<version>{version}</version>", "<id>RiceMath.Czt</id>", "<license type=\"expression\">MIT OR Apache-2.0</license>", "<readme>README.md</readme>", "https://github.com/ricemath/ricemath-czt", "https://ricemath.com"):
    assert need in spec, need
assert "<dependency " not in spec, "the package has a dependency"
assert f"runtimes/{rid}/native/libricemath_czt_capi.{ext}" in names, names
assert "README.md" in names
assert any(n.endswith("RiceMath.Czt.xml") for n in names), "no XML documentation"
PY
# Replay from the package alone: one local source, a private package cache, no library variable.
dotnet restore csharp/package-tests/RiceMath.Czt.PackageTests.csproj --source "$PWD/target/nuget" --packages "$PWD/target/nuget-cache" -p:CztVersion="$CS_VERSION" --nologo
dotnet build csharp/package-tests/RiceMath.Czt.PackageTests.csproj -c Release --no-restore --nologo -p:CztVersion="$CS_VERSION"
env -u RICEMATH_CZT_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH dotnet target/csharp/bin/RiceMath.Czt.PackageTests/Release/net10.0/RiceMath.Czt.PackageTests.dll "$PWD"

step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "crate package: unpack it and run its tests as a user gets them"
# The tests that read the repository or start python3, node or git are left out of the package
# (Cargo.toml include); they run in the steps of this gate. A thin PATH proves the package needs
# none of them.
PKG_TMP=$(python3 -I -c 'import tempfile; print(tempfile.mkdtemp(prefix="czt-package-"))')
PKG_BIN="$PKG_TMP/bin"
mkdir -p "$PKG_BIN" "$PKG_TMP/unpacked"
cargo package --no-verify --allow-dirty --offline $J
PKG_CRATES=(target/package/ricemath-czt-*.crate)
if [ "${#PKG_CRATES[@]}" -ne 1 ] || [ ! -f "${PKG_CRATES[0]}" ]; then echo "FAILED: expected exactly one .crate file"; exit 1; fi
python3 -I -c 'import sys, tarfile; tarfile.open(sys.argv[1]).extractall(sys.argv[2], filter="data")' "${PKG_CRATES[0]}" "$PKG_TMP/unpacked"
# TMPDIR is under target/, so the unpacked crate sits inside the checkout workspace. The unpacked
# manifest becomes its own workspace root; the .crate payload is not changed.
printf '\n[workspace]\n' >> "$PKG_TMP"/unpacked/ricemath-czt-*/Cargo.toml
for tool in cargo rustc cc gcc ld as ar; do
  tool_path=$(command -v "$tool" 2>/dev/null || true)
  if [ -n "$tool_path" ]; then ln -s "$tool_path" "$PKG_BIN/$tool"; fi
done
for tool in python3 node git; do
  printf '#!/bin/sh\necho "%s is not available in the package test" >&2\nexit 127\n' "$tool" > "$PKG_BIN/$tool"
  chmod +x "$PKG_BIN/$tool"
done
PKG_OUT="$PKG_TMP/test.out"
PKG_STATUS=0
(cd "$PKG_TMP"/unpacked/ricemath-czt-* && PATH="$PKG_BIN" CARGO_TARGET_DIR="$PWD_GATE/target/package-test" cargo test --offline) > "$PKG_OUT" 2>&1 || PKG_STATUS=$?
if [ "$PKG_STATUS" -ne 0 ]; then cat "$PKG_OUT"; fi
PKG_TOTAL=$(python3 -I -c 'import re, sys; print(sum(int(n) for n in re.findall(r"^test result: ok\. (\d+) passed", open(sys.argv[1]).read(), re.M)))' "$PKG_OUT")
python3 -I -c 'import shutil, sys; shutil.rmtree(sys.argv[1])' "$PKG_TMP"
if [ "$PKG_STATUS" -ne 0 ]; then echo "FAILED: the package tests failed"; exit 1; fi
echo "package tests passed: $PKG_TOTAL"
if [ "$PKG_TOTAL" -eq 0 ]; then echo "FAILED: no package test ran"; exit 1; fi

step "validation report is made again and matches docs/validation-report.json"
cargo run --offline --locked $J --quiet --example validation_report target/validation-report.json
cmp docs/validation-report.json target/validation-report.json

step "spec files cover every public function"
python3 -I tools/check_specs.py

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

JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"; PATH="$JS_TOOLS/node_modules/.bin:$PATH"
need() { command -v "$1" >/dev/null 2>&1 || { echo "FAILED: $1 is required and is not installed"; exit 1; }; }

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then need node; node excel/tools/addin.mjs functions-json --check; else echo "SKIPPED: excel/tools/addin.mjs does not exist yet"; fi

step "Excel: tsc --strict --noEmit"
need tsc
tsc -p excel/tsconfig.json --noEmit
if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
  tsc -p excel/tsconfig.json --noEmit --types node --typeRoots "$JS_TOOLS/node_modules/@types"
fi

step "Excel: eslint (typescript-eslint strict) and prettier --check"
need eslint
need prettier
[ -d "$JS_TOOLS/node_modules/typescript-eslint" ] || { echo "FAILED: typescript-eslint is required in $JS_TOOLS"; exit 1; }
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel
if grep -rnE 'eslint-disable' excel --include='*.ts' --include='*.mjs' | grep -vE 'eslint-disable-next-line [@a-z/-]+ -- .+'; then
  echo "FAILED: eslint-disable needs a rule and ' -- <reason>'"; exit 1
fi

step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then need node; node excel/tools/addin.mjs check-manifest; else echo "SKIPPED: excel/manifest.xml does not exist yet"; fi

step "Excel: custom functions under Node over the wasm module"
need node
RICEMATH_CZT_WASM="$PWD/wasm/js/ricemath_czt.wasm" RICEMATH_CZT_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts

step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then need tsc; node excel/tools/addin.mjs build target/excel/dist; else echo "SKIPPED: excel/tools/addin.mjs does not exist yet"; fi

export PATH="$PATH:$HOME/.local/go/bin:$HOME/.local/bin:$HOME/go/bin"
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=
have_go() {
  if command -v go >/dev/null 2>&1; then return 0; fi
  echo "SKIPPED: go is not installed; $1"
  return 1
}

if have_go "Go build and vet"; then
  step "Go: build, vet, standard library only (go/)"
  test ! -e go/go.sum
  ! grep -q '^require' go/go.mod
  (cd go && go build ./... && go vet ./...)
fi

if have_go "Go format check"; then
  step "Go: gofumpt -l and goimports -l print nothing"
  for tool in gofumpt goimports; do
    if ! command -v "$tool" >/dev/null 2>&1; then
      echo "SKIPPED: $tool is not installed"
    else
      out=$("$tool" -l go)
      if [ -n "$out" ]; then echo "FAILED: $tool lists:"; echo "$out"; exit 1; fi
    fi
  done
fi

if have_go "Go lint"; then
  step "Go: staticcheck and golangci-lint"
  if command -v staticcheck >/dev/null 2>&1; then (cd go && staticcheck ./...); else echo "SKIPPED: staticcheck is not installed"; fi
  if command -v golangci-lint >/dev/null 2>&1; then (cd go && golangci-lint run ./...); else echo "SKIPPED: golangci-lint is not installed"; fi
fi

if have_go "Go tests"; then
  step "Go: tests with the race detector, benchmarks once"
  if command -v cc >/dev/null 2>&1; then
    (cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
  else
    echo "SKIPPED: cc is not installed; Go race detector and cgo package"
    (cd go && CGO_ENABLED=0 go test -count=1 ./... && CGO_ENABLED=0 go test -run '^$' -bench . -benchtime 1x ./...)
  fi
fi

if have_go "Go cross builds"; then
  step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
  for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    goos=$(dirname "$pair")
    goarch=$(basename "$pair")
    (cd go && CGO_ENABLED=0 GOOS=$goos GOARCH=$goarch go build ./...)
  done
  (cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
fi

# Ada: every tool is required. A missing tool fails the gate with its name.
step "Ada: required tools"
for tool in gnat gprbuild gnatformat gnatcheck gnatprove; do
  command -v "$tool" >/dev/null 2>&1 || { echo "MISSING TOOL: $tool is required by the Ada steps" >&2; exit 1; }
done
ADA_GPR_PATH="${GPR_PROJECT_PATH:-}:/usr/share/gpr"
if ! (IFS=:; for d in $ADA_GPR_PATH; do [ -n "$d" ] && [ -f "$d/aunit.gpr" ] && exit 0; done; exit 1); then
  echo "MISSING TOOL: aunit (aunit.gpr) is required by the Ada steps" >&2
  exit 1
fi
export GPR_PROJECT_PATH="$ADA_GPR_PATH"
ADA_PRJ=ada/ricemath_czt.gpr
export RICEMATH_CZT_OBJ="$PWD/target/ada"

step "Ada: build, warnings are errors"
gprbuild -P "$ADA_PRJ" -p -q

step "Ada: gnatformat --check"
gnatformat -P "$ADA_PRJ" -U --check

step "Ada: gnatcheck"
GNATCHECK_OUT="$RICEMATH_CZT_OBJ/gnatcheck.out"
rm -f "$GNATCHECK_OUT"
if ! (cd ada && gnatcheck -q -P ricemath_czt.gpr -rules -from=gnatcheck.rules); then
  echo "gnatcheck found a rule violation; findings are in $GNATCHECK_OUT" >&2
  found=0
  if [ -f "$GNATCHECK_OUT" ]; then
    while IFS= read -r line; do
      echo "$line" >&2
      found=$((found + 1))
    done < <(grep -E '^[^[:space:]]+:[0-9]+:[0-9]+' "$GNATCHECK_OUT" || true)
  fi
  if [ "$found" -eq 0 ]; then
    echo "no finding with a file, line and column in: $GNATCHECK_OUT" >&2
    echo "(the file is missing or has no such line; gnatcheck output is above)" >&2
  fi
  exit 1
fi

step "Ada: gnatprove level 2 (silver) on the SPARK units"
gnatprove -P "$ADA_PRJ" --level=2 -j2 --report=fail

step "Ada: AUnit tests (Float and Long_Float)"
"$RICEMATH_CZT_OBJ/test_runner"

step "Ada: the build left the tree clean"
if git status --porcelain --ignored -- ada | grep -E '^(\?\?|!!) ' >/dev/null; then
  echo "the Ada build left files under ada/" >&2
  exit 1
fi

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_LIB="target/$XLL_TARGET/release/libricemath_czt_capi.a"
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -Werror -Icapi/include -Iexcel-xll/src"
xll_need() {
  command -v "$XLL_CC" >/dev/null 2>&1 || { echo "FAILED: $XLL_CC is required and is not installed"; exit 1; }
  rustup target list --installed 2>/dev/null | grep -qx "$XLL_TARGET" || { echo "FAILED: the Rust target $XLL_TARGET is required and is not installed"; exit 1; }
}

step "XLL: capi static library (windows-gnu)"
xll_need
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-czt-capi

step "XLL: cross build with -Werror"
xll_need
mkdir -p target/xll
NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-czt-capi --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p' | tail -n 1)
[ -n "$NATIVE" ] || NATIVE="-lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt"
$XLL_CC $XLL_FLAGS -shared -static-libgcc excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_czt.xll
$XLL_CC $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe

step "XLL: clang-tidy and cppcheck"
need clang-tidy
need cppcheck
MINGW_INC=$("$XLL_CC" -print-sysroot)/include
[ -d "$MINGW_INC" ] || MINGW_INC=/usr/x86_64-w64-mingw32/include
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -isystem "$MINGW_INC" -std=c11 -Icapi/include -Iexcel-xll/src
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c

step "XLL: UDF harness under wine"
need wine
export WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" XDG_RUNTIME_DIR="$PWD/target/xll/run"
mkdir -p "$XDG_RUNTIME_DIR" && chmod 700 "$XDG_RUNTIME_DIR"
cargo run --offline --locked --quiet -p ricemath-czt-wasm --example fixture_results > target/xll/fixture_results.txt
wine target/xll/harness.exe target/xll/ricemath_czt.xll target/xll/fixture_results.txt

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check

step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
need mh_style
need mh_lint
need mh_metric
if grep -rnE 'mh:ignore_style *($|[^ -])|mh:ignore_style *--? *$|pragma Justify\(([^,)]*)\) *;|pragma Justify\([^,]*, *"[^"]*" *\)' matlab --include='*.m'; then
  echo "FAILED: a lint exception has no reason"; exit 1
fi
mh_style matlab
mh_lint matlab
mh_metric --ci matlab

step "MATLAB: MEX gateway C lint"
need mkoctfile
need gcc
M_INC=$(mkoctfile -p OCTINCLUDEDIR)
M_FLAGS="-Icapi/include -Imatlab/src -Imatlab/generated -isystem $M_INC"
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla $M_FLAGS -c matlab/src/mex_core.c -o /dev/null
need clang-tidy
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_FLAGS
need cppcheck
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c

step "MATLAB: mkoctfile --mex build and Octave tests"
need octave
need mkoctfile
cargo build --offline --locked $J --release -p ricemath-czt-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -O2 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_czt_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_czt_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-czt-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_CZT_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"

step "user pages have the mark, the language line, the footer and release notes"
python3 -I tools/gen_pages.py --check
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi

step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi

step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi

step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

printf '\nGATE GREEN\n'
