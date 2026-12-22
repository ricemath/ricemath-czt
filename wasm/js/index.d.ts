/** Flat components: real, imaginary, real, imaginary. */
export type Values = readonly number[] | Float32Array | Float64Array;
/** A nonnegative integer. Use bigint above Number.MAX_SAFE_INTEGER. */
export type Count = number | bigint;
/** Rust error details, or a JavaScript input validation error. */
export class CztError extends Error {
  readonly kind: string;
  readonly argument: string;
  readonly reason: string;
  constructor(kind: string, argument: string, reason: string);
}
/** Functions use f64 by default, or f32 when selected at load time. */
export interface CztApi {
  /** Make the complex number re + i im. */
  complex(re: number, im: number): Float64Array | Float32Array;
  /** Defining sum at start + k * step cycles per sample. */
  cztDirect(x: Values, start: number, step: number, m: Count): Float64Array | Float32Array;
  /** Fast chirp z-transform. Scratch memory is managed by the package. */
  czt(x: Values, start: number, step: number, m: Count): Float64Array | Float32Array;
  /** Needed complex scratch items. Null means a zero input count, a zero output count, or overflow in Wasm32. */
  cztScratchLen(n: Count, m: Count): bigint | null;
  /** Transform at z_k = a * w**(-k). a and w each have two components. */
  cztSpiral(x: Values, a: Values, w: Values, m: Count): Float64Array | Float32Array;
  /** Real signal transform from low to high, in the same units as rate. */
  zoomFft(x: Values, low: number, high: number, rate: number, includeHigh: boolean,
    m: Count): Float64Array | Float32Array;
  /** Equally spaced frequencies. includeHigh selects a closed interval. */
  bandFrequencies(low: number, high: number, includeHigh: boolean,
    m: Count): Float64Array | Float32Array;
}
/** Load the package binary, supplied bytes, or a compiled module. No wasm-bindgen is used. */
export function createCzt(source?: BufferSource | WebAssembly.Module | URL,
  precision?: 32 | 64): Promise<CztApi>;
