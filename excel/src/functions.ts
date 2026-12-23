import { call, engine, excelError } from "./engine.ts";

const MAX_COUNT = 2 ** 31;

function count(name: string, value: number): number {
  if (!Number.isInteger(value) || value < 0 || value > MAX_COUNT) {
    throw excelError("#NUM!", `${name} must be a whole number from 0 to ${String(MAX_COUNT)}`);
  }
  return value;
}

function rows(values: Float64Array | Float32Array): number[][] {
  const out: number[][] = [];
  for (let i = 0; i + 1 < values.length; i += 2) {
    out.push([values[i] ?? 0, values[i + 1] ?? 0]);
  }
  return out;
}

/**
 * Defining sum of the chirp z-transform.
 * @customfunction DIRECT
 * @param x Complex samples as real and imaginary pairs, row by row.
 * @param start First frequency in cycles per sample, from -1 to 1.
 * @param step Frequency step in cycles per sample, from -1 to 1.
 * @param m Number of output points, a whole number.
 * @returns Two columns, real and imaginary, one row per output point.
 */
export function direct(x: number[][], start: number, step: number, m: number): number[][] {
  return call(() => rows(engine().f64.cztDirect(x.flat(), start, step, count("m", m))));
}

/**
 * Number of complex scratch items for the fast transform.
 * @customfunction SCRATCH_LEN
 * @param n Number of input samples, a whole number.
 * @param m Number of output points, a whole number.
 * @returns Item count as a number, or as digit text above 2^53. #NUM! when n or m is 0.
 */
export function scratchLen(n: number, m: number): number | string {
  return call(() => {
    const length = engine().f64.cztScratchLen(count("n", n), count("m", m));
    if (length === null) {
      throw excelError("#NUM!", "no value: n and m must be above 0");
    }
    return length > BigInt(Number.MAX_SAFE_INTEGER) ? length.toString() : Number(length);
  });
}

/**
 * Fast chirp z-transform.
 * @customfunction CZT
 * @param x Complex samples as real and imaginary pairs, row by row.
 * @param start First frequency in cycles per sample.
 * @param step Frequency step in cycles per sample.
 * @param m Number of output points, a whole number.
 * @returns Two columns, real and imaginary, one row per output point.
 */
export function czt(x: number[][], start: number, step: number, m: number): number[][] {
  return call(() => rows(engine().f64.czt(x.flat(), start, step, count("m", m))));
}

/**
 * Fast chirp z-transform of consecutive rows.
 * @customfunction CZT_BATCH
 * @param x Complex samples of all rows as real and imaginary pairs, row by row.
 * @param n Input row length in samples, a whole number.
 * @param start First frequency in cycles per sample.
 * @param step Frequency step in cycles per sample.
 * @param m Output row length in points, a whole number.
 * @returns Two columns, real and imaginary, all output rows one after the other.
 */
export function cztBatch(
  x: number[][],
  n: number,
  start: number,
  step: number,
  m: number,
): number[][] {
  return call(() =>
    rows(engine().f64.cztBatch(x.flat(), count("n", n), start, step, count("m", m))),
  );
}
