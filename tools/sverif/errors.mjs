import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { createCzt, CztError } from '../../wasm/js/index.js';

// Given the shared invalid calls, report the public wasm error kinds in both types.
const bytes = await readFile(new URL('../../wasm/js/ricemath_czt.wasm', import.meta.url));
const rows = [];
for (const precision of [32, 64]) {
  const api = await createCzt(bytes, precision);
  const calls = [
    () => api.czt([1, 0, 2, 0], NaN, 0, 2),
    () => api.czt([], 0, 0, 2),
    () => api.cztSpiral(Array.from({ length: 400 }, (_, i) => i % 2 === 0 ? 1 : 0),
      [1, 0], [1000, 0], 2),
  ];
  const kinds = [];
  for (const call of calls) {
    assert.throws(call, error => {
      assert.ok(error instanceof CztError);
      assert.ok(error.argument.length > 0 && error.reason.length > 0);
      kinds.push(error.kind);
      return true;
    });
  }
  // Scratch has no public parameter. A valid call exercises its internal allocation.
  assert.equal(api.czt([1, 0, 2, 0], 0, 0, 2).length, 4);
  rows.push([precision, ...kinds]);
}
console.log(JSON.stringify(rows));
