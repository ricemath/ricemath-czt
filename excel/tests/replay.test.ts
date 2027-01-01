import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { createCzt } from "../../wasm/js/index.js";
import { setEngine } from "../src/engine.ts";
import * as fns from "../src/functions.ts";
import { bits, readFixtures, list } from "./lib/fixtures.ts";

const wasmPath = process.env.RICEMATH_CZT_WASM;
if (wasmPath === undefined || wasmPath === "") {
  throw new Error("RICEMATH_CZT_WASM is not set");
}
const api = await createCzt(readFileSync(wasmPath), 64);
setEngine({ f64: api });

const EPS = Number.EPSILON;

/** Wrapper members that have no custom function. The list is exact. */
// F32 forms use the single precision engine. Sheet cells use f64.
// Ratio and I64 scalar inputs need bigint values, which sheet cells cannot hold.
const UNBOUND = [
  "complex",
  "frftF32",
  "frftUF32",
  "frftRatio",
  "frftI64",
  "frftInverseF32",
  "dtftBandF32",
  "dtftBandUF32",
  "cztDirectF32",
  "cztDirectRatio",
  "cztDirectI64",
  "cztF32",
  "cztUF32",
  "cztRatio",
  "cztI64",
  "cztBatchF32",
  "cztBatchRatio",
  "cztBatchI64",
  "cztSpiralF32",
  "amplitudePhaseUF32",
  "bandFrequenciesF32",
  "zoomFftF32",
  "zoomFftUF32",
  "zoomFftRatio",
  "zoomFftI64",
];

/** Wrapper member to custom function. */
const BOUND: Record<string, string> = {
  cztDirect: "direct",
  czt: "czt",
  cztU: "cztU",
  frft: "frft",
  frftU: "frftU",
  frftInverse: "frftInverse",
  dtftBand: "dtftBand",
  dtftBandU: "dtftBandU",
  cztBatch: "cztBatch",
  amplitudePhaseU: "amplitudePhaseU",
  cztScratchLen: "scratchLen",
  cztSpiral: "cztSpiral",
  zoomFft: "zoomFft",
  zoomFftU: "zoomFftU",
  bandFrequencies: "bandFrequencies",
};

function flat(rows: number[][]): number[] {
  return rows.flat();
}

function pairsOf(values: number[]): number[][] {
  const out: number[][] = [];
  for (let i = 0; i < values.length; i += 2) {
    out.push([values[i] ?? 0, values[i + 1] ?? 0]);
  }
  return out;
}

function sameBits(got: number[], want: ArrayLike<number>): void {
  assert.deepEqual(got.map(bits), Array.from(want, bits));
}

function close(got: number[], want: number[], limit: number): void {
  assert.equal(got.length, want.length);
  got.forEach((g, i) => {
    assert.ok(
      Math.abs(g - (want[i] ?? 0)) <= limit,
      `${String(g)} ${String(want[i])} ${String(limit)}`,
    );
  });
}

const fixtures = readFixtures(new URL("../../tests/fixtures/values.tsv", import.meta.url).pathname);

void test("every wrapper member has one custom function or is in the exact unbound list", () => {
  const members = Object.keys(api).filter(
    (k) => typeof (api as unknown as Record<string, unknown>)[k] === "function",
  );
  const missing = members.filter((m) => !(m in BOUND) && !UNBOUND.includes(m));
  assert.deepEqual(missing, [], `no custom function for member: ${missing.join(", ")}`);
  for (const member of UNBOUND) {
    assert.ok(members.includes(member), `${member} left the wrapper: update the list`);
  }
  for (const [member, name] of Object.entries(BOUND)) {
    assert.ok(members.includes(member), `${member} is not a wrapper member`);
    assert.equal(
      typeof (fns as Record<string, unknown>)[name],
      "function",
      `no custom function for ${member}`,
    );
  }
});

type Row = (typeof fixtures)[number];

function num(row: Row, i: number): number {
  return Number(row.args[i]);
}

function replayCzt(row: Row): void {
  const x = list(row.args[3] ?? "");
  const [start, step, m] = [num(row, 0), num(row, 1), num(row, 2)];
  const got = flat(fns.czt(pairsOf(x), start, step, m));
  sameBits(got, api.czt(x, start, step, m));
  close(got, row.value, 16 * (x.length / 2 + 1) * EPS * row.scale);
}

function replaySpiral(row: Row): void {
  const x = list(row.args[5] ?? "");
  const a = [num(row, 0), num(row, 1)];
  const w = [num(row, 2), num(row, 3)];
  const m = num(row, 4);
  const got = flat(fns.cztSpiral(pairsOf(x), [a], [w], m));
  sameBits(got, api.cztSpiral(x, a, w, m));
  close(got, row.value, 16 * (x.length / 2) * (m + 1) * EPS * row.scale);
}

