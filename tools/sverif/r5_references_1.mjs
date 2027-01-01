import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

// Split existing verification targets to keep each runner call below two minutes.
function replay(file, pattern) {
  const env = { ...process.env };
  delete env.NODE_TEST_CONTEXT;
  const run = spawnSync(process.execPath,
    ['--test', '--test-name-pattern=' + pattern, file], {
      cwd: new URL('../../', import.meta.url), encoding: 'utf8', timeout: 55000,
      env,
    });
  assert.equal(run.status, 0, run.stdout + run.stderr);
  assert.match(run.stdout, /# pass [1-9]/);
  assert.match(run.stdout, /# fail 0/);
  console.log(run.stdout);
}

test('R5 independent reference group 1', () => {
  replay('tools/sverif/extension_references.mjs', 'extension fixture|Fortran|COBOL|Java');
});

test('R5 independent reference group 2', () => {
  replay('tools/sverif/extension_references.mjs', 'C#|R variance|Perl|Ada');
});
