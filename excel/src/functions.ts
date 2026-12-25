import { call, engine, excelError } from "./engine.ts";
import type { UncertainSpectrum } from "../../wasm/js/index.d.ts";

const MAX_COUNT = 2 ** 31;

function count(name: string, value: number): number {
  if (!Number.isInteger(value) || value < 0 || value > MAX_COUNT) {
    throw excelError("#NUM!", `${name} must be a whole number from 0 to ${String(MAX_COUNT)}`);
  }
  return value;
}

function rows(values: Float64Array | Float32Array): number[][] {
  const out: number[][] = [];
  for (let i = 0; i + 1 < values.length; i += 2) {
    out.push([values[i] ?? 0, values[i + 1] ?? 0]);
  }
  return out;
}

/**
 * Defining sum of the chirp z-transform.
 * @customfunction DIRECT
 * @param x Complex samples as real and imaginary pairs, row by row.
 * @param start First frequency in cycles per sample, from -1 to 1.
 * @param step Frequency step in cycles per sample, from -1 to 1.
 * @param m Number of output points, a whole number.
 * @returns Two columns, real and imaginary, one row per output point.
 */
export function direct(x: number[][], start: number, step: number, m: number): number[][] {
  return call(() => rows(engine().f64.cztDirect(x.flat(), start, step, count("m", m))));
}

/**
 * Number of complex scratch items for the fast transform.
 * @customfunction SCRATCH_LEN
 * @param n Number of input samples, a whole number.
 * @param m Number of output points, a whole number.
 * @returns Item count as a number, or as digit text above 2^53. #NUM! when n or m is 0.
 */
export function scratchLen(n: number, m: number): number | string {
  return call(() => {
    const length = engine().f64.cztScratchLen(count("n", n), count("m", m));
    if (length === null) {
      throw excelError("#NUM!", "no value: n and m must be above 0");
    }
    return length > BigInt(Number.MAX_SAFE_INTEGER) ? length.toString() : Number(length);
  });
}

/**
 * Fast chirp z-transform.
 * @customfunction CZT
 * @param x Complex samples as real and imaginary pairs, row by row.
 * @param start First frequency in cycles per sample.
 * @param step Frequency step in cycles per sample.
 * @param m Number of output points, a whole number.
 * @returns Two columns, real and imaginary, one row per output point.
 */
export function czt(x: number[][], start: number, step: number, m: number): number[][] {
  return call(() => rows(engine().f64.czt(x.flat(), start, step, count("m", m))));
}

/**
 * Fast chirp z-transform of consecutive rows.
 * @customfunction CZT_BATCH
 * @param x Complex samples of all rows as real and imaginary pairs, row by row.
 * @param n Input row length in samples, a whole number.
 * @param start First frequency in cycles per sample.
 * @param step Frequency step in cycles per sample.
 * @param m Output row length in points, a whole number.
 * @returns Two columns, real and imaginary, all output rows one after the other.
 */
export function cztBatch(
  x: number[][],
  n: number,
  start: number,
  step: number,
  m: number,
): number[][] {
  return call(() =>
    rows(engine().f64.cztBatch(x.flat(), count("n", n), start, step, count("m", m))),
  );
}

function uncertain(result: UncertainSpectrum): number[][] {
  const out: number[][] = [];
  const { values, variance } = result;
  for (let i = 0; i < values.length / 2; i += 1) {
    out.push([
      values[2 * i] ?? 0,
      values[2 * i + 1] ?? 0,
      variance[3 * i] ?? 0,
      variance[3 * i + 1] ?? 0,
      variance[3 * i + 2] ?? 0,
    ]);
  }
  return out;
}

function column(values: Float64Array | Float32Array): number[][] {
  return Array.from(values, (v) => [v]);
}

/**
 * Fractional Fourier sum, not the optics transform.
 * @customfunction FRFT
 * @param x Complex samples as real and imaginary pairs, row by row.
 * @param alpha Fraction of a turn, a number; 1/n gives the inverse.
 * @param m Number of output points, a whole number.
 * @returns Two columns, real and imaginary, one row per output point.
 */
