package com.ricemath.czt.kotlin

import com.ricemath.czt.Czt as JavaCzt

/** The kind of a failed call: `INVALID_INPUT`, `LENGTH`, `OVERFLOW`, `NULL_POINTER` or `INTERNAL`. */
typealias ErrorKind = com.ricemath.czt.ErrorKind

/** The error of a rejected call. It has `kind`, `argument` and `reason`. */
typealias CztException = com.ricemath.czt.CztException

/**
 * A complex result with the variance of each output.
 *
 * @property values the outputs as pairs: real part, imaginary part
 * @property variance the variances as triples: real part, imaginary part, covariance
 */
class Uncertain(val values: DoubleArray, val variance: DoubleArray)

/**
 * A complex result with the variance of each output, for floats.
 *
 * @property values the outputs as pairs: real part, imaginary part
 * @property variance the variances as triples: real part, imaginary part, covariance
 */
class Uncertain32(val values: FloatArray, val variance: FloatArray)

/**
 * The standard uncertainty of the amplitude and of the phase.
 *
 * @property amplitude the standard uncertainty of the amplitude
 * @property phase the standard uncertainty of the phase, in radians
 */
class AmplitudePhase(val amplitude: Double, val phase: Double)

/**
 * The standard uncertainty of the amplitude and of the phase, for floats.
 *
 * @property amplitude the standard uncertainty of the amplitude
 * @property phase the standard uncertainty of the phase, in radians
 */
class AmplitudePhase32(val amplitude: Float, val phase: Float)

private fun com.ricemath.czt.Uncertain.named() = Uncertain(values(), variance())

private fun com.ricemath.czt.Uncertain32.named() = Uncertain32(values(), variance())

/**
 * Return the size of the scratch space of [czt], in complex items.
 *
 * @param n the number of input samples
 * @param m the number of outputs
 * @return the size, or null when it does not fit
 */
fun cztScratchLen(n: Long, m: Long): Long? {
    val size = JavaCzt.cztScratchLen(n, m)
    return if (size.isPresent) size.asLong else null
}

/**
 * Return the transform of [x] by the defining sum. Frequencies are in cycles per sample.
 * @param x the argument `x`
 * @param start the argument `start`
 * @param step the argument `step`
 * @param m the argument `m`
 * @return the result
 * @throws CztException when the C library rejects an argument
 */
fun cztDirect(x: DoubleArray, start: Double = 0.0, step: Double, m: Int): DoubleArray =
    JavaCzt.cztDirect(x, start, step, m)

/**
 * Return the fast transform of [x], by the method of Bluestein.
 * @param x the argument `x`
 * @param start the argument `start`
 * @param step the argument `step`
 * @param m the argument `m`
 * @return the result
 * @throws CztException when the C library rejects an argument
 */
fun czt(x: DoubleArray, start: Double = 0.0, step: Double, m: Int): DoubleArray =
    JavaCzt.czt(x, start, step, m)

/**
 * Return the transform of [x] on a spiral with start point a and ratio w.
 * @param x the argument `x`
 * @param aRe the argument `aRe`
 * @param aIm the argument `aIm`
 * @param wRe the argument `wRe`
 * @param wIm the argument `wIm`
 * @param m the argument `m`
 * @return the result
 * @throws CztException when the C library rejects an argument
 */
fun cztSpiral(x: DoubleArray, aRe: Double, aIm: Double = 0.0, wRe: Double, wIm: Double = 0.0, m: Int): DoubleArray =
    JavaCzt.cztSpiral(x, aRe, aIm, wRe, wIm, m)

/**
 * Return [m] equally spaced frequencies of a band, in cycles per sample. A true [includeHigh] includes [high].
 * @param low the argument `low`
 * @param high the argument `high`
 * @param includeHigh the argument `includeHigh`
 * @param m the argument `m`
 * @return the result
 * @throws CztException when the C library rejects an argument
 */
fun bandFrequencies(low: Double, high: Double, includeHigh: Boolean = false, m: Int): DoubleArray =
    JavaCzt.bandFrequencies(low, high, includeHigh, m)

/**
 * Return the transform of the real signal [x] in a band.
 * @param x the argument `x`
 * @param low the argument `low`
 * @param high the argument `high`
 * @param rate the argument `rate`
 * @param includeHigh the argument `includeHigh`
 * @param m the argument `m`
 * @return the result
 * @throws CztException when the C library rejects an argument
 */
