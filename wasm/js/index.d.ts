import type { CztForms } from './number-forms.js';
export type { ExactInput, Ratio } from './number-forms.js';

/** Flat components: real, imaginary, real, imaginary. */
export type Values = readonly number[] | Float32Array | Float64Array;
/** A typed spectrum in the selected precision. */
export type Spectrum = Float64Array | Float32Array;
/** One uncertainty for all components, or real values / complex pairs per sample. */
export type StdDev = number | Values;
/** Exact variances. variance has triples: real variance, imaginary variance, covariance. */
export interface UncertainSpectrum { values: Spectrum; variance: Spectrum; }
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
export interface CztApi extends CztForms {
  /** Make the complex number re + i im. */
  complex(re: number, im: number): Float64Array | Float32Array;
  /** Defining sum at start + k * step cycles per sample. */
  cztDirect(x: Values, start: number, step: number, m: Count): Float64Array | Float32Array;
  /** Fast chirp z-transform. Scratch memory is managed by the package. */
  czt(x: Values, start: number, step: number, m: Count): Float64Array | Float32Array;
  czt(x: Values, start: number, step: number, m: Count, stdDev: StdDev): UncertainSpectrum;
  /** Explicit uncertainty version; independent sample components. */
  cztU(x: Values, stdDev: StdDev, start: number, step: number, m: Count): UncertainSpectrum;
  /** Fractional Fourier sum, not the optics transform. */
  frft(x: Values, alpha: number, m?: Count): Spectrum;
  frft(x: Values, alpha: number, m: Count, stdDev: StdDev): UncertainSpectrum;
  frftU(x: Values, stdDev: StdDev, alpha: number, m?: Count): UncertainSpectrum;
  /** Inverse at alpha = 1/n. */
  frftInverse(x: Values): Spectrum;
  /** Band in cycles per sample. Set real to true for real sample input. */
  dtftBand(x: Values, start: number, step: number, m: Count, stdDev?: undefined, real?: boolean): Spectrum;
  dtftBand(x: Values, start: number, step: number, m: Count, stdDev: StdDev, real?: boolean): UncertainSpectrum;
  dtftBandU(x: Values, stdDev: StdDev, start: number, step: number, m: Count, real?: boolean): UncertainSpectrum;
  /** Flat consecutive rows. n is the input row length, m is the output row length. */
  cztBatch(x: Values, n: Count, start: number, step: number, m: Count): Spectrum;
  /** First derivative estimates: amplitude uncertainty, phase uncertainty in radians. */
  amplitudePhaseU(value: Values, variance: Values): Spectrum;
  /** Needed complex scratch items. Null means a zero input count, a zero output count, or overflow in Wasm32. */
  cztScratchLen(n: Count, m: Count): bigint | null;
  /** Transform at z_k = a * w**(-k). a and w each have two components. */
  cztSpiral(x: Values, a: Values, w: Values, m: Count): Float64Array | Float32Array;
  /** Real signal transform from low to high, in the same units as rate. */
  zoomFft(x: Values, low: number, high: number, rate: number, includeHigh: boolean,
    m: Count): Float64Array | Float32Array;
  zoomFft(x: Values, low: number, high: number, rate: number, includeHigh: boolean,
    m: Count, stdDev: StdDev): UncertainSpectrum;
  zoomFftU(x: Values, stdDev: StdDev, low: number, high: number, rate: number,
    includeHigh: boolean, m: Count): UncertainSpectrum;
  /** Equally spaced frequencies. includeHigh selects a closed interval. */
  bandFrequencies(low: number, high: number, includeHigh: boolean,
    m: Count): Float64Array | Float32Array;
}
/** Load the package binary, supplied bytes, or a compiled module. No wasm-bindgen is used. */
export function createCzt(source?: BufferSource | WebAssembly.Module | URL,
  precision?: 32 | 64): Promise<CztApi>;
