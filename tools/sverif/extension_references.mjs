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
