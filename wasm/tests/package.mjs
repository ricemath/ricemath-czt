import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { createCzt, CztError } from '../js/index.js';

// Given a built package, when loaded, then the documented example works.
const bytes = await readFile(new URL('../js/ricemath_czt.wasm', import.meta.url));
const api = await createCzt(bytes);
assert.deepEqual(Array.from(api.cztSpiral([1, 0, 1, 0], [1, 0], [0.5, 0], 3)),
  [2, 0, 1.5, 0, 1.25, 0]);
// Given rejected input, when called, then the exception carries Rust detail.
assert.throws(() => api.cztDirect([1, 0], NaN, 0, 2),
  e => e instanceof CztError && e.argument === 'start' && e.reason.length > 0);
console.log('WASM package example and error PASS');

// Given every public Rust function, when the coverage test runs, then JS and types cover it.
const root = new URL('../../', import.meta.url);
const rust = await readFile(new URL('src/lib.rs', root), 'utf8');
const declarations = await readFile(new URL('../js/index.d.ts', import.meta.url), 'utf8');
const modules = [...rust.matchAll(/^mod (\w+);/gm)].map(match => match[1]);
const names = [];
for (const module of modules) {
  const source = await readFile(new URL(`src/${module}.rs`, root), 'utf8');
  for (const [, name] of source.matchAll(/^pub fn (\w+)/gm)) {
    names.push(name.replace(/_([a-z])/g, (_, c) => c.toUpperCase()));
  }
}
for (const name of [...names, 'complex']) {
  assert.equal(typeof api[name], 'function', `${name}: missing JS function`);
  assert.match(declarations, new RegExp(`\\b${name}\\(`), `${name}: missing type`);
}
console.log(`WASM public function coverage PASS (${names.length} Rust functions and Complex)`);

// Given generated fixtures, when Node replays them, then Rust and Wasm have identical bits.
const { spawnSync } = await import('node:child_process');
const native = spawnSync('cargo', ['test', '--offline', '--locked', '-p', 'ricemath-czt-wasm',
  'native_fixture_bits', '--', '--nocapture'], { cwd: root, encoding: 'utf8', timeout: 55000 });
assert.equal(native.status, 0, native.stderr + native.stdout);
const references = new Map(native.stdout.split('\n').filter(line => line.startsWith('REFERENCE\t'))
  .map(line => { const [, precision, index, mode, bits] = line.split('\t');
    return [`${precision}:${index}:${mode}`, bits]; }));
const fixtureText = await readFile(new URL('tests/fixtures/values.tsv', root), 'utf8');
const rows = fixtureText.trimEnd().split('\n').slice(2).map(line => line.split('\t'));
const list = text => text === '' ? [] : text.split(',').map(Number);
const bits = values => Array.from(values, value => {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value);
  return view.getBigUint64(0).toString(16).padStart(16, '0');
}).join(',');
let comparisons = 0;
for (const precision of [32, 64]) {
  const czt = await createCzt(bytes, precision);
  for (const [index, [name, argumentsText, error, expectedText, scaleText]] of rows.entries()) {
    assert.equal(error, '');
    const a = argumentsText.split(';'), v = a.map(Number);
    let result, mode, inputLength;
    if (name === 'czt') {
      const x = list(a[3]);
      inputLength = x.length / 2;
      result = czt.czt(x, v[0], v[1], v[2]); mode = 1;
      const direct = czt.cztDirect(x, v[0], v[1], v[2]);
      assert.equal(bits(direct), references.get(`${precision}:${index}:0`));
      comparisons++;
    } else if (name === 'czt_spiral') {
      const x = list(a[5]);
      inputLength = x.length / 2;
      result = czt.cztSpiral(x, v.slice(0, 2), v.slice(2, 4), v[4]); mode = 2;
    } else if (name === 'zoom_fft') {
      const x = list(a[5]).filter((_, i) => i % 2 === 0);
      inputLength = x.length;
      result = czt.zoomFft(x, v[0], v[1], v[2], v[4] === 1, v[3]); mode = 3;
    } else if (name === 'band_frequencies') {
      inputLength = 0;
      result = czt.bandFrequencies(v[0], v[1], v[3] === 1, v[2]); mode = 4;
    } else assert.fail(`unknown fixture ${name}`);
    assert.equal(bits(result), references.get(`${precision}:${index}:${mode}`), `${name} native bits`);
    const expected = list(expectedText), epsilon = precision === 32 ? 2 ** -23 : 2 ** -52;
    const scale = name === 'band_frequencies' ? v[1] : Number(scaleText);
    const factor = name === 'band_frequencies' ? 4 : name === 'czt_spiral'
      ? 16 * inputLength * (result.length / 2 + 1) : 32 * (inputLength + 1);
    assert.equal(result.length, expected.length);
    result.forEach((value, i) => assert.ok(Math.abs(value - expected[i]) <= factor * epsilon * scale,
      `${precision} ${name} row ${index} item ${i}: ${value} != ${expected[i]}`));
    assert.ok(result instanceof (precision === 32 ? Float32Array : Float64Array));
    comparisons++;
  }
}
assert.equal(comparisons, references.size);
console.log(`WASM fixtures PASS (${comparisons} native comparisons, f32 and f64)`);
