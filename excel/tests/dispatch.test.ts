import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { createCzt } from "../../wasm/js/index.js";
import { call, engine, setEngine } from "../src/engine.ts";
import { czt, cztBatch, direct, scratchLen } from "../src/functions.ts";

// The engine check runs before setEngine is called.
void test("engine() before setEngine throws", () => {
  assert.throws(() => engine(), /setEngine/);
});

const wasmPath = process.env.RICEMATH_CZT_WASM;
if (wasmPath === undefined || wasmPath === "") {
  throw new Error("RICEMATH_CZT_WASM is not set");
}
const api = await createCzt(readFileSync(wasmPath), 64);
setEngine({ f64: api });

const x = [
  [1, 0],
  [0.5, -0.25],
  [2, 1],
  [-1, 0.5],
];
const flat = x.flat();

function pairs(v: Float64Array | Float32Array): number[][] {
  const out: number[][] = [];
  for (let i = 0; i < v.length; i += 2) {
    out.push([v[i] ?? 0, v[i + 1] ?? 0]);
  }
  return out;
}

function bits(v: number[][]): string[] {
  return v.flat().map((n) => {
    const b = new DataView(new ArrayBuffer(8));
    b.setFloat64(0, n);
    return b.getBigUint64(0).toString(16);
  });
}

void test("DIRECT equals the wrapper bit for bit", () => {
  assert.deepEqual(bits(direct(x, 0.1, 0.05, 5)), bits(pairs(api.cztDirect(flat, 0.1, 0.05, 5))));
});

void test("CZT equals the wrapper bit for bit", () => {
  assert.deepEqual(bits(czt(x, 0.1, 0.05, 5)), bits(pairs(api.czt(flat, 0.1, 0.05, 5))));
});

void test("CZT_BATCH equals the wrapper bit for bit", () => {
  const expected = pairs(api.cztBatch(flat, 2, 0.1, 0.05, 3));
  assert.deepEqual(bits(cztBatch(x, 2, 0.1, 0.05, 3)), bits(expected));
});

void test("SCRATCH_LEN equals the wrapper", () => {
  const expected = api.cztScratchLen(4, 5);
  assert.equal(scratchLen(4, 5), Number(expected));
});

void test("invalid input throws #NUM! naming the input", () => {
  assert.throws(() => direct(x, 0.1, 0.05, 1.5), /#NUM!.*m/);
  assert.throws(() => scratchLen(0, 5), /#NUM!/);
  assert.throws(() => direct(x, Number.NaN, 0.05, 3), /#NUM!/);
});

void test("other exceptions pass through call", () => {
  assert.throws(
    () =>
      call(() => {
        throw new TypeError("plain");
      }),
    TypeError,
  );
});