fun zoomFft(x: DoubleArray, low: Double, high: Double, rate: Double, includeHigh: Boolean = false, m: Int): DoubleArray =
    JavaCzt.zoomFft(x, low, high, rate, includeHigh, m)

/**
 * Return the fractional Fourier sum of [x] at [alpha].
 * @param x the argument `x`
 * @param alpha the argument `alpha`
 * @return the result
 * @throws CztException when the C library rejects an argument
 */
fun frft(x: DoubleArray, alpha: Double): DoubleArray =
    JavaCzt.frft(x, alpha)

/**
 * Return the inverse of the fractional sum at alpha = 1/n.
 * @param x the argument `x`
 * @return the result
 * @throws CztException when the C library rejects an argument
 */
fun frftInverse(x: DoubleArray): DoubleArray =
    JavaCzt.frftInverse(x)

/**
 * Return the transform of the complex samples [x] in a band, in cycles per sample.
 * @param x the argument `x`
 * @param start the argument `start`
 * @param step the argument `step`
 * @param m the argument `m`
 * @return the result
 * @throws CztException when the C library rejects an argument
 */
fun dtftBand(x: DoubleArray, start: Double = 0.0, step: Double, m: Int): DoubleArray =
    JavaCzt.dtftBand(x, start, step, m)

/**
 * Return the transform of the real samples [x] in a band, in cycles per sample.
 * @param x the argument `x`
 * @param start the argument `start`
 * @param step the argument `step`
 * @param m the argument `m`
 * @return the result
 * @throws CztException when the C library rejects an argument
 */
fun dtftBandReal(x: DoubleArray, start: Double = 0.0, step: Double, m: Int): DoubleArray =
    JavaCzt.dtftBandReal(x, start, step, m)

/**
 * Return the fast transform of rows of length [n] that share one chirp. The result holds [m] outputs for each row.
 * @param x the argument `x`
 * @param n the argument `n`
 * @param start the argument `start`
 * @param step the argument `step`
 * @param m the argument `m`
 * @return the result
 * @throws CztException when the C library rejects an argument
 */
fun cztBatch(x: DoubleArray, n: Int, start: Double = 0.0, step: Double, m: Int): DoubleArray =
    JavaCzt.cztBatch(x, n, start, step, m)

/**
 * Return the fast transform of [x] with the variance of each output. [sd] is the standard uncertainty of each sample.
 * @param x the argument `x`
 * @param sd the argument `sd`
 * @param start the argument `start`
 * @param step the argument `step`
 * @param m the argument `m`
 * @return the result
 * @throws CztException when the C library rejects an argument
 */
fun cztU(x: DoubleArray, sd: DoubleArray, start: Double = 0.0, step: Double, m: Int): Uncertain =
    JavaCzt.cztU(x, sd, start, step, m).named()

/**
 * Return the fractional Fourier sum with the variance of each output. [sd] is the standard uncertainty of each sample.
 * @param x the argument `x`
 * @param sd the argument `sd`
 * @param alpha the argument `alpha`
 * @return the result
 * @throws CztException when the C library rejects an argument
 */
fun frftU(x: DoubleArray, sd: DoubleArray, alpha: Double): Uncertain =
    JavaCzt.frftU(x, sd, alpha).named()

/**
 * Return the band transform of complex samples with the variance of each output.
 * @param x the argument `x`
 * @param sd the argument `sd`
 * @param start the argument `start`
 * @param step the argument `step`
 * @param m the argument `m`
 * @return the result
 * @throws CztException when the C library rejects an argument
 */
fun dtftBandU(x: DoubleArray, sd: DoubleArray, start: Double = 0.0, step: Double, m: Int): Uncertain =
    JavaCzt.dtftBandU(x, sd, start, step, m).named()

/**
 * Return the band transform of real samples with the variance of each output.
 * @param x the argument `x`
 * @param sd the argument `sd`
 * @param start the argument `start`
 * @param step the argument `step`
 * @param m the argument `m`
 * @return the result
 * @throws CztException when the C library rejects an argument
 */
fun dtftBandRealU(x: DoubleArray, sd: DoubleArray, start: Double = 0.0, step: Double, m: Int): Uncertain =
    JavaCzt.dtftBandRealU(x, sd, start, step, m).named()

/**
 * Return the transform of a real signal in a band with the variance of each output.
 * @param x the argument `x`
 * @param sd the argument `sd`
 * @param low the argument `low`
 * @param high the argument `high`
 * @param rate the argument `rate`
 * @param includeHigh the argument `includeHigh`
 * @param m the argument `m`
 * @return the result
 * @throws CztException when the C library rejects an argument
 */
