import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, existsSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test } from "node:test";
import { FUNCTION_MAP } from "../src/register.ts";

const excel = resolve(import.meta.dirname, "..");
const tool = join(excel, "tools", "addin.mjs");

function addin(root: string, ...args: string[]): { status: number | null; output: string } {
  const r = spawnSync(process.execPath, [tool, "--root", root, ...args], { encoding: "utf8" });
  return { status: r.status, output: `${r.stdout}${r.stderr}` };
}

/** Copy the parts of excel/ that the tool reads into a new temporary directory. */
function copyRoot(): string {
  const dir = mkdtempSync(join(tmpdir(), "czt-addin-"));
  for (const name of ["src", "generated", "manifest.xml", "package.json"]) {
    cpSync(join(excel, name), join(dir, name), { recursive: true });
  }
  return dir;
}

function edit(path: string, from: string | RegExp, to: string): void {
  const text = readFileSync(path, "utf8");
  const next = text.replace(from, to);
  assert.notEqual(next, text, "the edit must change the file");
  writeFileSync(path, next);
}

interface Meta {
  functions: { id: string; parameters: { name: string }[] }[];
}

void test("functions.json is current and holds 17 functions", () => {
  const r = addin(excel, "functions-json", "--check");
  assert.equal(r.status, 0, r.output);
  const meta = JSON.parse(readFileSync(join(excel, "generated", "functions.json"), "utf8")) as Meta;
  assert.equal(meta.functions.length, 17);
});

void test("a changed @param text fails --check and names the function", () => {
  const root = copyRoot();
  edit(join(root, "src", "functions.ts"), "@param n Input row length", "@param n Row length");
  const r = addin(root, "functions-json", "--check");
  assert.notEqual(r.status, 0);
  assert.match(r.output, /CZT_BATCH/);
});

void test("a @param without text fails and names the function", () => {
  const root = copyRoot();
  const file = join(root, "src", "functions.ts");
  edit(file, /@param m Number of output points, a whole number\.\n/, "@param m\n");
  const r = addin(root, "functions-json", "--check");
  assert.notEqual(r.status, 0);
  assert.match(r.output, /function \w+/);
});

void test("the manifest passes check-manifest", () => {
  const r = addin(excel, "check-manifest");
  assert.equal(r.status, 0, r.output);
});

void test("a wrong namespace fails check-manifest", () => {
  const root = copyRoot();
  edit(join(root, "manifest.xml"), 'DefaultValue="CZT"', 'DefaultValue="XYZ"');
  const r = addin(root, "check-manifest");
  assert.notEqual(r.status, 0);
  assert.match(r.output, /namespace/);
});

void test("a URL of a file that the build does not write fails check-manifest", () => {
  const root = copyRoot();
  edit(join(root, "manifest.xml"), "functions.json", "missing.json");
  const r = addin(root, "check-manifest");
  assert.notEqual(r.status, 0);
  assert.match(r.output, /missing\.json/);
});

void test("a wrong version fails check-manifest", () => {
  const root = copyRoot();
  edit(join(root, "manifest.xml"), "<Version>0.1.0.0</Version>", "<Version>0.2.0.0</Version>");
  assert.notEqual(addin(root, "check-manifest").status, 0);
});

void test("the register map holds every id of functions.json and no other", () => {
  const meta = JSON.parse(readFileSync(join(excel, "generated", "functions.json"), "utf8")) as Meta;
  const ids = meta.functions.map((f) => f.id).sort();
  assert.deepEqual(Object.keys(FUNCTION_MAP).sort(), ids);
  for (const fun of Object.values(FUNCTION_MAP)) {
    assert.equal(typeof fun, "function");
  }
});

void test("build writes the compiled sources, page, metadata and manifest", () => {
  const out = mkdtempSync(join(tmpdir(), "czt-dist-"));
  const r = addin(excel, "build", out);
  assert.equal(r.status, 0, r.output);
  for (const name of [
    "excel/src/register.js",
    "excel/src/functions.js",
    "excel/src/engine.js",
    "wasm/js/index.js",
    "functions.html",
    "functions.json",
    "manifest.xml",
  ]) {
    assert.ok(existsSync(join(out, name)), name);
  }
});
