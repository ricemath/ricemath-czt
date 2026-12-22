import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { createCzt, CztError } from '../js/index.js';

// Given a built package, when loaded, then the documented example works.
const bytes = await readFile(new URL('../js/ricemath_czt.wasm', import.meta.url));
const api = await createCzt(bytes);
assert.deepEqual(Array.from(api.cztSpiral([1, 0, 1, 0], [1, 0], [0.5, 0], 3)),
  [2, 0, 1.5, 0, 1.25, 0]);
// Given rejected input, when called, then the exception carries Rust detail.
assert.throws(() => api.cztDirect([1, 0], NaN, 0, 2),
  e => e instanceof CztError && e.argument === 'start' && e.reason.length > 0);
console.log('WASM package example and error PASS');
