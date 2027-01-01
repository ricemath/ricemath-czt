import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { createCzt } from "../../wasm/js/index.js";
import { setEngine } from "../src/engine.ts";
import {
  amplitudePhaseU,
  cztU,
  frftU,
  dtftBandU,
  dtftBandRealU,
  zoomFftU,
} from "../src/functions.ts";

const api = await createCzt(
  readFileSync(process.env.RICEMATH_CZT_WASM ?? "wasm/js/ricemath_czt.wasm"),
  64,
);
setEngine({ f64: api });

function numbers(text: string): number[] {
  return text.split(",").map(Number);
}

function pairs(values: number[]): number[][] {
  return Array.from({ length: values.length / 2 }, (_, i) => values.slice(2 * i, 2 * i + 2));
}

function transform(name: string, a: string[]): number[] {
  const start = Number(a[0]);
  const step = Number(a[1]);
  const m = Number(a[2]);
  const x = pairs(numbers(a[3] ?? ""));
  const sd = Number((a[4] ?? "").split(",")[0]);
  const real = x.map((p) => [p[0] ?? 0]);
  let result: number[][];
  switch (name) {
    case "czt_u":
      result = cztU(x, sd, start, step, m);
      break;
    case "frft_u":
      result = frftU(x, sd, step, m);
      break;
    case "dtft_band_u":
      result = dtftBandU(x, sd, start, step, m);
      break;
    case "dtft_band_real_u":
      result = dtftBandRealU(real, sd, start, step, m);
      break;
    case "zoom_fft_u":
      result = zoomFftU(real, sd, start, start + m * step, 1, false, m);
      break;
    default:
      throw new Error(name);
  }
  return [...result.flatMap((r) => r.slice(0, 2)), ...result.flatMap((r) => r.slice(2))];
}

// Given independent mpmath rows, when each extension runs, then all numeric fields agree.
void test("Excel extensions match independent references", () => {
  const counts = new Map<string, number>();
  const lines = readFileSync("tests/sverif/generated/scalar_extensions.tsv", "utf8")
    .trim()
    .split("\n");
  for (const line of lines.slice(2)) {
    const [name = "", args = "", oracle = "", , scale = ""] = line.split("\t");
    const a = args.split(";");
    const want = numbers(oracle);
    const got =
      name === "amplitude_phase_u"
        ? amplitudePhaseU(
            [[Number(a[0]), Number(a[1])]],
            [[Number(a[2]), Number(a[3]), Number(a[4])]],
          ).flat()
        : transform(name, a);
    const bound =
      name === "amplitude_phase_u"
        ? 64 * Number.EPSILON
        : Math.max(1, Number(scale)) *
          32 *
          (numbers(a[3] ?? "").length / 2 + 1) *
          (Number(a[2]) + 1) *
          Number.EPSILON;
    assert.equal(got.length, want.length, name);
    for (const [i, value] of want.entries()) {
      assert.ok(Math.abs((got[i] ?? NaN) - value) <= bound, `${name} field ${String(i)}`);
    }
    counts.set(name, (counts.get(name) ?? 0) + 1);
  }
  assert.equal(counts.size, 6);
  assert.ok([...counts.values()].every((n) => n === 20));
});