function replayZoom(row: Row): void {
  const x = list(row.args[5] ?? "").filter((_, i) => i % 2 === 0);
  const [low, high, rate, m] = [num(row, 0), num(row, 1), num(row, 2), num(row, 3)];
  const include = row.args[4] === "1";
  const got = flat(
    fns.zoomFft(
      x.map((v) => [v]),
      low,
      high,
      rate,
      include,
      m,
    ),
  );
  sameBits(got, api.zoomFft(x, low, high, rate, include, m));
  close(got, row.value, 32 * (x.length + 1) * EPS * row.scale);
}

function replayFrequencies(row: Row): void {
  const [low, high, m] = [num(row, 0), num(row, 1), num(row, 2)];
  const include = row.args[3] === "1";
  const got = flat(fns.bandFrequencies(low, high, include, m));
  sameBits(got, api.bandFrequencies(low, high, include, m));
  close(got, row.value, 4 * EPS * high);
}

const REPLAYS: Record<string, (row: Row) => void> = {
  czt: replayCzt,
  czt_spiral: replaySpiral,
  zoom_fft: replayZoom,
  band_frequencies: replayFrequencies,
};

void test("every fixture row of a bound function replays", () => {
  let replayed = 0;
  for (const row of fixtures) {
    const replay = REPLAYS[row.function];
    if (replay === undefined) {
      continue;
    }
    if (row.error !== "") {
      assert.throws(() => {
        replay(row);
      }, /#NUM!|#VALUE!/);
    } else {
      replay(row);
    }
    replayed += 1;
  }
  assert.equal(replayed, fixtures.length, "every fixture function has a custom function");
  assert.ok(replayed >= 98, `replayed ${String(replayed)} rows`);
  console.log(`replayed ${String(replayed)} fixture rows`);
});

void test("real band transforms equal the wrapper bit for bit and reject an invalid input", () => {
  const real = [1, 0.5, -0.25, 2];
  const column = real.map((v) => [v]);
  sameBits(
    flat(fns.dtftBandReal(column, 0.1, 0.05, 3)),
    api.dtftBand(real, 0.1, 0.05, 3, undefined, true),
  );
  const got = fns.dtftBandRealU(column, 0.1, 0.1, 0.05, 3);
  const want = api.dtftBandU(real, 0.1, 0.1, 0.05, 3, true);
  assert.equal(got.length, 3);
  got.forEach((r, i) => {
    sameBits(r, [
      want.values[2 * i] ?? 0,
      want.values[2 * i + 1] ?? 0,
      want.variance[3 * i] ?? 0,
      want.variance[3 * i + 1] ?? 0,
      want.variance[3 * i + 2] ?? 0,
    ]);
  });
  assert.throws(() => fns.dtftBandReal(column, 0.1, 0.05, 1.5), /#NUM!|#VALUE!/);
  assert.throws(() => fns.dtftBandRealU(column, -1, 0.1, 0.05, 3), /#NUM!|#VALUE!/);
});

void test("uncertainty functions equal the wrapper bit for bit", () => {
  const x = [1, 0, 0.5, -0.25, 2, 1, -1, 0.5];
  const xr = pairsOf(x);
  const triple = (
    u: { values: ArrayLike<number>; variance: ArrayLike<number> },
    i: number,
  ): number[] => [
    u.values[2 * i] ?? 0,
    u.values[2 * i + 1] ?? 0,
    u.variance[3 * i] ?? 0,
    u.variance[3 * i + 1] ?? 0,
    u.variance[3 * i + 2] ?? 0,
  ];
  const cases: [number[][], { values: ArrayLike<number>; variance: ArrayLike<number> }][] = [
    [fns.cztU(xr, 0.1, 0.1, 0.05, 3), api.cztU(x, 0.1, 0.1, 0.05, 3)],
    [fns.frftU(xr, 0.1, 0.3, 3), api.frftU(x, 0.1, 0.3, 3)],
    [fns.dtftBandU(xr, 0.1, 0.1, 0.05, 3), api.dtftBandU(x, 0.1, 0.1, 0.05, 3)],
    [
      fns.zoomFftU([[1], [2], [0.5], [-1]], 0.1, 0, 2, 8, false, 3),
      api.zoomFftU([1, 2, 0.5, -1], 0.1, 0, 2, 8, false, 3),
    ],
  ];
  for (const [got, want] of cases) {
    assert.equal(got.length, 3);
    got.forEach((r, i) => {
      sameBits(r, triple(want, i));
    });
  }
  sameBits(flat(fns.frft(xr, 0.3, 4)), api.frft(x, 0.3, 4));
  sameBits(flat(fns.frftInverse(xr)), api.frftInverse(x));
  sameBits(flat(fns.dtftBand(xr, 0.1, 0.05, 3)), api.dtftBand(x, 0.1, 0.05, 3));
  sameBits(
    flat(fns.amplitudePhaseU([[3, 4]], [[0.1, 0.2, 0.05]])),
    api.amplitudePhaseU([3, 4], [0.1, 0.2, 0.05]),
  );
});
