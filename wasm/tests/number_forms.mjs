import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { createCzt, CztError } from '../js/index.js';

const api = await createCzt(await readFile(new URL('../js/ricemath_czt.wasm', import.meta.url)));
// Given a rounded ratio form, when it gets an integer f64 cannot hold, then it refuses it.
assert.equal(typeof api.cztRatio, 'function');
assert.throws(() => api.cztRatio([1, 0], 9007199254740993n, 0n, 1), CztError);
console.log('WASM number forms PASS');
