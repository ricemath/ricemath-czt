import CRiceMathCzt

// This file holds the functions of both precisions: the `Double` form, then the `Float` form.

/// Return the size of the scratch space of ``czt(_:start:step:m:)`` in complex items.
/// `n` is the number of input samples and `m` the number of outputs.
/// - Returns: The size, or nil when it does not fit.
public func cztScratchLen(n: Int, m: Int) -> Int? {
    var out = 0
    var detail = rm_czt_detail()
    return rm_czt_czt_scratch_len(n, m, &out, &detail) == 0 ? out : nil
}

/// Return the transform of `x` by the defining sum. `start` and `step` are in cycles per sample.
/// `x` holds complex pairs: real part, imaginary part.
/// - Throws: ``CztError`` when the C library rejects an argument.
public func cztDirect(_ x: [Double], start: Double = 0, step: Double, m: Int) throws -> [Double] {
    try execute(Double.self, x: x, input: .complex, outCount: m, outWidth: 2, scratchN: -1) { a in
        rm_czt_czt_direct(a.x, a.xLen, start, step, a.out, a.outLen, a.detail)
    }.values
}

/// Return the fast transform of `x`, by the method of Bluestein.
/// - Throws: ``CztError`` when the C library rejects an argument.
public func czt(_ x: [Double], start: Double = 0, step: Double, m: Int) throws -> [Double] {
    try execute(Double.self, x: x, input: .complex, outCount: m, outWidth: 2, scratchN: x.count / 2) { a in
        rm_czt_czt(a.x, a.xLen, start, step, a.out, a.outLen, a.scratch, a.scratchLen, a.detail)
    }.values
}

/// Return the transform of `x` on a spiral `z = a w^-k`. `a` and `w` are complex numbers with no unit.
/// - Throws: ``CztError`` when the C library rejects an argument.
public func cztSpiral(_ x: [Double], aRe: Double, aIm: Double = 0, wRe: Double, wIm: Double = 0, m: Int) throws -> [Double] {
    try execute(Double.self, x: x, input: .complex, outCount: m, outWidth: 2, scratchN: x.count / 2) { a in
        rm_czt_czt_spiral(
            a.x, a.xLen, Double.complex(aRe, aIm), Double.complex(wRe, wIm), a.out, a.outLen, a.scratch, a.scratchLen,
            a.detail)
    }.values
}

/// Return `m` equally spaced frequencies of a band, in the unit of `low` and `high`.
/// - Throws: ``CztError`` when the C library rejects an argument.
public func bandFrequencies(low: Double, high: Double, includeHigh: Bool = false, m: Int) throws -> [Double] {
    try executeReal(Double.self, outCount: m) { out, count, detail in
        rm_czt_band_frequencies(low, high, includeHigh ? 1 : 0, out, count, detail)
    }
}

/// Return the transform of the real signal `x` in the band from `low` to `high`.
/// `low`, `high` and `rate` share one unit.
/// - Throws: ``CztError`` when the C library rejects an argument.
public func zoomFft(_ x: [Double], low: Double, high: Double, rate: Double, includeHigh: Bool = false, m: Int) throws -> [Double] {
    try execute(Double.self, x: x, input: .real, outCount: m, outWidth: 2, scratchN: x.count) { a in
        rm_czt_zoom_fft(
            a.xr, a.xLen, low, high, rate, includeHigh ? 1 : 0, a.out, a.outLen, a.scratch, a.scratchLen,
            a.detail)
    }.values
}

/// Return the fractional Fourier sum of `x` at `alpha`. The result has as many items as `x`.
/// - Throws: ``CztError`` when the C library rejects an argument.
public func frft(_ x: [Double], alpha: Double) throws -> [Double] {
    try execute(Double.self, x: x, input: .complex, outCount: x.count / 2, outWidth: 2, scratchN: x.count / 2) { a in
        rm_czt_frft(a.x, a.xLen, alpha, a.out, a.outLen, a.scratch, a.scratchLen, a.detail)
    }.values
}

/// Return the inverse of the fractional sum at `alpha = 1/n`.
/// - Throws: ``CztError`` when the C library rejects an argument.
public func frftInverse(_ x: [Double]) throws -> [Double] {
    try execute(Double.self, x: x, input: .complex, outCount: x.count / 2, outWidth: 2, scratchN: x.count / 2) { a in
        rm_czt_frft_inverse(a.x, a.xLen, a.out, a.outLen, a.scratch, a.scratchLen, a.detail)
    }.values
}

