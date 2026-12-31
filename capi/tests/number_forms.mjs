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