fun zoomFftU(x: DoubleArray, sd: DoubleArray, low: Double, high: Double, rate: Double, includeHigh: Boolean = false, m: Int): Uncertain =
    JavaCzt.zoomFftU(x, sd, low, high, rate, includeHigh, m).named()

/**
 * Return the standard uncertainty of the amplitude and of the phase of the value re + i im, from its variances and its covariance.
 * @param re the argument `re`
 * @param im the argument `im`
 * @param varRe the argument `varRe`
 * @param varIm the argument `varIm`
 * @param cov the argument `cov`
 * @return the result
 * @throws CztException when the C library rejects an argument
 */
fun amplitudePhaseU(re: Double, im: Double = 0.0, varRe: Double, varIm: Double = 0.0, cov: Double = 0.0): AmplitudePhase =
    JavaCzt.amplitudePhaseU(re, im, varRe, varIm, cov).let { AmplitudePhase(it.amplitude(), it.phase()) }

/**
 * Return the transform of [x] by the defining sum. Frequencies are in cycles per sample. For floats.
 * @param x the argument `x`
 * @param start the argument `start`
 * @param step the argument `step`
 * @param m the argument `m`
 * @return the result
 * @throws CztException when the C library rejects an argument
 */
fun cztDirect(x: FloatArray, start: Float = 0.0f, step: Float, m: Int): FloatArray =
    JavaCzt.cztDirect(x, start, step, m)

/**
 * Return the fast transform of [x], by the method of Bluestein. For floats.
 * @param x the argument `x`
 * @param start the argument `start`
 * @param step the argument `step`
 * @param m the argument `m`
 * @return the result
 * @throws CztException when the C library rejects an argument
 */
fun czt(x: FloatArray, start: Float = 0.0f, step: Float, m: Int): FloatArray =
    JavaCzt.czt(x, start, step, m)

/**
 * Return the transform of [x] on a spiral with start point a and ratio w. For floats.
 * @param x the argument `x`
 * @param aRe the argument `aRe`
 * @param aIm the argument `aIm`
 * @param wRe the argument `wRe`
 * @param wIm the argument `wIm`
 * @param m the argument `m`
 * @return the result
 * @throws CztException when the C library rejects an argument
 */
fun cztSpiral(x: FloatArray, aRe: Float, aIm: Float = 0.0f, wRe: Float, wIm: Float = 0.0f, m: Int): FloatArray =
    JavaCzt.cztSpiral(x, aRe, aIm, wRe, wIm, m)

/**
 * Return [m] equally spaced frequencies of a band, in cycles per sample. A true [includeHigh] includes [high]. For floats.
 * @param low the argument `low`
 * @param high the argument `high`
 * @param includeHigh the argument `includeHigh`
 * @param m the argument `m`
 * @return the result
 * @throws CztException when the C library rejects an argument
 */
fun bandFrequencies(low: Float, high: Float, includeHigh: Boolean = false, m: Int): FloatArray =
    JavaCzt.bandFrequencies(low, high, includeHigh, m)

/**
 * Return the transform of the real signal [x] in a band. For floats.
 * @param x the argument `x`
 * @param low the argument `low`
 * @param high the argument `high`
 * @param rate the argument `rate`
 * @param includeHigh the argument `includeHigh`
 * @param m the argument `m`
 * @return the result
 * @throws CztException when the C library rejects an argument
 */
fun zoomFft(x: FloatArray, low: Float, high: Float, rate: Float, includeHigh: Boolean = false, m: Int): FloatArray =
    JavaCzt.zoomFft(x, low, high, rate, includeHigh, m)

/**
 * Return the fractional Fourier sum of [x] at [alpha]. For floats.
 * @param x the argument `x`
 * @param alpha the argument `alpha`
 * @return the result
 * @throws CztException when the C library rejects an argument
 */
fun frft(x: FloatArray, alpha: Float): FloatArray =
    JavaCzt.frft(x, alpha)

/**
 * Return the inverse of the fractional sum at alpha = 1/n. For floats.
 * @param x the argument `x`
 * @return the result
 * @throws CztException when the C library rejects an argument
 */
fun frftInverse(x: FloatArray): FloatArray =
    JavaCzt.frftInverse(x)

/**
 * Return the transform of the complex samples [x] in a band, in cycles per sample. For floats.
 * @param x the argument `x`
 * @param start the argument `start`
 * @param step the argument `step`
 * @param m the argument `m`
 * @return the result
 * @throws CztException when the C library rejects an argument
 */
