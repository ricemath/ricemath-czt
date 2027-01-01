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
