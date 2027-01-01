import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

function check(command, expected) {
  const env = { ...process.env };
  delete env.NODE_TEST_CONTEXT;
  const run = spawnSync('bash', ['-euc', command], {
    cwd: new URL('../../', import.meta.url), encoding: 'utf8', timeout: 55000, env,
  });
  assert.equal(run.status, 0, (run.stdout + run.stderr).slice(-1800));
  assert.match(run.stdout, expected);
  console.log(run.stdout.trim().split("\n").slice(-2).join("\n"));
}

test('both independent fixtures reproduce every byte', () => {
  check('python3 -I tools/sverif/fresh_points.py --check', /byte replay PASS/);
  check('python3 -I tools/sverif/scalar_extensions.py --check', /byte replay PASS/);
});

test('PHP independent extensions', () => {
  check('RICEMATH_CZT_LIB="$PWD/target/release/libricemath_czt_capi.so" php -d ffi.enable=1 php/tests/fresh_extensions.php', /independent extensions PASS/);
});

test('Excel independent extensions', () => {
  check('RICEMATH_CZT_WASM="$PWD/wasm/js/ricemath_czt.wasm" node --experimental-strip-types --test excel/tests/extensions.test.ts', /pass 1/);
});

test('wasm independent phase', () => {
  check('node wasm/tests/package.mjs', /WASM independent phase references PASS/);
});

test('Kotlin independent extensions', () => {
  check(`mkdir -p target/kotlin/java target/kotlin/classes
javac --release 22 -Xlint:all -Werror -d target/kotlin/java $(find java/src/main/java -name '*.java' | sort)
kotlinc -Werror -jvm-target 22 -cp target/kotlin/java -d target/kotlin/classes $(find kotlin/src/main/kotlin kotlin/src/test/kotlin -name '*.kt' | sort)
KOTLINC_REAL="$(readlink -f "$(command -v kotlinc)")"
STDLIB="$(dirname "$KOTLINC_REAL")/../lib/kotlin-stdlib.jar"
java --enable-native-access=ALL-UNNAMED -Dricemath.czt.lib="$PWD/target/release/libricemath_czt_capi.so" -Drepo.root="$PWD" -cp "target/kotlin/classes:target/kotlin/java:$STDLIB" TestMainKt replay`, /Kotlin independent extensions PASS/);
});

test('Swift independent extensions', () => {
  check(`swift test --package-path swift --scratch-path target/swift -Xswiftc -warnings-as-errors -Xlinker -L -Xlinker "$PWD/target/release" -Xlinker -rpath -Xlinker "$PWD/target/release"`, /Executed [1-9][0-9]* tests?, with 0 failures/);
});

test('VB independent extensions', () => {
  check(`dotnet build vb/tests/RiceMath.Czt.Vb.Tests.vbproj -c Release --nologo -warnaserror
RICEMATH_CZT_LIB="$PWD/target/release/libricemath_czt_capi.so" dotnet target/vb/bin/RiceMath.Czt.Vb.Tests/Release/net10.0/RiceMath.Czt.Vb.Tests.dll "$PWD"`, /ok   independent extensions/);
});

test('MATLAB MEX independent extensions through Octave', () => {
  check(`mkdir -p target/matlab
CFLAGS="-std=c99 -O2 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_czt_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_czt_mex.mex
octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); [n, total] = test('test_fresh_extensions', 'verbose'); assert(total == 1 && n == total); disp('MEX independent extensions PASS');"`, /MEX independent extensions PASS/);
});

test('XLL independent extensions under Wine', () => {
  check(`mkdir -p target/xll
XLL_LIB=target/x86_64-pc-windows-gnu/release/libricemath_czt_capi.a
NATIVE=$(cargo rustc --offline --locked --release --target x86_64-pc-windows-gnu -p ricemath-czt-capi --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p' | tail -n 1)
[ -n "$NATIVE" ]
FLAGS='-std=c11 -O2 -Wall -Wextra -Wpedantic -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -Werror -Icapi/include -Iexcel-xll/src'
x86_64-w64-mingw32-gcc $FLAGS -shared -static-libgcc excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_czt.xll
x86_64-w64-mingw32-gcc $FLAGS -static-libgcc excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
WINEPREFIX="\${WINEPREFIX:-$PWD/target/xll/wine}" WINEDEBUG=-all timeout --kill-after=2s 40s wine target/xll/harness.exe target/xll/ricemath_czt.xll`, /harness: [0-9]+ rows registered, 0 failures/);
});
