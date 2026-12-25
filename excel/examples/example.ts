import { readFileSync } from "node:fs";
import { createCzt } from "../../wasm/js/index.js";
import { setEngine } from "../src/engine.ts";
import {
  bandFrequencies,
  cztBatch,
  cztU,
  direct,
  frftInverse,
  scratchLen,
} from "../src/functions.ts";

const wasmPath = process.argv[2];
if (wasmPath === undefined || wasmPath === "") {
  throw new Error("usage: node --experimental-strip-types example.ts <wasm file>");
}
setEngine({ f64: await createCzt(readFileSync(wasmPath), 64) });

const samples = [
  [1, 0],
  [0.5, -0.25],
  [2, 1],
  [-1, 0.5],
];

/** Show a number with 12 significant digits, as a cell shows it. */
function cell(value: number | string): string {
  return typeof value === "number" ? String(Number(value.toPrecision(12))) : value;
}

/** Run one formula. A thrown Excel error becomes the text of the error cell. */
function show(formula: string, run: () => number | string): void {
  try {
    console.log(`${formula.padEnd(44)}${cell(run())}`);
  } catch (error) {
    console.log(`${formula.padEnd(44)}${error instanceof Error ? error.message : String(error)}`);
  }
}

show("=CZT.SCRATCH_LEN(4, 5)", () => scratchLen(4, 5));
show("=CZT.DIRECT(A1:B4, 0.1, 0.05, 3)", () => direct(samples, 0.1, 0.05, 3)[1]?.[0] ?? 0);
show(
  "=CZT.BAND_FREQUENCIES(0, 100, FALSE, 4)",
  () => bandFrequencies(0, 100, false, 4)[1]?.[0] ?? 0,
);
show("=CZT.CZT_U(A1:B4, 0.1, 0, 0.1, 2)", () => cztU(samples, 0.1, 0, 0.1, 2)[0]?.[0] ?? 0);
show("=CZT.FRFT_INVERSE(A1:B4)", () => frftInverse(samples)[0]?.[0] ?? 0);
show("=CZT.DIRECT(A1:B4, 0.1, 0.05, 1.5)", () => direct(samples, 0.1, 0.05, 1.5)[0]?.[0] ?? 0);
show(
  "=CZT.CZT_BATCH(A1:B4, 3, 0.1, 0.05, 2)",
  () => cztBatch(samples, 3, 0.1, 0.05, 2)[0]?.[0] ?? 0,
);
