import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

// Keep this check separate so the budget regression runs in less than a minute.
test('fixture budget order and affected property replays', () => {
  const build = spawnSync('cargo', ['build', '--offline', '--release', '-p', 'ricemath-czt-capi'], { cwd: new URL('../../', import.meta.url), encoding: 'utf8', timeout: 15000 });
  assert.equal(build.status, 0, build.stdout + build.stderr);
  const wasm = spawnSync('bash', ['wasm/build.sh'], { cwd: new URL('../../', import.meta.url), encoding: 'utf8', timeout: 15000 });
  assert.equal(wasm.status, 0, wasm.stdout + wasm.stderr);
  const run = spawnSync('cargo', ['test', '--offline', '--test', 'budget_order',
    '--test', 'properties', '--test', 'fast', '--test', 'spiral', '--test', 'zoom', '--test', 'sverif'], {
    cwd: new URL('../../', import.meta.url), encoding: 'utf8', timeout: 25000,
  });
  assert.equal(run.status, 0, run.stdout + run.stderr);
  assert.match(run.stdout, /[1-9]\d* passed; 0 failed/);
  console.log(run.stdout);
});

// Compile the actual helper in a copy. The bridge supplies only epsilon and conversion.
// It does not replace the budget formulas or the check under test.
test('a wider budget in a source copy fails and names its test', async () => {
  const { readFileSync, writeFileSync, mkdtempSync } = await import('node:fs');
  const root = new URL('../../', import.meta.url);
  const dir = mkdtempSync(new URL('target/budget-copy-', root));
  const source = readFileSync(new URL('tests/budget/mod.rs', root), 'utf8');
  const split = source.indexOf('pub(crate) fn limit');
  assert.ok(split > 0);
  const mutant = source.slice(0, split) + source.slice(split)
    .replace('16.0 * count(n + 1)', '32.0 * count(n + 1)');
  assert.notEqual(mutant, source);
  const bridge = `extern crate self as ricemath_czt;
pub trait Float: Copy { const EPSILON: Self; fn to_f64(self) -> f64; }
impl Float for f64 { const EPSILON: Self = f64::EPSILON; fn to_f64(self) -> f64 { self } }
#[path = "budget.rs"] mod budget;
#[test] fn copied_czt_property_budget_order() {
    budget::limit::<f64>("czt", 7, 5, 0.03125);
}
`;
  writeFileSync(`${dir}/probe.rs`, bridge);
  for (const [text, passes] of [[source, true], [mutant, false]]) {
    writeFileSync(`${dir}/budget.rs`, text);
    const build = spawnSync('rustc', ['--edition=2024', '--test', '--crate-name', 'budget_copy',
      `${dir}/probe.rs`, '-o', `${dir}/probe`], { encoding: 'utf8', timeout: 10000 });
    assert.equal(build.status, 0, build.stdout + build.stderr);
    const run = spawnSync(`${dir}/probe`, [], { encoding: 'utf8', timeout: 1000 });
    assert.equal(run.status === 0, passes, run.stdout + run.stderr);
    assert.match(run.stdout, passes ? /copied_czt_property_budget_order \.\.\. ok/
      : /copied_czt_property_budget_order \.\.\. FAILED/);
    if (!passes) assert.match(run.stdout, /czt: budget .* exceeds fixture rule/);
  }
});