export function frft(x: number[][], alpha: number, m: number): number[][] {
  return call(() => rows(engine().f64.frft(x.flat(), alpha, count("m", m))));
}

/**
 * Inverse of the fractional Fourier sum at alpha = 1/n.
 * @customfunction FRFT_INVERSE
 * @param x Complex samples as real and imaginary pairs, row by row.
 * @returns Two columns, real and imaginary, one row per sample.
 */
export function frftInverse(x: number[][]): number[][] {
  return call(() => rows(engine().f64.frftInverse(x.flat())));
}

/**
 * Discrete-time Fourier transform on a band of frequencies.
 * @customfunction DTFT_BAND
 * @param x Complex samples as real and imaginary pairs, row by row.
 * @param start First frequency in cycles per sample.
 * @param step Frequency step in cycles per sample.
 * @param m Number of output points, a whole number.
 * @returns Two columns, real and imaginary, one row per output point.
 */
export function dtftBand(x: number[][], start: number, step: number, m: number): number[][] {
  return call(() => rows(engine().f64.dtftBand(x.flat(), start, step, count("m", m))));
}

/**
 * Band transform of real samples in cycles per sample.
 * @customfunction DTFT_BAND_REAL
 * @param x Real samples, as a range.
 * @param start First frequency in cycles per sample.
 * @param step Frequency step in cycles per sample.
 * @param m Number of output points, a whole number.
 * @returns Two columns, real and imaginary, one row per output point.
 */
export function dtftBandReal(
  x: number[][],
  start: number,
  step: number,
  m: number,
): number[][] {
  return call(() =>
    rows(engine().f64.dtftBand(x.flat(), start, step, count("m", m), undefined, true)),
  );
}

/**
 * Transform at the points z_k = a * w^(-k) of a spiral.
 * @customfunction CZT_SPIRAL
 * @param x Complex samples as real and imaginary pairs, row by row.
 * @param a Start point, one row or column: real and imaginary part.
 * @param w Ratio, one row or column: real and imaginary part.
 * @param m Number of output points, a whole number.
 * @returns Two columns, real and imaginary, one row per output point.
 */
export function cztSpiral(x: number[][], a: number[][], w: number[][], m: number): number[][] {
  return call(() => rows(engine().f64.cztSpiral(x.flat(), a.flat(), w.flat(), count("m", m))));
}

/**
 * Equally spaced frequencies from low to high.
 * @customfunction BAND_FREQUENCIES
 * @param low First frequency, in the unit of the rate.
 * @param high Last frequency, in the unit of the rate.
 * @param includeHigh TRUE for a closed interval, FALSE to leave out high.
 * @param m Number of frequencies, a whole number.
 * @returns One column of frequencies.
 */
export function bandFrequencies(
  low: number,
  high: number,
  includeHigh: boolean,
  m: number,
): number[][] {
  return call(() => column(engine().f64.bandFrequencies(low, high, includeHigh, count("m", m))));
}

/**
 * Transform of a real signal from low to high.
 * @customfunction ZOOM_FFT
 * @param x Real samples, as a range.
 * @param low First frequency, in the unit of the rate.
 * @param high Last frequency, in the unit of the rate.
 * @param rate Sample rate, above 0.
 * @param includeHigh TRUE for a closed interval.
 * @param m Number of output points, a whole number.
 * @returns Two columns, real and imaginary, one row per output point.
 */
export function zoomFft(
  x: number[][],
  low: number,
  high: number,
  rate: number,
  includeHigh: boolean,
  m: number,
): number[][] {
  return call(() =>
    rows(engine().f64.zoomFft(x.flat(), low, high, rate, includeHigh, count("m", m))),
  );
}

