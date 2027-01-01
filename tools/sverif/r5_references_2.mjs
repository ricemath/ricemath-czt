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

test('both independent references', () => {
  replay('tools/sverif/extension_references_2.mjs', 'both independent');
});

test('PHP references', () => {
  replay('tools/sverif/extension_references_2.mjs', 'PHP');
});

test('Excel references', () => {
  replay('tools/sverif/extension_references_2.mjs', 'Excel');
});

test('wasm references', () => {
  replay('tools/sverif/extension_references_2.mjs', 'wasm');
});

test('Kotlin references', () => {
  replay('tools/sverif/extension_references_2.mjs', 'Kotlin');
});

test('Swift references', () => {
  replay('tools/sverif/extension_references_2.mjs', 'Swift');
});

test('VB references', () => {
  replay('tools/sverif/extension_references_2.mjs', 'VB');
});
