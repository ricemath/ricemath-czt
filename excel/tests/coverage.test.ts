import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { test } from "node:test";

// Coverage: every function of the C header has an Excel function, or an exception with a reason.
// The test reads source text only, so it runs without the WebAssembly wrapper.

const root = resolve(import.meta.dirname, "..", "..");

// Header names that Excel does not offer, each with its reason.
const exceptions: Record<string, string> = {
  status_message: "returns the text of a status code; Excel shows the error text of the call",
  czt_scratch_len: "sizes the work buffer; the Excel functions size their own buffer",
  // Open point: the defining-sum form is not in the Excel folder yet. It is not part of the
  // dtft_band_real task. The owner must decide whether it is added in a separate row.
  czt_direct: "open: the defining-sum form is not in the Excel folder; see the owner row",
};

// These exact header names have the same exception in docs/language-coverage.md.
for (const name of [
  "czt_batch_i64",
  "czt_batch_ratio",
  "czt_direct_i64",
  "czt_direct_ratio",
  "czt_i64",
  "czt_ratio",
  "frft_i64",
  "frft_ratio",
  "zoom_fft_i64",
  "zoom_fft_ratio",
]) {
  exceptions[name] = "the forms of this language come with its own task";
}

/** The base names of the header functions, without the prefix and without the `_f32` suffix. */
function headerNames(text: string): string[] {
  const names = new Set<string>();
  for (const match of text.matchAll(/\brm_czt_([a-z0-9_]+)\s*\(/g)) {
    names.add(match[1].replace(/_f32$/, ""));
  }
  return [...names].sort();
}

/** The Excel function name of a C base name: `dtft_band_real_u` becomes `dtftBandRealU`. */
function excelName(base: string): string {
  return base.replace(/_([a-z0-9])/g, (_all, c: string) => c.toUpperCase());
}

/** The names of the functions that the Excel source exports. */
function exportedNames(text: string): Set<string> {
  return new Set([...text.matchAll(/export function (\w+)\(/g)].map((m) => m[1]));
}

/** Returns the header names with no Excel function and no exception. */
function missingNames(header: string, source: string): string[] {
  const exported = exportedNames(source);
  return headerNames(header).filter(
    (base) => !exported.has(excelName(base)) && !(base in exceptions),
  );
}

const header = readFileSync(join(root, "capi", "include", "ricemath_czt.h"), "utf8");
const source = readFileSync(join(root, "excel", "src", "functions.ts"), "utf8");

void test("the header names functions", () => {
  assert.ok(headerNames(header).length > 0);
});

void test("every header function has an Excel function or an exception", () => {
  assert.deepEqual(missingNames(header, source), []);
});

void test("the dtft_band_real forms are exported", () => {
  const exported = exportedNames(source);
  assert.ok(exported.has("dtftBandReal"));
  assert.ok(exported.has("dtftBandRealU"));
});

void test("a header with one more name reports that name", () => {
  const extra = `${header}\nint32_t rm_czt_no_such_function(void);\n`;
  assert.deepEqual(missingNames(extra, source), ["no_such_function"]);
});

void test("an unknown number form is reported by name", () => {
  for (const suffix of ["i64", "ratio"]) {
    const name = `no_such_function_${suffix}`;
    const extra = `${header}\nint32_t rm_czt_${name}(void);\n`;
    assert.deepEqual(missingNames(extra, source), [name]);
  }
});

void test("each exception names a header function and has a reason", () => {
  const names = new Set(headerNames(header));
  for (const [name, reason] of Object.entries(exceptions)) {
    assert.ok(names.has(name), `exception ${name} names a header function`);
    assert.ok(reason.length > 0, `exception ${name} has a reason`);
  }
});