/**
 * Chirp z-transform with exact variances.
 * @customfunction CZT_U
 * @param x Complex samples as real and imaginary pairs, row by row.
 * @param stdDev Standard deviation of each sample component, 0 or more.
 * @param start First frequency in cycles per sample.
 * @param step Frequency step in cycles per sample.
 * @param m Number of output points, a whole number.
 * @returns Five columns per point: real, imaginary, variance of real, variance of imaginary, covariance.
 */
export function cztU(
  x: number[][],
  stdDev: number,
  start: number,
  step: number,
  m: number,
): number[][] {
  return call(() => uncertain(engine().f64.cztU(x.flat(), stdDev, start, step, count("m", m))));
}

/**
 * Fractional Fourier sum with exact variances.
 * @customfunction FRFT_U
 * @param x Complex samples as real and imaginary pairs, row by row.
 * @param stdDev Standard deviation of each sample component, 0 or more.
 * @param alpha Fraction of a turn, a number.
 * @param m Number of output points, a whole number.
 * @returns Five columns per point: real, imaginary, variance of real, variance of imaginary, covariance.
 */
export function frftU(x: number[][], stdDev: number, alpha: number, m: number): number[][] {
  return call(() => uncertain(engine().f64.frftU(x.flat(), stdDev, alpha, count("m", m))));
}

/**
 * Band transform with exact variances.
 * @customfunction DTFT_BAND_U
 * @param x Complex samples as real and imaginary pairs, row by row.
 * @param stdDev Standard deviation of each sample component, 0 or more.
 * @param start First frequency in cycles per sample.
 * @param step Frequency step in cycles per sample.
 * @param m Number of output points, a whole number.
 * @returns Five columns per point: real, imaginary, variance of real, variance of imaginary, covariance.
 */
export function dtftBandU(
  x: number[][],
  stdDev: number,
  start: number,
  step: number,
  m: number,
): number[][] {
  return call(() =>
    uncertain(engine().f64.dtftBandU(x.flat(), stdDev, start, step, count("m", m))),
  );
}

/**
 * Band transform of real samples with exact variances.
 * @customfunction DTFT_BAND_REAL_U
 * @param x Real samples, as a range.
 * @param stdDev Standard deviation of each sample, 0 or more.
 * @param start First frequency in cycles per sample.
 * @param step Frequency step in cycles per sample.
 * @param m Number of output points, a whole number.
 * @returns Five columns per point: real, imaginary, variance of real, variance of imaginary, covariance.
 */
export function dtftBandRealU(
  x: number[][],
  stdDev: number,
  start: number,
  step: number,
  m: number,
): number[][] {
  return call(() =>
    uncertain(engine().f64.dtftBandU(x.flat(), stdDev, start, step, count("m", m), true)),
  );
}

/**
 * Zoom transform of a real signal with exact variances.
 * @customfunction ZOOM_FFT_U
 * @param x Real samples, as a range.
 * @param stdDev Standard deviation of each sample, 0 or more.
 * @param low First frequency, in the unit of the rate.
 * @param high Last frequency, in the unit of the rate.
 * @param rate Sample rate, above 0.
 * @param includeHigh TRUE for a closed interval.
 * @param m Number of output points, a whole number.
 * @returns Five columns per point: real, imaginary, variance of real, variance of imaginary, covariance.
 */
export function zoomFftU(
  x: number[][],
  stdDev: number,
  low: number,
  high: number,
  rate: number,
  includeHigh: boolean,
  m: number,
): number[][] {
  return call(() =>
    uncertain(engine().f64.zoomFftU(x.flat(), stdDev, low, high, rate, includeHigh, count("m", m))),
  );
}

/**
 * First-order uncertainty of amplitude and phase of one complex value.
 * @customfunction AMPLITUDE_PHASE_U
 * @param value Real and imaginary part, one row or column.
 * @param variance Variance of real, variance of imaginary and covariance, one row or column.
 * @returns One row: amplitude uncertainty, phase uncertainty in radians.
 */
export function amplitudePhaseU(value: number[][], variance: number[][]): number[][] {
  return call(() => [Array.from(engine().f64.amplitudePhaseU(value.flat(), variance.flat()))]);
}
