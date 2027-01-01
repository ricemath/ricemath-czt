import { numberForms } from './number-forms.js';

/** @typedef {import('./index.js').Values} Values */
/** @typedef {import('./index.js').Count} Count */
/** @typedef {import('./index.js').CztApi} CztApi */
/**
 * @typedef {object} Protocol
 * @property {() => void} release
 * @property {(v: number) => number} push
 * @property {(v: number) => number} push_std_dev
 * @property {(i: number, v: number) => void} parameter
 * @property {(mode: number, precision: number, m: number) => number} run
 * @property {(i: number) => number} output
 * @property {(field: number, i: number) => number} error_byte
 * @property {(n: number, m: number) => bigint} scratch_len
 */

/** A rejected call, with its kind, argument and reason. */
export class CztError extends Error {
  /** @param {string} kind @param {string} argument @param {string} reason */
  constructor(kind, argument, reason) {
    super(`${kind}: ${argument}: ${reason}`);
    this.name = 'CztError';
    this.kind = kind;
    this.argument = argument;
    this.reason = reason;
  }
}

/** @param {Count} value @param {string} name @returns {bigint} */
function count(value, name) {
  if (typeof value === 'bigint') {
    if (value >= 0n) return value;
  } else if (typeof value === 'number' && Number.isSafeInteger(value) && value >= 0) {
    return BigInt(value);
  }
  throw new CztError('InvalidInput', name, 'must be a nonnegative safe integer or bigint');
}

/** @param {Count} value @param {string} name @returns {number} */
function length(value, name) {
  const n = count(value, name);
  if (n > 0xffffffffn) throw new CztError('Overflow', name, 'does not fit in Wasm32');
  return Number(n);
}

/** @param {Values} values @param {string} name @param {number} multiple */
function validate(values, name, multiple) {
  if (!(Array.isArray(values) || values instanceof Float64Array || values instanceof Float32Array)) {
    throw new CztError('InvalidInput', name, 'must be a number array or float typed array');
  }
  if (values.length % multiple !== 0) {
    throw new CztError('Length', name, 'must contain real and imaginary pairs');
  }
  for (const v of values) {
    if (typeof v !== 'number') throw new CztError('InvalidInput', name, 'must contain numbers');
  }
}

/** @param {Protocol} wasm @param {number} field @returns {string} */
function text(wasm, field) {
  const bytes = [];
  for (let i = 0, byte; (byte = wasm.error_byte(field, i)) !== 0; i++) bytes.push(byte);
  return new TextDecoder().decode(new Uint8Array(bytes));
}

/** @param {Protocol} wasm @returns {never} */
function failed(wasm) {
  throw new CztError(text(wasm, 0), text(wasm, 1), text(wasm, 2));
}

/** @param {Protocol} wasm @param {32 | 64} precision
 * @param {boolean} [round] @returns {CztApi} */
