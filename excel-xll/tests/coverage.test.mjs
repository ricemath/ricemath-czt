// Coverage: every function of the C header has an XLL function in excel-xll/src/udf_list.h,
// or an exception with a reason. The test reads source text only, so it needs no Excel.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { test } from "node:test";

const root = resolve(import.meta.dirname, "..", "..");

// Header names that the XLL does not offer, each with its reason.
const exceptions = {
  status_message: "returns the text of a status code; the XLL shows the error text of the call",
  czt_scratch_len: "sizes the work buffer; the XLL functions size their own buffer",
  czt_direct: "open: the defining-sum form is not in the XLL folder; see the owner row",
};

/** The base names of the header functions, without the prefix and without the `_f32` suffix. */
function headerNames(text) {
  const names = new Set();
  for (const m of text.matchAll(/\brm_czt_([a-z0-9_]+)\s*\(/g)) {
    names.add(m[1].replace(/_f32$/, ""));
  }
  return [...names].sort();
}

/** The base names of the UDF rows of udf_list.h: `UDF(name, rm_czt_name, ...`. */
function udfNames(text) {
  return new Set([...text.matchAll(/^\s*UDF\((\w+),/gm)].map((m) => m[1]));
}

/** Header names with no XLL function and no exception. */
function missingNames(header, list) {
  const have = udfNames(list);
  return headerNames(header).filter((base) => !have.has(base) && !(base in exceptions));
}

const header = readFileSync(join(root, "capi", "include", "ricemath_czt.h"), "utf8");
const list = readFileSync(join(root, "excel-xll", "src", "udf_list.h"), "utf8");

test("the header names functions", () => {
  assert.ok(headerNames(header).length > 0);
});

test("every header function has an XLL function or an exception", () => {
  assert.deepEqual(missingNames(header, list), []);
});

test("the dtft_band_real forms are in the list", () => {
  const have = udfNames(list);
  assert.ok(have.has("dtft_band_real"));
  assert.ok(have.has("dtft_band_real_u"));
});

test("a header with one more name reports that name", () => {
  const extra = `${header}\nint32_t rm_czt_no_such_function(void);\n`;
  assert.deepEqual(missingNames(extra, list), ["no_such_function"]);
});
