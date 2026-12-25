import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { test } from "node:test";

const excel = resolve(import.meta.dirname, "..");
const root = resolve(excel, "..");
const marker = "<!-- expected output of excel/examples/example.ts -->";
const doc = readFileSync(join(root, "docs", "excel.md"), "utf8");

/** The body of the first fenced block after a line. */
function blockAfter(text: string, line: string, fence: string): string {
  const start = text.indexOf(line);
  assert.notEqual(start, -1, `the document has no line ${line}`);
  const open = text.indexOf("```" + fence + "\n", start);
  assert.notEqual(open, -1, `no ${fence} block after ${line}`);
  const from = open + fence.length + 4;
  return text.slice(from, text.indexOf("\n```", from) + 1);
}

void test("the example output equals the block after the marker", () => {
  const wasm = process.env.RICEMATH_CZT_WASM;
  assert.ok(wasm !== undefined && wasm !== "", "RICEMATH_CZT_WASM is not set");
  const run = spawnSync(
    process.execPath,
    ["--experimental-strip-types", join(excel, "examples", "example.ts"), wasm],
    { encoding: "utf8" },
  );
  assert.equal(run.status, 0, run.stderr);
  const actual = run.stdout.split("\n");
  const expected = blockAfter(doc, marker, "text").split("\n");
  assert.equal(actual.length > 1, true, "the example prints nothing");
  const count = Math.max(actual.length, expected.length);
  for (let i = 0; i < count; i += 1) {
    assert.equal(actual[i], expected[i], `output line ${String(i + 1)} differs from docs/excel.md`);
  }
});

void test("the ts block equals the example source", () => {
  const source = readFileSync(join(excel, "examples", "example.ts"), "utf8");
  assert.equal(blockAfter(doc, "## Example", "ts"), source);
});

void test("the document names every function id of functions.json", () => {
  const json = JSON.parse(readFileSync(join(excel, "generated", "functions.json"), "utf8")) as {
    functions: { id: string }[];
  };
  assert.ok(json.functions.length > 0);
  for (const { id } of json.functions) {
    assert.ok(doc.includes(`CZT.${id}`), `docs/excel.md does not name CZT.${id}`);
  }
});

void test("the document has its sections, owner steps and no TODO", () => {
  for (const name of [
    "Status",
    "Functions",
    "Errors",
    "How it works",
    "Build and sideload",
    "Lint and tests",
    "Example",
  ]) {
    assert.ok(doc.includes(`\n## ${name}\n`), `section ${name} is missing`);
  }
  assert.ok(doc.includes("owner step"));
  assert.equal(doc.includes("TODO"), false);
});
