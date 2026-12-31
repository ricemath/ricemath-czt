import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';

// Given built C and wasm artifacts, run only the SVERIF binding regression.
const run = spawnSync('cargo', ['test', '--offline', '--test', 'sverif',
  'fresh_points_bindings_match_rust_and_oracle', '--', '--exact', '--nocapture'], {
  cwd: new URL('../../', import.meta.url), encoding: 'utf8', timeout: 55000,
});
assert.equal(run.status, 0, run.stdout + run.stderr);
assert.match(run.stdout, /1 passed; 0 failed; 0 ignored/);
console.log('SVERIF binding regression PASS');
