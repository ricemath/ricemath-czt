import CRiceMathCzt

/// The kind of a failed call.
public enum CztErrorKind: Int32, Sendable, CaseIterable {
    case invalidInput = 1
    case length = 2
    case overflow = 3
    case nullPointer = 4
    case internalFailure = 5
}

/// The error of a rejected call: the kind, the argument that broke the rule, and the rule.
public struct CztError: Error, Sendable, CustomStringConvertible {
    public let kind: CztErrorKind
    public let argument: String
    public let reason: String

    public init(kind: CztErrorKind, argument: String, reason: String) {
        self.kind = kind
        self.argument = argument
        self.reason = reason
    }

    public var description: String { "\(kind) \(argument) \(reason)" }
}

/// A complex result with the variance of each output.
public struct Uncertain: Sendable {
    /// The outputs as pairs: real part, imaginary part.
    public let values: [Double]
    /// The variances as triples: real part, imaginary part, covariance.
    public let variance: [Double]
}

/// A complex result with the variance of each output, for floats.
public struct Uncertain32: Sendable {
    /// The outputs as pairs: real part, imaginary part.
    public let values: [Float]
    /// The variances as triples: real part, imaginary part, covariance.
    public let variance: [Float]
}

/// The standard uncertainty of the amplitude and of the phase.
public struct AmplitudePhase: Sendable {
    /// The standard uncertainty of the amplitude.
    public let amplitude: Double
    /// The standard uncertainty of the phase, in radians.
    public let phase: Double
}

/// The standard uncertainty of the amplitude and of the phase, for floats.
public struct AmplitudePhase32: Sendable {
    /// The standard uncertainty of the amplitude.
    public let amplitude: Float
    /// The standard uncertainty of the phase, in radians.
    public let phase: Float
}

/// The pointers of one call to the C library.
struct Args<T: CztScalar> {
    var x: UnsafePointer<T.C>?
    var xr: UnsafePointer<T>?
    var xLen: Int
    var sd: UnsafePointer<T.C>?
    var sdr: UnsafePointer<T>?
    var sdLen: Int
    var out: UnsafeMutablePointer<T.C>?
    var outLen: Int
    var variance: UnsafeMutablePointer<T.V>?
    var varLen: Int
    var scratch: UnsafeMutablePointer<T.C>?
    var scratchLen: Int
    var detail: UnsafeMutablePointer<rm_czt_detail>
}

enum Input { case complex, real }

func invalid(_ name: String, _ reason: String) -> CztError {
    CztError(kind: .invalidInput, argument: name, reason: reason)
}

func detailError(_ status: Int32, _ detail: rm_czt_detail) -> CztError {
    var d = detail
    let name = withUnsafeBytes(of: &d.name) { String(decoding: $0.prefix { $0 != 0 }, as: UTF8.self) }
    let reason = withUnsafeBytes(of: &d.reason) { String(decoding: $0.prefix { $0 != 0 }, as: UTF8.self) }
    let kind = CztErrorKind(rawValue: status) ?? .internalFailure
    return CztError(kind: kind, argument: name, reason: reason)
}

/// The scratch size of `czt`, or nil when it does not fit (one call of the C library).
func scratchOf(_ n: Int, _ m: Int) -> Int {
    var out = 0
    var detail = rm_czt_detail()
    let status = rm_czt_czt_scratch_len(n, m, &out, &detail)
    return status == 0 ? out : 0
}

/// Copy a flat array into a buffer of at least one item, so that no pointer is null.
func buffer<E>(_ items: [E], zero: E) -> UnsafeMutablePointer<E> {
    let p = UnsafeMutablePointer<E>.allocate(capacity: max(items.count, 1))
    p.initialize(repeating: zero, count: max(items.count, 1))
    for (i, v) in items.enumerated() { p[i] = v }
    return p
}

func complexItems<T: CztScalar>(_ flat: [T], _ name: String) throws -> [T.C] {
    if flat.count % 2 != 0 {
        throw CztError(kind: .length, argument: name, reason: "must hold pairs of numbers")
    }
    return (0..<(flat.count / 2)).map { T.complex(flat[2 * $0], flat[2 * $0 + 1]) }
}

