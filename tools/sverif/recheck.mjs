import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import test from "node:test";

const root = new URL("../../", import.meta.url);

test("report grade equals the lowest open finding grade", () => {
  const report = readFileSync(new URL("docs/sverif/report.md", root), "utf8");
  const grades = [...report.matchAll(/^### F\d+ \(open; grade ([A-F])\)/gm)]
    .map((match) => match[1]);
  const lowest = grades.sort().at(-1) ?? "A";
  const last = report.trimEnd().split("\n").at(-1);
  assert.match(last, /^SVERIF: [A-F] \d{4}-\d{2}-\d{2} [0-9a-f]{40}$/);
  assert.equal(last.split(" ")[1], lowest);
  assert.match(report, new RegExp(`Grade: \\*\\*${lowest}\\*\\*`));
});

test("closed overflow findings and numerical regressions pass", () => {
  const run = spawnSync("cargo", ["test", "--offline", "--test", "sverif"], {
    cwd: root, encoding: "utf8", timeout: 55000,
  });
  assert.equal(run.status, 0, run.stdout + run.stderr);
  assert.match(run.stdout, /65 passed; 0 failed; 0 ignored/);
  for (const name of ["f1_czt_f32_sum_out_of_range_is_overflow",
    "f2_czt_max_samples_overflow", "f3_czt_direct_max_samples_overflow",
    "fresh_points_bindings_match_rust_and_oracle",
    "rechecked_overflow_findings_require_the_overflow_variant"]) {
    assert.ok(run.stdout.includes(`test ${name} ... ok`), run.stdout);
  }
  console.log("SVERIF: 65 passed; 0 failed; 0 ignored");
});

test("closed binding finding passes C contracts and extensions", () => {
  const run = spawnSync("cargo", ["test", "--offline", "-p", "ricemath-czt-capi",
    "--test", "contract", "--test", "extensions"], {
    cwd: root, encoding: "utf8", timeout: 55000,
  });
  assert.equal(run.status, 0, run.stdout + run.stderr);
  assert.match(run.stdout, /21 passed; 0 failed; 0 ignored/);
  assert.match(run.stdout, /9 passed; 0 failed; 0 ignored/);
  console.log("C contracts: 21 passed; extensions: 9 passed");
});