function functions(wasm, precision, round = false) {
  const ArrayType = precision === 32 ? Float32Array : Float64Array;
  /** @param {number} mode @param {Values} x @param {number[]} params @param {Count} m
   * @param {import('./index.js').StdDev} [stdDev]
   * @returns {import('./index.js').Spectrum | import('./index.js').UncertainSpectrum} */
  function call(mode, x, params, m, stdDev) {
    try {
      const real = [3, 7, 22, 24].includes(mode);
      validate(x, 'x', real ? 1 : 2);
      const size = length(m, 'm');
      for (const v of params) {
        if (typeof v !== 'number') throw new CztError('InvalidInput', 'parameters', 'must be numbers');
      }
      if (mode >= 20) {
        const sigma = typeof stdDev === 'number' ? (real ? [stdDev] : [stdDev, stdDev]) : stdDev;
        if (sigma === undefined) throw new CztError('InvalidInput', 'std_dev', 'is required');
        validate(sigma, 'std_dev', real ? 1 : 2);
        const count = real ? x.length : x.length / 2;
        if (sigma.length !== (real ? 1 : 2) && sigma.length !== count * (real ? 1 : 2)) {
          throw new CztError('Length', 'std_dev', 'must have one item or one per sample');
        }
        for (const v of sigma) {
          if (!Number.isFinite(v) || v < 0) throw new CztError('InvalidInput', 'std_dev', 'must be finite and nonnegative');
          if (wasm.push_std_dev(round ? Math.fround(v) : v) === 0) failed(wasm);
        }
      }
      for (const v of x) if (wasm.push(round ? Math.fround(v) : v) === 0) failed(wasm);
      params.forEach((v, i) => wasm.parameter(i, round && !(mode === 9 && i === 2) ? Math.fround(v) : v));
      if (wasm.run(mode, precision, size) !== 0) failed(wasm);
      const result = new ArrayType(size * (mode === 4 ? 1 : 2));
      for (let i = 0; i < result.length; i++) result[i] = wasm.output(i);
      if (mode >= 20) {
        const variance = new ArrayType(size * 3);
        for (let i = 0; i < variance.length; i++) variance[i] = wasm.output(result.length + i);
        return { values: result, variance };
      }
      return result;
    } finally {
      wasm.release();
    }
  }
  return /** @type {CztApi} */ ({
    complex: (re, im) => new ArrayType([re, im]),
    cztDirect: (x, start, step, m) => call(0, x, [start, step], m),
    czt: (x, start, step, m, stdDev) => call(stdDev === undefined ? 1 : 20, x, [start, step], m, stdDev),
    cztU: (x, stdDev, start, step, m) => call(20, x, [start, step], m, stdDev),
    frft: (x, alpha, m = x.length / 2, stdDev) => call(stdDev === undefined ? 5 : 21, x, [alpha], m, stdDev),
    frftU: (x, stdDev, alpha, m = x.length / 2) => call(21, x, [alpha], m, stdDev),
    frftInverse: x => call(6, x, [], x.length / 2),
    dtftBand: (x, start, step, m, stdDev, real = false) => call(stdDev === undefined ? (real ? 7 : 8) : (real ? 22 : 23), x, [start, step], m, stdDev),
    dtftBandU: (x, stdDev, start, step, m, real = false) => call(real ? 22 : 23, x, [start, step], m, stdDev),
    cztBatch: (x, n, start, step, m) => {
      const row = length(n, 'n');
      validate(x, 'x', 2);
      if (row === 0 || x.length === 0 || x.length % (2 * row) !== 0) {
        throw new CztError('Length', 'n', 'must divide a nonempty input into rows');
      }
      return call(9, x, [start, step, row], BigInt(x.length / (2 * row)) * count(m, 'm'));
    },
    amplitudePhaseU: (value, variance) => {
      validate(value, 'value', 2);
      validate(variance, 'variance', 1);
      if (value.length !== 2 || variance.length !== 3) throw new CztError('Length', 'variance', 'needs two value components and three variance components');
      return call(10, [], [...value, ...variance], 1);
    },
    cztScratchLen: (n, m) => {
      const nn = count(n, 'n'), mm = count(m, 'm');
      if (nn > 0xffffffffn || mm > 0xffffffffn) return null;
      const result = wasm.scratch_len(Number(nn), Number(mm));
      return result < 0n ? null : result;
    },
    cztSpiral: (x, a, w, m) => {
      validate(a, 'a', 2);
      validate(w, 'w', 2);
      if (a.length !== 2 || w.length !== 2) {
        throw new CztError('Length', a.length !== 2 ? 'a' : 'w', 'must have two components');
      }
      return call(2, x, [...a, ...w], m);
    },
    zoomFft: (x, low, high, rate, includeHigh, m, stdDev) => call(stdDev === undefined ? 3 : 24, x, [low, high, rate, Number(includeHigh)], m, stdDev),
    zoomFftU: (x, stdDev, low, high, rate, includeHigh, m) => call(24, x, [low, high, rate, Number(includeHigh)], m, stdDev),
    bandFrequencies: (low, high, includeHigh, m) => call(4, [], [low, high, Number(includeHigh)], m),
  });
}

/**
 * Load bytes or a module in Node. In a browser the default URL loads the adjacent binary.
 * @param {BufferSource | WebAssembly.Module | URL} [source]
 * @param {32 | 64} [precision]
 * @returns {Promise<CztApi>}
 */
export async function createCzt(source = new URL('./ricemath_czt.wasm', import.meta.url), precision = 64) {
  if (precision !== 32 && precision !== 64) {
    throw new CztError('InvalidInput', 'precision', 'must be 32 or 64');
  }
  if (source instanceof URL) source = await (await fetch(source)).arrayBuffer();
  const instance = source instanceof WebAssembly.Module
    ? await WebAssembly.instantiate(source, {})
    : (await WebAssembly.instantiate(source, {})).instance;
  const wasm = /** @type {Protocol} */ (/** @type {unknown} */ (instance.exports));
  const api = functions(wasm, precision);
  return Object.assign(api, numberForms(functions(wasm, 32, true), functions(wasm, 64)));
}