/// Make the buffers, call the C library through `call`, and read the results.
/// `scratchN` is the input size for the scratch space, or a negative number for no scratch.
func execute<T: CztScalar>(
    _: T.Type, x: [T], input: Input, sd: [T]? = nil, outCount: Int, outWidth: Int,
    withVariance: Bool = false, scratchN: Int, call: (Args<T>) -> Int32
) throws -> (values: [T], variance: [T]) {
    if outCount < 0 { throw invalid("m", "must not be negative") }
    let isComplex = input == .complex
    let xc: [T.C] = isComplex ? try complexItems(x, "x") : []
    let sc: [T.C] = (isComplex ? try sd.map { try complexItems($0, "std_dev") } : nil) ?? []
    let xItems = isComplex ? xc.count : x.count
    let sdItems = isComplex ? sc.count : (sd?.count ?? 0)

    let xBuf = buffer(xc, zero: T.zeroComplex)
    let xrBuf = buffer(isComplex ? [] : x, zero: T.zero)
    let sdBuf = buffer(sc, zero: T.zeroComplex)
    let sdrBuf = buffer(isComplex ? [] : (sd ?? []), zero: T.zero)
    let outBuf = buffer([T.C](repeating: T.zeroComplex, count: outWidth == 2 ? outCount : 0), zero: T.zeroComplex)
    let realOut = UnsafeMutablePointer<T>.allocate(capacity: max(outCount, 1))
    realOut.initialize(repeating: T.zero, count: max(outCount, 1))
    let varBuf = UnsafeMutablePointer<T.V>.allocate(capacity: max(outCount, 1))
    varBuf.initialize(repeating: T.zeroVariance, count: max(outCount, 1))
    var scratchCount = 0
    if scratchN >= 0 {
        scratchCount = scratchN + outCount + (outCount == 0 ? 0 : scratchOf(scratchN, outCount))
    }
    let scratchBuf = UnsafeMutablePointer<T.C>.allocate(capacity: max(scratchCount, 1))
    scratchBuf.initialize(repeating: T.zeroComplex, count: max(scratchCount, 1))
    let detail = UnsafeMutablePointer<rm_czt_detail>.allocate(capacity: 1)
    detail.initialize(to: rm_czt_detail())
    defer {
        xBuf.deallocate(); xrBuf.deallocate(); sdBuf.deallocate(); sdrBuf.deallocate()
        outBuf.deallocate(); realOut.deallocate(); varBuf.deallocate(); scratchBuf.deallocate()
        detail.deallocate()
    }
    let args = Args<T>(
        x: UnsafePointer(xBuf), xr: UnsafePointer(xrBuf), xLen: xItems,
        sd: UnsafePointer(sdBuf), sdr: UnsafePointer(sdrBuf), sdLen: sdItems,
        out: outWidth == 2 ? outBuf : nil, outLen: outCount,
        variance: withVariance ? varBuf : nil, varLen: outCount,
        scratch: scratchN >= 0 ? scratchBuf : nil, scratchLen: scratchCount, detail: detail)
    let status = call(args)
    if status != 0 { throw detailError(status, detail.pointee) }
    var values: [T] = []
    if outWidth == 2 {
        values.reserveCapacity(outCount * 2)
        for i in 0..<outCount {
            let (re, im) = T.parts(outBuf[i])
            values.append(re)
            values.append(im)
        }
    } else {
        values = Array(UnsafeBufferPointer(start: realOut, count: outCount))
    }
    var variance: [T] = []
    if withVariance {
        for i in 0..<outCount {
            let (re, im, cov) = T.varianceParts(varBuf[i])
            variance += [re, im, cov]
        }
    }
    return (values, variance)
}

/// Call a function whose result is a real array (`band_frequencies`): the C library writes it to `out`.
func executeReal<T: CztScalar>(
    _: T.Type, outCount: Int, call: (UnsafeMutablePointer<T>?, Int, UnsafeMutablePointer<rm_czt_detail>) -> Int32
) throws -> [T] {
    if outCount < 0 { throw invalid("m", "must not be negative") }
    let out = UnsafeMutablePointer<T>.allocate(capacity: max(outCount, 1))
    out.initialize(repeating: T.zero, count: max(outCount, 1))
    let detail = UnsafeMutablePointer<rm_czt_detail>.allocate(capacity: 1)
    detail.initialize(to: rm_czt_detail())
    defer { out.deallocate(); detail.deallocate() }
    let status = call(out, outCount, detail)
    if status != 0 { throw detailError(status, detail.pointee) }
    return Array(UnsafeBufferPointer(start: out, count: outCount))
}

/// The scalar types of the library: `Double` and `Float`.
protocol CztScalar: BinaryFloatingPoint, Sendable {
    associatedtype C
    associatedtype V
    static var zero: Self { get }
    static var zeroComplex: C { get }
    static var zeroVariance: V { get }
    static func complex(_ re: Self, _ im: Self) -> C
    static func parts(_ c: C) -> (Self, Self)
    static func variance(_ re: Self, _ im: Self, _ cov: Self) -> V
    static func varianceParts(_ v: V) -> (Self, Self, Self)
}

extension Double: CztScalar {
    typealias C = rm_czt_complex64
    typealias V = rm_czt_variance64
    static var zeroComplex: C { rm_czt_complex64(re: 0, im: 0) }
    static var zeroVariance: V { rm_czt_variance64(re: 0, im: 0, cov: 0) }
    static func complex(_ re: Double, _ im: Double) -> C { rm_czt_complex64(re: re, im: im) }
    static func parts(_ c: C) -> (Double, Double) { (c.re, c.im) }
    static func variance(_ re: Double, _ im: Double, _ cov: Double) -> V {
        rm_czt_variance64(re: re, im: im, cov: cov)
    }
    static func varianceParts(_ v: V) -> (Double, Double, Double) { (v.re, v.im, v.cov) }
}

extension Float: CztScalar {
    typealias C = rm_czt_complex32
    typealias V = rm_czt_variance32
    static var zeroComplex: C { rm_czt_complex32(re: 0, im: 0) }
    static var zeroVariance: V { rm_czt_variance32(re: 0, im: 0, cov: 0) }
    static func complex(_ re: Float, _ im: Float) -> C { rm_czt_complex32(re: re, im: im) }
    static func parts(_ c: C) -> (Float, Float) { (c.re, c.im) }
    static func variance(_ re: Float, _ im: Float, _ cov: Float) -> V {
        rm_czt_variance32(re: re, im: im, cov: cov)
    }
    static func varianceParts(_ v: V) -> (Float, Float, Float) { (v.re, v.im, v.cov) }
}
