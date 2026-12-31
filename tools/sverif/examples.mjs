import assert from "node:assert/strict";
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { spawnSync } from "node:child_process";
import test from "node:test";

const root = new URL("../../", import.meta.url);

// Execute extracted source and require a successful, bounded command.
function run(command, args, options = {}) {
  const result = spawnSync(command, args, {
    cwd: root, encoding: "utf8", timeout: 55000, ...options,
  });
  assert.equal(result.status, 0, result.stdout + result.stderr);
  return result.stdout.trim();
}

// Extract actual fenced source to avoid testing a retyped example.
function blocks(path, language) {
  const text = readFileSync(new URL(path, root), "utf8");
  return [...text.matchAll(new RegExp("^```" + language + "\\n(.*?)^```", "gms"))]
    .map((match) => match[1]);
}

test("C README examples compile and run", () => {
  const source = blocks("docs/c-api.md", "c");
  assert.equal(source.length, 2);
  const folder = mkdtempSync(new URL("target/sverif-examples-", root));
  for (const [index, body] of source.entries()) {
    const program = body.includes("int main(") ? body
      : '#include <stdio.h>\n#include <math.h>\n#include "ricemath_czt.h"\nint main(void) {\n' + body + "\nreturn 0;\n}\n";
    const file = `${folder}/example${index}.c`;
    const binary = `${folder}/example${index}`;
    writeFileSync(file, program);
    run("gcc", ["-std=c99", "-Wall", "-Wextra", "-Wpedantic", "-Werror",
      "-I", "capi/include", file, "target/release/libricemath_czt_capi.a",
      "-ldl", "-lpthread", "-lm", "-o", binary]);
    const output = run(binary, []);
    if (index === 0) assert.equal(output, "amplitude 2.000 +- 0.707");
    else assert.equal(output, blocks("docs/c-api.md", "text")[0].trim());
  }
});

test("Node README examples run with controlled browser fetch", () => {
  const source = blocks("wasm/js/README.md", "js");
  assert.equal(source.length, 4);
  const setup = "import { readFile } from 'node:fs/promises';\n";
  const load = setup + "import { createCzt } from './index.js';\nconst czt = await createCzt(await readFile('./ricemath_czt.wasm'));\n";
  const browser = setup + "import assert from 'node:assert/strict';\nlet fetched = 0;\nglobalThis.fetch = async (url) => { fetched++; return new Response(await readFile(url), {headers: {'Content-Type': 'application/wasm'}}); };\n";
  for (const [index, body] of source.entries()) {
    const prefix = index === 0 ? "" : index === 1 ? browser : load;
    const suffix = index === 1 ? "\nassert.equal(fetched, 1); assert.equal(out.length, 4); assert.ok(Array.from(out).every(Number.isFinite));" : "";
    const output = run("node", ["--input-type=module"], {
      cwd: new URL("wasm/js/", root), input: prefix + body + suffix,
    });
    if (index === 0) assert.equal(output, blocks("wasm/js/README.md", "text")[0].trim());
    if (index === 2) assert.equal(output, "InvalidInput\nlow\nlow: must be finite and nonnegative");
    if (index === 3) assert.equal(output, "2.000 +- 0.707");
  }
});

test("Python README examples run", () => {
  const source = blocks("python/README.md", "python");
  assert.equal(source.length, 3);
  const prefix = "import sys\nsys.path.insert(0, " +
    JSON.stringify(fileURLToPath(new URL("python/", root))) + ")\nimport pyrmathczt\n";
  for (const [index, body] of source.entries()) {
    const output = run("python3", ["-I", "-c", prefix + body]);
    if (index === 0) assert.equal(output, blocks("python/README.md", "text")[0].trim());
    if (index === 1) assert.equal(output, "InvalidInput step must be from -1 to 1 cycles for each sample");
    if (index === 2) assert.equal(output, "2.000 +- 0.707");
  }
});
