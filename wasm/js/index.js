/** @typedef {import('./index.js').Values} Values */
/** @typedef {import('./index.js').Count} Count */
/** @typedef {import('./index.js').CztApi} CztApi */
/**
 * @typedef {object} Protocol
 * @property {() => void} release
 * @property {(v: number) => number} push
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

/** @param {Protocol} wasm @param {32 | 64} precision @returns {CztApi} */
function functions(wasm, precision) {
  const ArrayType = precision === 32 ? Float32Array : Float64Array;
  /** @param {number} mode @param {Values} x @param {number[]} params @param {Count} m */
  function call(mode, x, params, m) {
    try {
      validate(x, 'x', mode === 3 ? 1 : 2);
      const size = length(m, 'm');
      for (const v of params) {
        if (typeof v !== 'number') throw new CztError('InvalidInput', 'parameters', 'must be numbers');
      }
      for (const v of x) if (wasm.push(v) === 0) failed(wasm);
      params.forEach((v, i) => wasm.parameter(i, v));
      if (wasm.run(mode, precision, size) !== 0) failed(wasm);
      const result = new ArrayType(size * (mode === 4 ? 1 : 2));
      for (let i = 0; i < result.length; i++) result[i] = wasm.output(i);
      return result;
    } finally {
      wasm.release();
    }
  }
  return {
    complex: (re, im) => new ArrayType([re, im]),
    cztDirect: (x, start, step, m) => call(0, x, [start, step], m),
    czt: (x, start, step, m) => call(1, x, [start, step], m),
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
    zoomFft: (x, low, high, rate, includeHigh, m) => call(3, x, [low, high, rate, Number(includeHigh)], m),
    bandFrequencies: (low, high, includeHigh, m) => call(4, [], [low, high, Number(includeHigh)], m),
  };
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
  return functions(wasm, precision);
}
