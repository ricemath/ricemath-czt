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

// Given all error routes, when a call ends, then all Rust-owned buffers are released.
const instantiate = WebAssembly.instantiate;
let protocol;
WebAssembly.instantiate = async (...args) => {
  const result = await instantiate(...args);
  protocol = (result instanceof WebAssembly.Instance ? result : result.instance).exports;
  return result;
};
let checked;
try { checked = await createCzt(bytes); } finally { WebAssembly.instantiate = instantiate; }
const rejects = (call, kind, argument, reason) => {
  assert.throws(call, error => error instanceof CztError && error.kind === kind
    && error.argument === argument && error.reason.includes(reason)
    && error.message.includes(argument) && error.message.includes(reason));
  assert.equal(protocol.retained(), 0, 'error buffers were not released');
};
rejects(() => checked.cztDirect([], 0, 0, 1), 'Length', 'x', 'length');
rejects(() => checked.czt([Infinity, 0], 0, 0, 1), 'InvalidInput', 'x', 'finite');
rejects(() => checked.cztDirect([1, 0], NaN, 0, 1), 'InvalidInput', 'start', 'cycles');
rejects(() => checked.czt([1, 0], 0, 2, 1), 'InvalidInput', 'step', 'cycles');
rejects(() => checked.cztSpiral([1, 0], [0, 0], [1, 0], 1), 'InvalidInput', 'a', 'nonzero');
rejects(() => checked.cztSpiral([1, 0], [1, 0], [0, 0], 1), 'InvalidInput', 'w', 'nonzero');
rejects(() => checked.bandFrequencies(-1, 1, true, 3), 'InvalidInput', 'low', 'nonnegative');
rejects(() => checked.bandFrequencies(1, 1, false, 3), 'InvalidInput', 'high', 'greater');
rejects(() => checked.zoomFft([1], 0, 1, 0, false, 3), 'InvalidInput', 'rate', 'positive');
rejects(() => checked.zoomFft([NaN], 0, 1, 2, false, 3), 'InvalidInput', 'x', 'finite');
rejects(() => checked.czt([1], 0, 0, 2), 'Length', 'x', 'pairs');
rejects(() => checked.cztSpiral([1, 0], [], [1, 0], 1), 'Length', 'a', 'two');
rejects(() => checked.czt([1, 0], 0, 0, 2 ** 53), 'InvalidInput', 'm', 'safe integer');
rejects(() => checked.czt([1, 0], 0, 0, 1n << 60n), 'Overflow', 'm', 'Wasm32');
rejects(() => checked.cztScratchLen(-1, 2), 'InvalidInput', 'n', 'nonnegative');
assert.equal(checked.cztScratchLen(1n << 60n, 2n), null);
assert.equal(checked.cztScratchLen(0xffffffffn, 2n), null);
assert.equal(checked.cztScratchLen(2n, 3n), 8n);
assert.equal(checked.cztScratchLen(2n, 0n), null);
for (let i = 0; i < 100; i++) {
  assert.deepEqual(Array.from(checked.czt(new Float64Array([1, 0]), 0, 0, 1)), [1, 0]);
  assert.equal(protocol.retained(), 0);
  rejects(() => checked.czt([NaN, 0], 0, 0, 2), 'InvalidInput', 'x', 'finite');
}
assert.deepEqual(Array.from(checked.cztDirect([1, 0], 0, 0, 0)), []);
assert.equal(protocol.retained(), 0);
const compiled = await WebAssembly.compile(bytes);
const separate = await createCzt(compiled, 32);
assert.deepEqual(Array.from(separate.complex(1.1, -2.2)), [Math.fround(1.1), Math.fround(-2.2)]);
assert.deepEqual(Array.from(separate.cztDirect([1, 0], 0, 0, 1)), [1, 0]);
assert.equal(protocol.retained(), 0);
console.log('WASM errors, bigint counts, instance isolation and memory release PASS');

for (const method of ['czt', 'cztDirect']) {
  rejects(() => checked[method]([], 0, 0, 1), 'Length', 'x', 'length');
  assert.deepEqual(Array.from(checked[method]([1, 0], 0, 0, 0)), []);
}
assert.deepEqual(Array.from(checked.zoomFft([1], 0, 1, 2, false, 0)), []);
rejects(() => checked.zoomFft([], 0, 1, 2, false, 1), 'Length', 'x', 'length');
console.log('WASM empty inputs and outputs PASS');

// Given the user page, when its Node example runs, then its output matches the page.
const readme = await readFile(new URL('../js/README.md', import.meta.url), 'utf8');
const example = readme.match(/<!-- example-source -->\n```js\n([\s\S]*?)```/)[1];
const expectedOutput = readme.match(/<!-- example-output -->\n```text\n([\s\S]*?)```/)[1];
const moduleUrl = new URL('../js/index.js', import.meta.url).href;
const documented = spawnSync(process.execPath, ['--input-type=module', '-e',
  example.replaceAll("'@ricemath/czt'", JSON.stringify(moduleUrl))], { encoding: 'utf8', timeout: 10000 });
assert.equal(documented.status, 0, documented.stderr);
assert.equal(documented.stdout, expectedOutput);
const metadata = JSON.parse(await readFile(new URL('../js/package.json', import.meta.url), 'utf8'));
const cargo = await readFile(new URL('Cargo.toml', root), 'utf8');
assert.equal(metadata.name, '@ricemath/czt');
assert.equal(metadata.version, cargo.match(/^version = "([^"]+)"/m)[1]);
assert.equal(metadata.license, 'MIT OR Apache-2.0');
assert.equal(metadata.private, true);
for (const file of metadata.files) await readFile(new URL(`../js/${file}`, import.meta.url));
for (const license of ['LICENSE-MIT', 'LICENSE-APACHE']) {
  assert.equal(await readFile(new URL(`../js/${license}`, import.meta.url), 'utf8'),
    await readFile(new URL(license, root), 'utf8'));
}
const urlApi = await createCzt(new URL(`data:application/wasm;base64,${bytes.toString('base64')}`));
assert.deepEqual(Array.from(urlApi.cztDirect([1, 0], 0, 0, 1)), [1, 0]);
await assert.rejects(createCzt(bytes, 16), e => e instanceof CztError && e.argument === 'precision');
console.log('WASM README, package metadata and URL loader PASS');
