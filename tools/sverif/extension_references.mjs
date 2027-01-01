import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

const root = new URL('../../', import.meta.url);

// Given the stored fixture, regeneration must preserve every byte.
test('extension fixture is reproducible at 50 digits', () => {
  const run = spawnSync('python3', ['-I', 'tools/sverif/fresh_points.py', '--check'], {
    cwd: root, encoding: 'utf8', timeout: 55000,
  });
  assert.equal(run.status, 0, run.stdout + run.stderr);
  assert.match(run.stdout, /fresh points: byte replay PASS/);
});

function check(command, success) {
  const run = spawnSync('bash', ['-euc', command], {
    cwd: root, encoding: 'utf8', timeout: 55000,
    env: { ...process.env, RICEMATH_ROOT: new URL(root).pathname },
  });
  assert.equal(run.status, 0, run.stdout + run.stderr);
  assert.match(run.stdout, success);
  console.log(run.stdout);
}

// Given the built C library, every named boundary must read the independent rows.
test('Fortran variance and phase references', () => {
  check(`cd fortran
fpm test --target test_fresh_extensions --compiler gfortran --profile debug --flag '-Wall -Wextra -Werror -fcheck=all' --c-flag '-std=c99 -Wall -Wextra -Werror -Wpedantic' --link-flag "-L$PWD/../target/release -Wl,-rpath,$PWD/../target/release"`, /100 variance rows and 20 phase rows PASS against mpmath/);
});

test('COBOL variance and phase references', () => {
  check(`mkdir -p target/cobol
COB_CC=/usr/bin/gcc cobc -x -free -Wall -Werror -fstatic-call -I cobol/copy -o target/cobol/test_fresh_extensions cobol/tests/test_fresh_extensions.cob cobol/src/rm_czt_cobol.c -I capi/include target/release/libricemath_czt_capi.a -ldl -lpthread -lm
target/cobol/test_fresh_extensions`, /100 variance rows and .*20 phase rows PASS against mpmath/);
});

test('Java variance and phase references', () => {
  check(`mkdir -p target/java/classes target/java/test
javac --release 22 -Xlint:all -Werror -d target/java/classes $(find java/src/main/java -name '*.java' | sort)
javac --release 22 -Xlint:all -Werror -cp target/java/classes -d target/java/test $(find java/src/test/java -name '*.java' | sort)
RICEMATH_CZT_LIB="$PWD/target/release/libricemath_czt_capi.so" java --enable-native-access=ALL-UNNAMED -Drepo.root="$PWD" -cp target/java/classes:target/java/test CztTest`, /java tests passed/);
});

test('C# variance and phase references', () => {
  check(`dotnet build csharp/tests/RiceMath.Czt.Tests.csproj -c Release --nologo -warnaserror
RICEMATH_CZT_LIB="$PWD/target/release/libricemath_czt_capi.so" dotnet target/csharp/bin/RiceMath.Czt.Tests/Release/net10.0/RiceMath.Czt.Tests.dll "$PWD"`, /ALL TESTS PASSED/);
});

test('R variance and phase references', () => {
  check(`mkdir -p target/r-sverif
R CMD INSTALL --no-docs --library=target/r-sverif r
R_LIBS="$PWD/target/r-sverif" Rscript -e 'library(testthat); library(ricemathczt); test_file("r/tests/testthat/test-czt.R", reporter = "summary", stop_on_failure = TRUE)'`, /DONE/);
});

test('Perl variance and phase references', () => {
  check(`RICEMATH_CZT_LIB="$PWD/target/release/libricemath_czt_capi.so" prove -I perl/lib perl/t/00-dist.t perl/t/21-dist.t perl/t/40-fresh-extensions.t`, /Result: PASS/);
});

test('Ada variance and phase references in both precisions', () => {
  check(`export GPR_PROJECT_PATH="/usr/share/gpr\${GPR_PROJECT_PATH:+:$GPR_PROJECT_PATH}"
export RICEMATH_CZT_OBJ="$PWD/target/ada"
gprbuild -P ada/ricemath_czt.gpr -p -q
target/ada/test_runner`, /Failed Assertions: 0/);
});

// The Rust SVERIF target also reads the changed fixture.
test('existing Rust fixture consumers remain green', () => {
  check(`bash wasm/build.sh
cargo test --offline --test sverif`, /65 passed; 0 failed; 0 ignored/);
});
