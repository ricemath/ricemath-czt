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
const UNBOUND = ["complex"];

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
    assert.ok(Math.abs(g - (want[i] ?? 0)) <= limit, `${String(g)} ${String(want[i])} ${String(limit)}`);
  });
}

const fixtures = readFixtures(new URL("../../tests/fixtures/values.tsv", import.meta.url).pathname);

void test("every wrapper member has one custom function or is in the exact unbound list", () => {
  const members = Object.keys(api).filter((k) => typeof (api as unknown as Record<string, unknown>)[k] === "function");
  const missing = members.filter((m) => !(m in BOUND) && !UNBOUND.includes(m));
  assert.deepEqual(missing, [], `no custom function for member: ${missing.join(", ")}`);
  for (const member of UNBOUND) {
    assert.ok(members.includes(member), `${member} left the wrapper: update the list`);
  }
  for (const [member, name] of Object.entries(BOUND)) {
    assert.ok(members.includes(member), `${member} is not a wrapper member`);
    assert.equal(typeof (fns as Record<string, unknown>)[name], "function", `no custom function for ${member}`);
  }
});

let replayed = 0;

void test("every fixture row of a bound function replays", () => {
  for (const row of fixtures) {
    const { args } = row;
    if (row.error !== "") {
      assert.throws(() => run(row), /#NUM!|#VALUE!/);
      replayed += 1;
      continue;
    }
    if (row.function === "czt") {
      const x = list(args[3] ?? "");
      const got = flat(fns.czt(pairsOf(x), Number(args[0]), Number(args[1]), Number(args[2])));
      sameBits(got, api.czt(x, Number(args[0]), Number(args[1]), Number(args[2])));
      close(got, row.value, 16 * (x.length / 2 + 1) * EPS * row.scale);
    } else if (row.function === "czt_spiral") {
      const x = list(args[5] ?? "");
      const a = [Number(args[0]), Number(args[1])];
      const w = [Number(args[2]), Number(args[3])];
      const m = Number(args[4]);
      const got = flat(fns.cztSpiral(pairsOf(x), [a], [w], m));
      sameBits(got, api.cztSpiral(x, a, w, m));
      close(got, row.value, 16 * (x.length / 2) * (m + 1) * EPS * row.scale);
    } else if (row.function === "zoom_fft") {
      const x = list(args[5] ?? "");
      const [low, high, rate, m] = [0, 1, 2, 3].map((i) => Number(args[i]));
      const include = args[4] === "1";
      const got = flat(fns.zoomFft(x.map((v) => [v]), low ?? 0, high ?? 0, rate ?? 0, include, m ?? 0));
      sameBits(got, api.zoomFft(x, low ?? 0, high ?? 0, rate ?? 0, include, m ?? 0));
      close(got, row.value, 32 * (x.length + 1) * EPS * row.scale);
    } else if (row.function === "band_frequencies") {
      const [low, high, m] = [0, 1, 2].map((i) => Number(args[i]));
      const include = args[3] === "1";
      const got = flat(fns.bandFrequencies(low ?? 0, high ?? 0, include, m ?? 0));
      sameBits(got, api.bandFrequencies(low ?? 0, high ?? 0, include, m ?? 0));
      close(got, row.value, 4 * EPS * (high ?? 0));
    } else {
      continue;
    }
    replayed += 1;
  }
  assert.ok(replayed >= 98, `replayed ${String(replayed)} rows`);
  console.log(`replayed ${String(replayed)} of ${String(fixtures.length)} fixture rows`);
});

function run(row: (typeof fixtures)[number]): unknown {
  const x = list(row.args[row.args.length - 1] ?? "");
  return fns.czt(pairsOf(x), Number(row.args[0]), Number(row.args[1]), Number(row.args[2]));
}

void test("uncertainty functions equal the wrapper bit for bit", () => {
  const x = [1, 0, 0.5, -0.25, 2, 1, -1, 0.5];
  const xr = pairsOf(x);
  const triple = (u: { values: ArrayLike<number>; variance: ArrayLike<number> }, i: number): number[] => [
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
