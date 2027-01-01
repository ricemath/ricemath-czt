import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, readFileSync, readdirSync, symlinkSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';

const root = new URL('../', import.meta.url);

// A thin PATH proves the early failure without starting Blood or a build.
test('Given no Blood on PATH, the step fails and names blood', () => {
  const bin = mkdtempSync(join(tmpdir(), 'czt-blood-path-'));
  symlinkSync('/usr/bin/dirname', join(bin, 'dirname'));
  const run = spawnSync('/bin/sh', ['tools/check_blood.sh'], {
    cwd: root, env: { ...process.env, PATH: bin }, encoding: 'utf8', timeout: 5000,
  });
  assert.equal(run.status, 1);
  assert.match(run.stderr, /MISSING TOOL: blood/);
  assert.doesNotMatch(run.stdout + run.stderr, /skip|pass|: ok/i);
});

// Count declarations independently so a changed test set cannot reuse a stale count.
test('Given Blood sources, the gate counts declarations without external grep', () => {
  const script = readFileSync(new URL('tools/check_blood.sh', root), 'utf8');
  const count = script.split('\n').find(line => line.startsWith('tests=$('));
  assert.ok(count);
  assert.match(count, /python3 -I/);
  assert.doesNotMatch(count, /grep/);
  const run = spawnSync('/bin/sh', ['-c', `${count}\nprintf '%s' "$tests"`], {
    cwd: root, encoding: 'utf8', timeout: 5000,
  });
  assert.equal(run.status, 0, run.stderr);
  const folder = new URL('blood/', root);
  const expected = readdirSync(folder, { recursive: true }).filter(name =>
    name.endsWith('.blood') && !name.split('/').includes('.blood'),
  ).reduce((total, name) => total + readFileSync(new URL(name, folder), 'utf8')
    .split('\n').filter(line => line.trimStart().startsWith('test "')).length, 0);
  assert.ok(expected > 0);
  assert.equal(Number(run.stdout), expected);
});

// Inspect source constraints in isolated copies; the checker starts no Blood process.
test('Given native Blood restrictions, invalid isolated copies name their file', () => {
  const run = spawnSync('python3', ['-I', 'tools/check_blood_rules.py', '--self-test'], {
    cwd: root, encoding: 'utf8', timeout: 10000,
  });
  assert.equal(run.status, 0, run.stdout + run.stderr);
  assert.match(run.stdout, /check_blood_rules self-test: ok/);
});

// Test the real shell predicate with summaries that a cached or partial run can report.
test('Given cached or incomplete test summaries, the gate refuses them', () => {
  const script = readFileSync(new URL('tools/check_blood.sh', root), 'utf8');
  const predicate = script.slice(script.indexOf('want='), script.indexOf('lint=$(blood_run'));
  const good = 'ok listed=0 picked=18 executed=18 passed=18 failed=0 skipped=0 refused=0';
  for (const [summary, accepted] of [
    [good, true],
    [good + ' cached=0', false],
    ['cached=18\n' + good, false],
    [good.replace('executed=18', 'executed=0'), false],
    [good.replace('passed=18', 'passed=17'), false],
    [good.replace('skipped=0', 'skipped=1'), false],
    [good.replace('refused=0', 'refused=1'), false],
    [good.replace('failed=0', 'failed=1'), false],
  ]) {
    const run = spawnSync('/bin/sh', ['-c', predicate], {
      cwd: root, env: { ...process.env, summary, tests: '18' },
      encoding: 'utf8', timeout: 5000,
    });
    assert.equal(run.status === 0, accepted, summary + run.stderr);
  }
});

// Check the language mapping and part order without executing any gate step.
test('Given Blood paths and titles, scope selection and part order include Blood', () => {
  const run = spawnSync('python3', ['-I', '-c', `
import pathlib
import runpy
scope = runpy.run_path("tools/gate_scope.py")
assert scope["kept"](["blood/czt/complex.blood"]) == {"blood"}
assert scope["kept"](["docs/blood.md"]) == {"blood"}
assert scope["language"]("Blood native package") == "blood"
parts = sorted(p.name for p in pathlib.Path("tools/gate.d").glob("[0-9][0-9]-*.sh"))
assert parts.index("50-language-parity.sh") < parts.index("59-blood.sh")
assert parts.index("59-blood.sh") < parts.index("60-czt-names.sh")
print("Blood scope and placement: ok")
`], { cwd: root, encoding: 'utf8', timeout: 5000 });
  assert.equal(run.status, 0, run.stdout + run.stderr);
  assert.match(run.stdout, /Blood scope and placement: ok/);
});

// The benchmark package compiles in the gate; the gate runs no benchmark and no timing check.
test('Given blood/bench, it covers each computing function and the gate only checks it', () => {
  const pkg = readFileSync(new URL('blood/bench/package.blood', root), 'utf8');
  assert.match(pkg, /deps: \[Dep \{ name: "ricemath_czt" \}\]/);
  assert.match(pkg, /caps: \[\]/);
  assert.doesNotMatch(pkg, /ffi/);
  const source = readFileSync(new URL('blood/bench/main.blood', root), 'utf8');
  assert.doesNotMatch(source, /\bextern\b/);
  const names = [...source.matchAll(/^pub fn bench_(\w+)\(mut b: std\.perf\.Bencher\) -> u64 \{/gm)];
  assert.ok(names.length >= 1 && names.length <= 40, String(names.length));
  const doc = readFileSync(new URL('blood/PERFORMANCE.md', root), 'utf8');
  assert.doesNotMatch(doc, /<!-- user-page -->/);
  const script = readFileSync(new URL('tools/check_blood.sh', root), 'utf8');
  assert.doesNotMatch(script, /blood_run bench|blood bench/);
  assert.doesNotMatch(script, /LD_LIBRARY_PATH|cc |gcc/);
});
