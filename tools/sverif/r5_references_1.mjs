import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

// Run each existing reference check in its own bounded child test process.
function replay(file, pattern) {
  const env = { ...process.env };
  delete env.NODE_TEST_CONTEXT;
  const run = spawnSync(process.execPath,
    ['--test', '--test-name-pattern=' + pattern, file], {
      cwd: new URL('../../', import.meta.url), encoding: 'utf8', timeout: 55000, env,
    });
  assert.equal(run.status, 0, (run.stdout + run.stderr).slice(0, 2200));
  assert.match(run.stdout, /# pass 1\b/);
  assert.match(run.stdout, /# fail 0/);
  console.log(pattern + ': PASS');
}

test('extension fixture references', () => {
  replay('tools/sverif/extension_references.mjs', 'extension fixture');
});

test('Fortran references', () => {
  replay('tools/sverif/extension_references.mjs', 'Fortran');
});

test('COBOL references', () => {
  replay('tools/sverif/extension_references.mjs', 'COBOL');
});

test('Java references', () => {
  replay('tools/sverif/extension_references.mjs', 'Java');
});

test('C# references', () => {
  replay('tools/sverif/extension_references.mjs', 'C#');
});

test('R variance references', () => {
  replay('tools/sverif/extension_references.mjs', 'R variance');
});

test('Perl references', () => {
  replay('tools/sverif/extension_references.mjs', 'Perl');
});

test('Ada references', () => {
  replay('tools/sverif/extension_references.mjs', 'Ada');
});
