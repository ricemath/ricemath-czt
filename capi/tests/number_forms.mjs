// Run only the C number-form tests and the existing C regression tests.
import { spawnSync } from 'node:child_process';
import assert from 'node:assert/strict';
import test from 'node:test';

test('C number forms and existing C behavior', { timeout: 59000 }, () => {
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
    ['cargo', ['test', '--offline', '--locked', '-p', 'ricemath-czt',
      '--test', 'coverage_excel_xll', '--test', 'language_functions']],
  ]) {
    const run = spawnSync(program, args, { encoding: 'utf8', timeout: 58000 });
    assert.equal(run.status, 0, run.stdout + run.stderr);
    process.stdout.write(run.stdout);
  }
});
