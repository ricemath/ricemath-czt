import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { createCzt, CztError } from '../js/index.js';
import { ratioReal } from '../js/number-inputs.js';

const bytes = await readFile(new URL('../js/ricemath_czt.wasm', import.meta.url));
const api = await createCzt(bytes), single = await createCzt(bytes, 32);
const root = new URL('../../', import.meta.url);
const text = await readFile(new URL('docs/number-forms.tsv', root), 'utf8');
const [header, ...lines] = text.trimEnd().split('\n').map(line => line.split('\t'));
const rows = lines.map(line => Object.fromEntries(header.map((name, i) => [name, line[i]])));
const page = await readFile(new URL('../js/README.md', import.meta.url), 'utf8');
const declarations = await readFile(new URL('../js/number-forms.d.ts', import.meta.url), 'utf8');
const camel = name => name.replace(/_([a-z])/g, (_, c) => c.toUpperCase());

// Split the catalogue's Rust arguments without splitting complex constructors or slices.
function split(text) {
  const parts = [''];
  let depth = 0;
  for (const ch of text) {
    if ('[('.includes(ch)) depth++;
    if ('])'.includes(ch)) depth--;
    if (ch === ',' && depth === 0) parts.push('');
    else parts[parts.length - 1] += ch;
  }
  return parts.map(part => part.trim());
}

function argument(text) {
  if (text === 'true' || text === 'false') return text === 'true';
  const array = text.match(/^&(?:mut )?\[(.*)\]$/);
  if (array) {
    const [body, count] = array[1].split(';');
    return count === undefined ? split(body).flatMap(argument)
      : Array.from({ length: Number(count) }, () => argument(body.trim())).flat();
  }
  if (text === 'Complex::ZERO') return [0, 0];
  const complex = text.match(/^Complex::new\((.*)\)$/);
  if (complex) return split(complex[1]).map(Number);
  const value = Number(text);
  assert.ok(Number.isFinite(value), `unsupported catalogue argument ${text}`);
  return value;
}

function example(row) {
  const args = row.example ? split(row.example).map(argument) : [];
  const name = row.function;
  if (name === 'frft') return [args[0], args[1], args[2].length / 2];
  if (['czt', 'czt_direct', 'dtft_band'].includes(name)) {
    return [args[0], args[1], args[2], args[3].length / 2];
  }
  if (name === 'czt_batch') return [...args.slice(0, 4), args[4].length / 2 / (args[0].length / 2 / args[1])];
  if (name === 'zoom_fft') return [...args.slice(0, 5), args[5].length / 2];
  if (name === 'band_frequencies') return [...args.slice(0, 3), args[3].length];
  // These rows have no catalogue example. Exercise their existing buffer signatures.
  if (name === 'frft_inverse') return [[1, 0, 1, 0]];
  if (name === 'czt_spiral') return [[1, 0, 1, 0], [1, 0], [0.5, 0], 3];
  if (name === 'amplitude_phase_u') return [[2, 0], [1, 1, 0]];
  assert.fail(`missing example mapping for ${name}`);
}

// Given each catalogue form, when called with its example, then it agrees with the plain binding.
let calls = 0;
for (const row of rows) {
  const name = camel(row.function);
  for (const [column, suffix] of [['f32', 'F32'], ['ratio', 'Ratio'], ['integer', 'I64']]) {
    if (row[column] === '-') {
      assert.equal(api[name + suffix], undefined, `${name + suffix} must not exist`);
      if (row.f64 !== '-' && column !== 'f32') {
        assert.ok(page.includes(`\`${name}\``), `${name}: page must explain absent forms`);
      }
      continue;
    }
    const method = name + suffix;
    assert.equal(typeof api[method], 'function', `${method}: missing catalogue form`);
    assert.match(declarations, new RegExp(`\\b${method}\\(`));
    const args = example(row);
    if (suffix === 'F32') {
      assert.deepEqual(api[method](...args), single[name](...args), method);
      assert.ok(api[method](...args) instanceof Float32Array);
      calls++;
      continue;
    }
    const params = declarations.match(new RegExp(`\\b${name}Ratio\\(([^)]*)\\)`))[1].split(',');
    // The integer example uses integer scalar values; the ratio example uses the catalogue values.
    const plain = args.map((value, i) => params[i].includes('ExactInput') && suffix === 'I64'
      ? Math.trunc(value) : value);
    const exact = plain.map((value, i) => params[i].includes('ExactInput')
      ? suffix === 'I64' || Number.isInteger(value) ? BigInt(value)
        : { num: BigInt(value * 2), den: 2n } : value);
    assert.deepEqual(api[method](...exact), api[name](...plain), method);
    for (const [i, param] of params.entries()) {
      if (!param.includes('ExactInput')) continue;
      for (const bad of [9007199254740993n, -9007199254740993n, 1n << 63n, -(1n << 63n) - 1n,
        1, null, { num: 1n, den: 0n }, { num: 1n << 63n, den: 1n }, { num: 1n, den: 1n << 63n }]) {
        const rejected = exact.slice();
        rejected[i] = bad;
        assert.throws(() => api[method](...rejected), CztError, `${method} parameter ${i}`);
      }
    }
    calls++;
  }
}

