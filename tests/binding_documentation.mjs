import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

// Run the normal binding entry points, each with a sub-minute bound.
function run(command, args) {
  const result = spawnSync(command, args, {
    cwd: new URL('../', import.meta.url), encoding: 'utf8', timeout: 55000,
  });
  assert.equal(result.status, 0, result.stdout + result.stderr);
  return result.stdout;
}

test('document name audit and negative controls', () => {
  assert.match(run('python3', ['-I', 'tools/check_document_names.py', '--self-test']), /document names: ok/);
});
test('normal C page test compares all three extracted examples', () => {
  assert.match(run('python3', ['-I', 'tools/check_c_page.py', 'target/release']), /3 programs/);
});
test('normal Python tests compare all three extracted examples', () => {
  run('python3', ['-I', 'python/tests/test_czt.py']);
});
test('normal Node package test compares all four extracted examples', () => {
  assert.match(run('node', ['wasm/tests/package.mjs']), /all four README blocks PASS/);
});
test('normal Go example tests', () => {
  run('go', ['-C', 'go', 'test', '-count=1', '-run', '^Example', './...']);
});
test('Rust document contract', () => {
  assert.match(run('cargo', ['test', '--offline', '--test', 'document_names']), /1 passed/);
});
