import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

// Keep this check separate so the budget regression runs in less than a minute.
test('fixture budget order and affected property replays', () => {
  const run = spawnSync('cargo', ['test', '--offline', '--test', 'budget_order',
    '--test', 'properties', '--test', 'sverif'], {
    cwd: new URL('../../', import.meta.url), encoding: 'utf8', timeout: 55000,
  });
  assert.equal(run.status, 0, run.stdout + run.stderr);
  assert.match(run.stdout, /[1-9]\d* passed; 0 failed/);
  console.log(run.stdout);
});