// Given a default f32 instance, when a Ratio method runs, then it still uses f64.
assert.deepEqual(single.cztRatio([1.00000000001, 0], 0n, 0n, 1),
  api.czt([1.00000000001, 0], 0, 0, 1));
// Given explicit f32 methods, when inputs round, then arrays, scalar parameters and errors agree.
assert.deepEqual(api.cztDirectF32([1.0000001, 0], 0.1000000001, 0, 1),
  single.cztDirect([Math.fround(1.0000001), 0], Math.fround(0.1000000001), 0, 1));
assert.throws(() => api.cztDirectF32([1e39, 0], 0, 0, 1), CztError);
assert.throws(() => api.cztDirectF32([1, 0], 1e39, 0, 1), CztError);
assert.throws(() => api.cztDirectF32([3e38, 0, 3e38, 0], 0, 0, 1), CztError);
assert.deepEqual(api.czt([1, 0], 0, 0, 1), new Float64Array([1, 0]));
for (const name of ['czt', 'frft', 'dtftBand', 'zoomFft']) {
  assert.equal(typeof api[name + 'UF32'], 'function');
}
assert.deepEqual(api.cztUF32([1, 0], 0.1, 0, 0, 1), single.cztU([1, 0], 0.1, 0, 0, 1));
assert.deepEqual(api.frftUF32([1, 0], 0.1, 1), single.frftU([1, 0], 0.1, 1));
assert.deepEqual(api.dtftBandUF32([1, 0], 0.1, 0, 0, 1), single.dtftBandU([1, 0], 0.1, 0, 0, 1));
assert.deepEqual(api.zoomFftUF32([1], 0.1, 0, 1, 2, true, 1), single.zoomFftU([1], 0.1, 0, 1, 2, true, 1));

// Given bigint ratios, when rounded, then ties, signs and 64-bit bounds are preserved.
for (const [num, den, expected] of [[1n, 3n, 1 / 3], [-1n, 3n, -1 / 3], [1n, -3n, -1 / 3],
  [0n, -1n, 0], [-(1n << 63n), 1n, -(2 ** 63)], [1n, -(1n << 63n), -(2 ** -63)],
  [9007199254740993n, 1n, 2 ** 53], [9007199254740995n, 1n, 2 ** 53 + 4],
  [9007199254740993n, 9007199254740995n, 1 - 2 ** -52]]) {
  assert.equal(ratioReal({ num, den }, 'value'), expected);
}
assert.equal(ratioReal(9007199254740994n, 'value'), 9007199254740994);

// Given the Number types examples, when run, then their stated output is correct.
const blocks = [...page.matchAll(/<!-- number-example -->\n```mjs\n([\s\S]*?)```\n\n```text\n([\s\S]*?)```/g)];
assert.equal(blocks.length, 3);
for (const [, code, output] of blocks) {
  const printed = [];
  const run = new Function('czt', 'console', code);
  run(api, { log: value => printed.push(String(value)) });
  assert.equal(printed.join('\n') + '\n', output);
}
console.log(`WASM number forms PASS (${calls} catalogue forms, limits, rounding and page examples)`);
