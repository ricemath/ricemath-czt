import RiceMathCzt
import XCTest

/// Name a literal array as `Double` so that the call is not ambiguous.
private func D(_ v: [Double]) -> [Double] { v }

final class ErrorTests: XCTestCase {
    private func rejects(_ kind: CztErrorKind, _ argument: String, _ call: () throws -> Void,
                         file: StaticString = #filePath, line: UInt = #line) {
        do {
            try call()
            XCTFail("no error for \(argument)", file: file, line: line)
        } catch let error as CztError {
            XCTAssertEqual(error.kind, kind, file: file, line: line)
            XCTAssertEqual(error.argument, argument, file: file, line: line)
            XCTAssertFalse(error.reason.isEmpty, file: file, line: line)
            XCTAssertTrue(error.description.contains(argument), file: file, line: line)
        } catch {
            XCTFail("wrong error type: \(error)", file: file, line: line)
        }
    }

    /// Given input that the C library rejects, then the error names the kind, the argument and the reason.
    func testRejectedInput() {
        rejects(.invalidInput, "step") { _ = try czt(D([1, 0]), step: 2, m: 1) }
        rejects(.invalidInput, "step") { _ = try czt([Float(1), 0], step: Float(2), m: 1) }
        rejects(.invalidInput, "start") { _ = try cztDirect(D([1, 0]), start: Double.nan, step: 0, m: 1) }
        rejects(.invalidInput, "low") { _ = try bandFrequencies(low: -1.0 as Double, high: 1, includeHigh: true, m: 3) }
        rejects(.invalidInput, "rate") { _ = try zoomFft(D([1.0]), low: 0, high: 1, rate: 0, m: 3) }
        rejects(.invalidInput, "m") { _ = try czt(D([1, 0]), step: 0.5, m: -1) }
        rejects(.invalidInput, "n") { _ = try cztBatch(D([1, 0]), n: 0, step: 0.5, m: 1) }
        rejects(.length, "x") { _ = try czt(D([1]), step: 0.5, m: 1) }
        rejects(.length, "x") { _ = try czt(D([1, 0, 1]), step: 0.5, m: 1) }
    }

    /// Given the error example of the page, then the reason is the text that the page shows.
    func testPageErrorText() throws {
        do {
            _ = try czt([1, 0] as [Double], step: 2, m: 1)
            XCTFail("no error")
        } catch let error as CztError {
            XCTAssertEqual("\(error.kind) \(error.argument) \(error.reason)", "invalidInput step must be from -1 to 1 cycles for each sample")
            XCTAssertTrue(try readText("swift/README.md").contains("\(error.kind) \(error.argument) \(error.reason)"))
        }
    }

    /// Given a size that does not fit, then the scratch size is nil; a small size gives a count.
    func testScratchLen() {
        XCTAssertNil(cztScratchLen(n: Int.max, m: Int.max))
        XCTAssertEqual(cztScratchLen(n: 5, m: 4), 16)
    }

    /// Given the uncertain forms, then the variance and the amplitude and phase have known values.
    func testUncertainValues() throws {
        let u = try cztU(D([1, 0, 1, 0]), sd: D([0.5, 0.5, 0.5, 0.5]), step: 0.25, m: 2)
        XCTAssertEqual(u.values.count, 4)
        XCTAssertEqual(u.variance.count, 6)
        XCTAssertEqual(u.variance[0], 0.5, accuracy: 1e-12)
        let w = try cztU([Float(1), 0, 1, 0], sd: [Float](repeating: 0.5, count: 4), step: Float(0.25), m: 2)
        XCTAssertEqual(w.variance[0], 0.5, accuracy: 1e-5)
        let p = try amplitudePhaseU(re: 10, varRe: 0.01, varIm: 0.04)
        XCTAssertEqual(p.amplitude, 0.1, accuracy: 1e-12)
        XCTAssertEqual(p.phase, 0.02, accuracy: 1e-12)
        let q = try amplitudePhaseU(re: Float(10), varRe: Float(0.01), varIm: Float(0.04))
        XCTAssertEqual(q.amplitude, 0.1, accuracy: 1e-5)
    }

    /// Given the same input, then the direct sum and the fast transform agree, and the other forms run.
    func testFormsAgree() throws {
        var x: [Double] = []
        for i in 0..<16 { x += [Double(i % 3), -Double(i)] }
        let direct = try cztDirect(x, step: 0.0625, m: 16)
        let fast = try czt(x, step: 0.0625, m: 16)
        for i in direct.indices { XCTAssertEqual(direct[i], fast[i], accuracy: 1e-12) }
        let back = try frftInverse(try frft(x, alpha: 1.0 / 16))
        for i in x.indices { XCTAssertEqual(back[i], x[i], accuracy: 1e-9) }
        let batch = try cztBatch(x + x, n: 16, step: 0.0625, m: 16)
        XCTAssertEqual(batch.count, 64)
        for i in 0..<32 { XCTAssertEqual(batch[i], fast[i], accuracy: 1e-12); XCTAssertEqual(batch[32 + i], fast[i], accuracy: 1e-12) }
        let real: [Double] = [1, 2, 3, 4]
        let a = try dtftBandReal(real, step: 0.25, m: 4)
        let b = try dtftBand(D([1, 0, 2, 0, 3, 0, 4, 0]), step: 0.25, m: 4)
        for i in a.indices { XCTAssertEqual(a[i], b[i], accuracy: 1e-12) }
        XCTAssertEqual(try zoomFft(real, low: 0, high: 1, rate: 4, m: 4).count, 8)
        XCTAssertEqual(try frftU(x, sd: x.map { _ in 0.1 }, alpha: 0.5).variance.count, 48)
        XCTAssertEqual(try dtftBandU(x, sd: x.map { _ in 0.1 }, step: 0.25, m: 2).values.count, 4)
        XCTAssertEqual(try dtftBandRealU(real, sd: real.map { _ in 0.1 }, step: 0.25, m: 2).values.count, 4)
        XCTAssertEqual(try zoomFftU(real, sd: real.map { _ in 0.1 }, low: 0, high: 1, rate: 4, m: 2).values.count, 4)
        XCTAssertEqual(try bandFrequencies(low: 0.0 as Double, high: 1, m: 4), [0, 0.25, 0.5, 0.75])
    }
}
