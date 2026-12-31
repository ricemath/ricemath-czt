// Run only the C number-form tests and the existing C regression tests.
import { spawnSync } from 'node:child_process';
import { mkdirSync, readdirSync } from 'node:fs';
import assert from 'node:assert/strict';
import test from 'node:test';

test('C form generators and user pages are current', { timeout: 59000 }, () => {
  for (const args of [
    ['-I', 'tools/gen_capi_forms.py', '--check'],
    ['-I', 'tools/gen_capi_form_tests.py', '--check'],
    ['-I', 'tools/gen_pages.py', '--check'],
  ]) {
    const run = spawnSync('python3', args, { encoding: 'utf8', timeout: 15000 });
    assert.equal(run.status, 0, run.stdout + run.stderr);
  }
});

test('C number forms and existing C behavior', { timeout: 59000 }, () => {
  const build = spawnSync('cargo', ['build', '--offline', '--locked', '-p',
    'ricemath-czt-capi'], { encoding: 'utf8', timeout: 20000 });
  assert.equal(build.status, 0, build.stdout + build.stderr);
  const run = spawnSync('cargo', [
    'test', '--offline', '--locked', '-p', 'ricemath-czt-capi',
    '--test', 'number_forms', '--test', 'form_examples',
    '--test', 'fixtures', '--test', 'extensions', '--test', 'contract',
  ], { encoding: 'utf8', timeout: 58000 });
  assert.equal(run.status, 0, run.stdout + run.stderr);
  process.stdout.write(run.stdout);
});

test('Language coverage includes explicit form exceptions', { timeout: 59000 }, () => {
  for (const [program, args] of [
    ['python3', ['-I', 'tools/check_language_functions.py']],
    ['python3', ['-I', 'tools/gen_php.py', '--check']],
    ['python3', ['-I', 'tools/matlab/gen_mex.py', '--check']],
    ['php', ['php/tests/coverage.php']],
    ['prove', ['-I', 'perl/lib', 'perl/t/30-coverage.t']],
    ['node', ['--experimental-strip-types', '--test', 'excel/tests/coverage.test.ts']],
    ['node', ['--test', 'excel-xll/tests/coverage.test.mjs']],
    ['cargo', ['test', '--offline', '--locked', '-p', 'ricemath-czt',
      '--test', 'api_names', '--test', 'coverage_excel_xll',
      '--test', 'language_functions']],
  ]) {
    const run = spawnSync(program, args, { encoding: 'utf8', timeout: 58000 });
    assert.equal(run.status, 0, run.stdout + run.stderr);
    process.stdout.write(run.stdout);
  }
});

test('Kotlin coverage of the C header', { timeout: 59000 }, () => {
  const sources = (folder, suffix) => readdirSync(folder, { withFileTypes: true })
    .flatMap(entry => entry.isDirectory() ? sources(folder + '/' + entry.name, suffix)
      : entry.name.endsWith(suffix) ? [folder + '/' + entry.name] : []);
  mkdirSync('target/c-form-java', { recursive: true });
  mkdirSync('target/c-form-kotlin', { recursive: true });
  for (const [program, args] of [
    ['javac', ['--release', '22', '-d', 'target/c-form-java', ...sources('java/src', '.java')]],
    ['kotlinc', ['-Werror', '-jvm-target', '22', '-cp', 'target/c-form-java',
      '-d', 'target/c-form-kotlin', ...sources('kotlin/src', '.kt')]],
  ]) {
    const build = spawnSync(program, args, { encoding: 'utf8', timeout: 25000 });
    assert.equal(build.status, 0, build.stdout + build.stderr);
  }
  const run = spawnSync('kotlin', [
    '-J-Drepo.root=' + process.cwd(), '-cp', 'target/c-form-java:target/c-form-kotlin',
    'TestMainKt', 'coverage',
  ], { encoding: 'utf8', timeout: 58000 });
  assert.equal(run.status, 0, run.stdout + run.stderr);
  process.stdout.write(run.stdout);
});

test('Swift coverage of the C header', { timeout: 59000 }, () => {
  const directory = process.cwd() + '/target/debug';
  const run = spawnSync('swift', [
    'test', '--package-path', 'swift', '--scratch-path', 'target/c-form-swift',
    '-Xlinker', '-L', '-Xlinker', directory,
    '-Xlinker', '-rpath', '-Xlinker', directory, '--filter', 'CoverageTests',
  ], { encoding: 'utf8', timeout: 58000 });
  assert.equal(run.status, 0, run.stdout + run.stderr);
  process.stdout.write(run.stdout);
});


test('Java regression and coverage of the C header', { timeout: 59000 }, () => {
  const run = spawnSync('java', [
    '--enable-native-access=ALL-UNNAMED', '-Drepo.root=' + process.cwd(),
    '-Dricemath.czt.lib=' + process.cwd() + '/target/debug/libricemath_czt_capi.so',
    '-cp', 'target/c-form-java', 'CztTest',
  ], { encoding: 'utf8', timeout: 58000 });
  assert.equal(run.status, 0, run.stdout + run.stderr);
  process.stdout.write(run.stdout);
});

test('C# regression and coverage of the C header', { timeout: 59000 }, () => {
  const build = spawnSync('dotnet', [
    'build', 'csharp/tests/RiceMath.Czt.Tests.csproj', '-c', 'Release',
    '--nologo', '-warnaserror',
  ], { encoding: 'utf8', timeout: 40000 });
  assert.equal(build.status, 0, build.stdout + build.stderr);
  const run = spawnSync('dotnet', [
    'target/csharp/bin/RiceMath.Czt.Tests/Release/net10.0/RiceMath.Czt.Tests.dll',
    process.cwd(),
  ], {
    encoding: 'utf8', timeout: 15000,
    env: { ...process.env,
      RICEMATH_CZT_LIB: process.cwd() + '/target/debug/libricemath_czt_capi.so' },
  });
  assert.equal(run.status, 0, run.stdout + run.stderr);
  process.stdout.write(run.stdout);
});