/// Return the transform of complex samples in a band. `start` and `step` are in cycles per sample.
/// - Throws: ``CztError`` when the C library rejects an argument.
public func dtftBand(_ x: [Double], start: Double = 0, step: Double, m: Int) throws -> [Double] {
    try execute(Double.self, x: x, input: .complex, outCount: m, outWidth: 2, scratchN: x.count / 2) { a in
        rm_czt_dtft_band(a.x, a.xLen, start, step, a.out, a.outLen, a.scratch, a.scratchLen, a.detail)
    }.values
}

/// Return the transform of real samples in a band. `start` and `step` are in cycles per sample.
/// - Throws: ``CztError`` when the C library rejects an argument.
public func dtftBandReal(_ x: [Double], start: Double = 0, step: Double, m: Int) throws -> [Double] {
    try execute(Double.self, x: x, input: .real, outCount: m, outWidth: 2, scratchN: x.count) { a in
        rm_czt_dtft_band_real(a.xr, a.xLen, start, step, a.out, a.outLen, a.scratch, a.scratchLen, a.detail)
    }.values
}

/// Return the fast transform of each row of `x`. A row has `n` complex samples. The result has `m` values for each row.
/// - Throws: ``CztError`` when the C library rejects an argument.
public func cztBatch(_ x: [Double], n: Int, start: Double = 0, step: Double, m: Int) throws -> [Double] {
    if n <= 0 { throw invalid("n", "must be above zero") }
    if m < 0 { throw invalid("m", "must not be negative") }
    let rows = x.count / 2 / n
    let (total, overflow) = rows.multipliedReportingOverflow(by: m)
    if overflow { throw CztError(kind: .overflow, argument: "m", reason: "the result is too large") }
    return try execute(Double.self, x: x, input: .complex, outCount: total, outWidth: 2, scratchN: n) { a in
        rm_czt_czt_batch(a.x, a.xLen, n, start, step, a.out, a.outLen, a.scratch, a.scratchLen, a.detail)
    }.values
}

/// Return the fast transform of `x` with the variance of each output. `sd` is the standard uncertainty of each sample.
/// - Throws: ``CztError`` when the C library rejects an argument.
public func cztU(_ x: [Double], sd: [Double], start: Double = 0, step: Double, m: Int) throws -> Uncertain {
    let r = try execute(
        Double.self, x: x, input: .complex, sd: sd, outCount: m, outWidth: 2, withVariance: true, scratchN: x.count / 2
    ) { a in
        rm_czt_czt_u(
            a.x, a.xLen, a.sd, a.sdLen, start, step, a.out, a.outLen, a.variance, a.varLen, a.scratch,
            a.scratchLen, a.detail)
    }
    return Uncertain(values: r.values, variance: r.variance)
}

/// Return the fractional Fourier sum of `x` at `alpha` with the variance of each output.
/// - Throws: ``CztError`` when the C library rejects an argument.
public func frftU(_ x: [Double], sd: [Double], alpha: Double) throws -> Uncertain {
    let r = try execute(
        Double.self, x: x, input: .complex, sd: sd, outCount: x.count / 2, outWidth: 2, withVariance: true,
        scratchN: x.count / 2
    ) { a in
        rm_czt_frft_u(
            a.x, a.xLen, a.sd, a.sdLen, alpha, a.out, a.outLen, a.variance, a.varLen, a.scratch, a.scratchLen,
            a.detail)
    }
    return Uncertain(values: r.values, variance: r.variance)
}

/// Return the band transform of complex samples with the variance of each output.
/// - Throws: ``CztError`` when the C library rejects an argument.
public func dtftBandU(_ x: [Double], sd: [Double], start: Double = 0, step: Double, m: Int) throws -> Uncertain {
    let r = try execute(
        Double.self, x: x, input: .complex, sd: sd, outCount: m, outWidth: 2, withVariance: true, scratchN: x.count / 2
    ) { a in
        rm_czt_dtft_band_u(
            a.x, a.xLen, a.sd, a.sdLen, start, step, a.out, a.outLen, a.variance, a.varLen, a.scratch,
            a.scratchLen, a.detail)
    }
    return Uncertain(values: r.values, variance: r.variance)
}

