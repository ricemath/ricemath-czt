import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

function check(command, expected) {
  const run = spawnSync('bash', ['-euc', command], {
    cwd: new URL('../../', import.meta.url), encoding: 'utf8', timeout: 55000,
  });
  assert.equal(run.status, 0, run.stdout + run.stderr);
  assert.match(run.stdout, expected);
  console.log(run.stdout);
}

test('both independent fixtures reproduce every byte', () => {
  check('python3 -I tools/sverif/fresh_points.py --check', /byte replay PASS/);
  check('python3 -I tools/sverif/scalar_extensions.py --check', /byte replay PASS/);
});

test('PHP independent extensions', () => {
  check('RICEMATH_CZT_LIB="$PWD/target/release/libricemath_czt_capi.so" php -d ffi.enable=1 php/tests/fresh_extensions.php', /independent extensions PASS/);
});

test('Excel independent extensions', () => {
  check('RICEMATH_CZT_WASM="$PWD/wasm/js/ricemath_czt.wasm" node --experimental-strip-types --test excel/tests/extensions.test.ts', /pass 1/);
});

test('wasm independent phase', () => {
  check('node wasm/tests/package.mjs', /WASM independent phase references PASS/);
});