fun dtftBand(x: FloatArray, start: Float = 0.0f, step: Float, m: Int): FloatArray =
    JavaCzt.dtftBand(x, start, step, m)

/**
 * Return the transform of the real samples [x] in a band, in cycles per sample. For floats.
 * @param x the argument `x`
 * @param start the argument `start`
 * @param step the argument `step`
 * @param m the argument `m`
 * @return the result
 * @throws CztException when the C library rejects an argument
 */
fun dtftBandReal(x: FloatArray, start: Float = 0.0f, step: Float, m: Int): FloatArray =
    JavaCzt.dtftBandReal(x, start, step, m)

/**
 * Return the fast transform of rows of length [n] that share one chirp. The result holds [m] outputs for each row. For floats.
 * @param x the argument `x`
 * @param n the argument `n`
 * @param start the argument `start`
 * @param step the argument `step`
 * @param m the argument `m`
 * @return the result
 * @throws CztException when the C library rejects an argument
 */
fun cztBatch(x: FloatArray, n: Int, start: Float = 0.0f, step: Float, m: Int): FloatArray =
    JavaCzt.cztBatch(x, n, start, step, m)

/**
 * Return the fast transform of [x] with the variance of each output. [sd] is the standard uncertainty of each sample. For floats.
 * @param x the argument `x`
 * @param sd the argument `sd`
 * @param start the argument `start`
 * @param step the argument `step`
 * @param m the argument `m`
 * @return the result
 * @throws CztException when the C library rejects an argument
 */
fun cztU(x: FloatArray, sd: FloatArray, start: Float = 0.0f, step: Float, m: Int): Uncertain32 =
    JavaCzt.cztU(x, sd, start, step, m).named()

/**
 * Return the fractional Fourier sum with the variance of each output. [sd] is the standard uncertainty of each sample. For floats.
 * @param x the argument `x`
 * @param sd the argument `sd`
 * @param alpha the argument `alpha`
 * @return the result
 * @throws CztException when the C library rejects an argument
 */
fun frftU(x: FloatArray, sd: FloatArray, alpha: Float): Uncertain32 =
    JavaCzt.frftU(x, sd, alpha).named()

/**
 * Return the band transform of complex samples with the variance of each output. For floats.
 * @param x the argument `x`
 * @param sd the argument `sd`
 * @param start the argument `start`
 * @param step the argument `step`
 * @param m the argument `m`
 * @return the result
 * @throws CztException when the C library rejects an argument
 */
fun dtftBandU(x: FloatArray, sd: FloatArray, start: Float = 0.0f, step: Float, m: Int): Uncertain32 =
    JavaCzt.dtftBandU(x, sd, start, step, m).named()

/**
 * Return the band transform of real samples with the variance of each output. For floats.
 * @param x the argument `x`
 * @param sd the argument `sd`
 * @param start the argument `start`
 * @param step the argument `step`
 * @param m the argument `m`
 * @return the result
 * @throws CztException when the C library rejects an argument
 */
fun dtftBandRealU(x: FloatArray, sd: FloatArray, start: Float = 0.0f, step: Float, m: Int): Uncertain32 =
    JavaCzt.dtftBandRealU(x, sd, start, step, m).named()

/**
 * Return the transform of a real signal in a band with the variance of each output. For floats.
 * @param x the argument `x`
 * @param sd the argument `sd`
 * @param low the argument `low`
 * @param high the argument `high`
 * @param rate the argument `rate`
 * @param includeHigh the argument `includeHigh`
 * @param m the argument `m`
 * @return the result
 * @throws CztException when the C library rejects an argument
 */
fun zoomFftU(x: FloatArray, sd: FloatArray, low: Float, high: Float, rate: Float, includeHigh: Boolean = false, m: Int): Uncertain32 =
    JavaCzt.zoomFftU(x, sd, low, high, rate, includeHigh, m).named()

/**
 * Return the standard uncertainty of the amplitude and of the phase of the value re + i im, from its variances and its covariance. For floats.
 * @param re the argument `re`
 * @param im the argument `im`
 * @param varRe the argument `varRe`
 * @param varIm the argument `varIm`
 * @param cov the argument `cov`
 * @return the result
 * @throws CztException when the C library rejects an argument
 */
fun amplitudePhaseU(re: Float, im: Float = 0.0f, varRe: Float, varIm: Float = 0.0f, cov: Float = 0.0f): AmplitudePhase32 =
    JavaCzt.amplitudePhaseU(re, im, varRe, varIm, cov).let { AmplitudePhase32(it.amplitude(), it.phase()) }