/// Return the band transform of real samples with the variance of each output.
/// - Throws: ``CztError`` when the C library rejects an argument.
public func dtftBandRealU(_ x: [Double], sd: [Double], start: Double = 0, step: Double, m: Int) throws -> Uncertain {
    let r = try execute(
        Double.self, x: x, input: .real, sd: sd, outCount: m, outWidth: 2, withVariance: true, scratchN: x.count
    ) { a in
        rm_czt_dtft_band_real_u(
            a.xr, a.xLen, a.sdr, a.sdLen, start, step, a.out, a.outLen, a.variance, a.varLen, a.scratch,
            a.scratchLen, a.detail)
    }
    return Uncertain(values: r.values, variance: r.variance)
}

/// Return the transform of a real signal in a band with the variance of each output.
/// - Throws: ``CztError`` when the C library rejects an argument.
public func zoomFftU(
    _ x: [Double], sd: [Double], low: Double, high: Double, rate: Double, includeHigh: Bool = false, m: Int
) throws -> Uncertain {
    let r = try execute(
        Double.self, x: x, input: .real, sd: sd, outCount: m, outWidth: 2, withVariance: true, scratchN: x.count
    ) { a in
        rm_czt_zoom_fft_u(
            a.xr, a.xLen, a.sdr, a.sdLen, low, high, rate, includeHigh ? 1 : 0, a.out, a.outLen, a.variance,
            a.varLen, a.scratch, a.scratchLen, a.detail)
    }
    return Uncertain(values: r.values, variance: r.variance)
}

/// Return the standard uncertainty of the amplitude and of the phase (in radians) of `re + im i`
/// from its variances. The variances have the square of the unit of the value.
/// - Throws: ``CztError`` when the C library rejects an input.
public func amplitudePhaseU(re: Double, im: Double = 0, varRe: Double, varIm: Double = 0, cov: Double = 0) throws -> AmplitudePhase {
    var amplitude: Double = 0
    var phase: Double = 0
    var detail = rm_czt_detail()
    let status = rm_czt_amplitude_phase_u(
        Double.complex(re, im), Double.variance(varRe, varIm, cov), &amplitude, &phase, &detail)
    if status != 0 { throw detailError(status, detail) }
    return AmplitudePhase(amplitude: amplitude, phase: phase)
}

/// Return the transform of `x` by the defining sum. `start` and `step` are in cycles per sample.
/// `x` holds complex pairs: real part, imaginary part.
/// - Throws: ``CztError`` when the C library rejects an argument.
public func cztDirect(_ x: [Float], start: Float = 0, step: Float, m: Int) throws -> [Float] {
    try execute(Float.self, x: x, input: .complex, outCount: m, outWidth: 2, scratchN: -1) { a in
        rm_czt_czt_direct_f32(a.x, a.xLen, start, step, a.out, a.outLen, a.detail)
    }.values
}

/// Return the fast transform of `x`, by the method of Bluestein.
/// - Throws: ``CztError`` when the C library rejects an argument.
public func czt(_ x: [Float], start: Float = 0, step: Float, m: Int) throws -> [Float] {
    try execute(Float.self, x: x, input: .complex, outCount: m, outWidth: 2, scratchN: x.count / 2) { a in
        rm_czt_czt_f32(a.x, a.xLen, start, step, a.out, a.outLen, a.scratch, a.scratchLen, a.detail)
    }.values
}

/// Return the transform of `x` on a spiral `z = a w^-k`. `a` and `w` are complex numbers with no unit.
/// - Throws: ``CztError`` when the C library rejects an argument.
public func cztSpiral(_ x: [Float], aRe: Float, aIm: Float = 0, wRe: Float, wIm: Float = 0, m: Int) throws -> [Float] {
    try execute(Float.self, x: x, input: .complex, outCount: m, outWidth: 2, scratchN: x.count / 2) { a in
        rm_czt_czt_spiral_f32(
            a.x, a.xLen, Float.complex(aRe, aIm), Float.complex(wRe, wIm), a.out, a.outLen, a.scratch, a.scratchLen,
            a.detail)
    }.values
}

/// Return `m` equally spaced frequencies of a band, in the unit of `low` and `high`.
/// - Throws: ``CztError`` when the C library rejects an argument.
public func bandFrequencies(low: Float, high: Float, includeHigh: Bool = false, m: Int) throws -> [Float] {
    try executeReal(Float.self, outCount: m) { out, count, detail in
        rm_czt_band_frequencies_f32(low, high, includeHigh ? 1 : 0, out, count, detail)
    }
}

/// Return the transform of the real signal `x` in the band from `low` to `high`.
/// `low`, `high` and `rate` share one unit.
/// - Throws: ``CztError`` when the C library rejects an argument.
public func zoomFft(_ x: [Float], low: Float, high: Float, rate: Float, includeHigh: Bool = false, m: Int) throws -> [Float] {
    try execute(Float.self, x: x, input: .real, outCount: m, outWidth: 2, scratchN: x.count) { a in
        rm_czt_zoom_fft_f32(
            a.xr, a.xLen, low, high, rate, includeHigh ? 1 : 0, a.out, a.outLen, a.scratch, a.scratchLen,
            a.detail)
    }.values
}

/// Return the fractional Fourier sum of `x` at `alpha`. The result has as many items as `x`.
/// - Throws: ``CztError`` when the C library rejects an argument.
public func frft(_ x: [Float], alpha: Float) throws -> [Float] {
    try execute(Float.self, x: x, input: .complex, outCount: x.count / 2, outWidth: 2, scratchN: x.count / 2) { a in
        rm_czt_frft_f32(a.x, a.xLen, alpha, a.out, a.outLen, a.scratch, a.scratchLen, a.detail)
    }.values
}

/// Return the inverse of the fractional sum at `alpha = 1/n`.
/// - Throws: ``CztError`` when the C library rejects an argument.
public func frftInverse(_ x: [Float]) throws -> [Float] {
    try execute(Float.self, x: x, input: .complex, outCount: x.count / 2, outWidth: 2, scratchN: x.count / 2) { a in
        rm_czt_frft_inverse_f32(a.x, a.xLen, a.out, a.outLen, a.scratch, a.scratchLen, a.detail)
    }.values
}

/// Return the transform of complex samples in a band. `start` and `step` are in cycles per sample.
/// - Throws: ``CztError`` when the C library rejects an argument.
public func dtftBand(_ x: [Float], start: Float = 0, step: Float, m: Int) throws -> [Float] {
    try execute(Float.self, x: x, input: .complex, outCount: m, outWidth: 2, scratchN: x.count / 2) { a in
        rm_czt_dtft_band_f32(a.x, a.xLen, start, step, a.out, a.outLen, a.scratch, a.scratchLen, a.detail)
    }.values
}

/// Return the transform of real samples in a band. `start` and `step` are in cycles per sample.
/// - Throws: ``CztError`` when the C library rejects an argument.
public func dtftBandReal(_ x: [Float], start: Float = 0, step: Float, m: Int) throws -> [Float] {
    try execute(Float.self, x: x, input: .real, outCount: m, outWidth: 2, scratchN: x.count) { a in
        rm_czt_dtft_band_real_f32(a.xr, a.xLen, start, step, a.out, a.outLen, a.scratch, a.scratchLen, a.detail)
    }.values
}

/// Return the fast transform of each row of `x`. A row has `n` complex samples. The result has `m` values for each row.
/// - Throws: ``CztError`` when the C library rejects an argument.
public func cztBatch(_ x: [Float], n: Int, start: Float = 0, step: Float, m: Int) throws -> [Float] {
    if n <= 0 { throw invalid("n", "must be above zero") }
    if m < 0 { throw invalid("m", "must not be negative") }
    let rows = x.count / 2 / n
    let (total, overflow) = rows.multipliedReportingOverflow(by: m)
    if overflow { throw CztError(kind: .overflow, argument: "m", reason: "the result is too large") }
    return try execute(Float.self, x: x, input: .complex, outCount: total, outWidth: 2, scratchN: n) { a in
        rm_czt_czt_batch_f32(a.x, a.xLen, n, start, step, a.out, a.outLen, a.scratch, a.scratchLen, a.detail)
    }.values
}

/// Return the fast transform of `x` with the variance of each output. `sd` is the standard uncertainty of each sample.
/// - Throws: ``CztError`` when the C library rejects an argument.
public func cztU(_ x: [Float], sd: [Float], start: Float = 0, step: Float, m: Int) throws -> Uncertain32 {
    let r = try execute(
        Float.self, x: x, input: .complex, sd: sd, outCount: m, outWidth: 2, withVariance: true, scratchN: x.count / 2
    ) { a in
        rm_czt_czt_u_f32(
            a.x, a.xLen, a.sd, a.sdLen, start, step, a.out, a.outLen, a.variance, a.varLen, a.scratch,
            a.scratchLen, a.detail)
    }
    return Uncertain32(values: r.values, variance: r.variance)
}

/// Return the fractional Fourier sum of `x` at `alpha` with the variance of each output.
/// - Throws: ``CztError`` when the C library rejects an argument.
public func frftU(_ x: [Float], sd: [Float], alpha: Float) throws -> Uncertain32 {
    let r = try execute(
        Float.self, x: x, input: .complex, sd: sd, outCount: x.count / 2, outWidth: 2, withVariance: true,
        scratchN: x.count / 2
    ) { a in
        rm_czt_frft_u_f32(
            a.x, a.xLen, a.sd, a.sdLen, alpha, a.out, a.outLen, a.variance, a.varLen, a.scratch, a.scratchLen,
            a.detail)
    }
    return Uncertain32(values: r.values, variance: r.variance)
}

/// Return the band transform of complex samples with the variance of each output.
/// - Throws: ``CztError`` when the C library rejects an argument.
public func dtftBandU(_ x: [Float], sd: [Float], start: Float = 0, step: Float, m: Int) throws -> Uncertain32 {
    let r = try execute(
        Float.self, x: x, input: .complex, sd: sd, outCount: m, outWidth: 2, withVariance: true, scratchN: x.count / 2
    ) { a in
        rm_czt_dtft_band_u_f32(
            a.x, a.xLen, a.sd, a.sdLen, start, step, a.out, a.outLen, a.variance, a.varLen, a.scratch,
            a.scratchLen, a.detail)
    }
    return Uncertain32(values: r.values, variance: r.variance)
}

/// Return the band transform of real samples with the variance of each output.
/// - Throws: ``CztError`` when the C library rejects an argument.
public func dtftBandRealU(_ x: [Float], sd: [Float], start: Float = 0, step: Float, m: Int) throws -> Uncertain32 {
    let r = try execute(
        Float.self, x: x, input: .real, sd: sd, outCount: m, outWidth: 2, withVariance: true, scratchN: x.count
    ) { a in
        rm_czt_dtft_band_real_u_f32(
            a.xr, a.xLen, a.sdr, a.sdLen, start, step, a.out, a.outLen, a.variance, a.varLen, a.scratch,
            a.scratchLen, a.detail)
    }
    return Uncertain32(values: r.values, variance: r.variance)
}

/// Return the transform of a real signal in a band with the variance of each output.
/// - Throws: ``CztError`` when the C library rejects an argument.
public func zoomFftU(
    _ x: [Float], sd: [Float], low: Float, high: Float, rate: Float, includeHigh: Bool = false, m: Int
) throws -> Uncertain32 {
    let r = try execute(
        Float.self, x: x, input: .real, sd: sd, outCount: m, outWidth: 2, withVariance: true, scratchN: x.count
    ) { a in
        rm_czt_zoom_fft_u_f32(
            a.xr, a.xLen, a.sdr, a.sdLen, low, high, rate, includeHigh ? 1 : 0, a.out, a.outLen, a.variance,
            a.varLen, a.scratch, a.scratchLen, a.detail)
    }
    return Uncertain32(values: r.values, variance: r.variance)
}

/// Return the standard uncertainty of the amplitude and of the phase (in radians) of `re + im i`
/// from its variances. The variances have the square of the unit of the value.
/// - Throws: ``CztError`` when the C library rejects an input.
public func amplitudePhaseU(re: Float, im: Float = 0, varRe: Float, varIm: Float = 0, cov: Float = 0) throws -> AmplitudePhase32 {
    var amplitude: Float = 0
    var phase: Float = 0
    var detail = rm_czt_detail()
    let status = rm_czt_amplitude_phase_u_f32(
        Float.complex(re, im), Float.variance(varRe, varIm, cov), &amplitude, &phase, &detail)
    if status != 0 { throw detailError(status, detail) }
    return AmplitudePhase32(amplitude: amplitude, phase: phase)
}
