import Foundation
import XCTest
import RiceMathCzt

final class FreshExtensionTests: XCTestCase {
    private func numbers(_ text: Substring) -> [Double] {
        text.split(separator: ",").map { Double($0)! }
    }

    private func transform(_ name: String, _ a: [Substring], _ single: Bool) throws -> [Double] {
        let start = Double(a[0])!
        let step = Double(a[1])!
        let m = Int(a[2])!
        let real = name == "dtft_band_real_u" || name == "zoom_fft_u"
        let x = numbers(a[3]).enumerated().filter { !real || $0.offset % 2 == 0 }.map { $0.element }
        let sd = numbers(a[4]).enumerated().filter { !real || $0.offset % 2 == 0 }.map { $0.element }
        if single {
            let xf = x.map(Float.init), sf = sd.map(Float.init)
            let u: Uncertain32
            switch name {
            case "czt_u": u = try cztU(xf, sd: sf, start: Float(start), step: Float(step), m: m)
            case "frft_u": u = try frftU(xf, sd: sf, alpha: Float(step))
            case "dtft_band_u": u = try dtftBandU(xf, sd: sf, start: Float(start), step: Float(step), m: m)
            case "dtft_band_real_u": u = try dtftBandRealU(xf, sd: sf, start: Float(start), step: Float(step), m: m)
            case "zoom_fft_u": u = try zoomFftU(xf, sd: sf, low: Float(start), high: Float(start + Double(m) * step), rate: 1, m: m)
            default: throw NSError(domain: name, code: 1)
            }
            return (u.values + u.variance).map(Double.init)
        }
        let u: Uncertain
        switch name {
        case "czt_u": u = try cztU(x, sd: sd, start: start, step: step, m: m)
        case "frft_u": u = try frftU(x, sd: sd, alpha: step)
        case "dtft_band_u": u = try dtftBandU(x, sd: sd, start: start, step: step, m: m)
        case "dtft_band_real_u": u = try dtftBandRealU(x, sd: sd, start: start, step: step, m: m)
        case "zoom_fft_u": u = try zoomFftU(x, sd: sd, low: start, high: start + Double(m) * step, rate: 1, m: m)
        default: throw NSError(domain: name, code: 1)
        }
        return u.values + u.variance
    }

    /// Given independent rows, when both precisions run, then all extension fields agree.
    func testIndependentExtensionReferences() throws {
        let lines = try readText("tests/sverif/generated/fresh_points.tsv").split(separator: "\n").dropFirst(2)
        for single in [false, true] {
            let epsilon = single ? Double(Float.ulpOfOne) : Double.ulpOfOne
            var counts: [String: Int] = [:]
            for line in lines {
                let row = line.split(separator: "\t", omittingEmptySubsequences: false)
                let name = String(row[0])
                if !name.hasSuffix("_u") { continue }
                let a = row[1].split(separator: ";")
                let want = numbers(row[2])
                let got: [Double]
                let bound: Double
                if name == "amplitude_phase_u" {
                    let p = a.map { Double($0)! }
                    if single {
                        let r = try amplitudePhaseU(re: Float(p[0]), im: Float(p[1]), varRe: Float(p[2]), varIm: Float(p[3]), cov: Float(p[4]))
                        got = [Double(r.amplitude), Double(r.phase)]
                    } else {
                        let r = try amplitudePhaseU(re: p[0], im: p[1], varRe: p[2], varIm: p[3], cov: p[4])
                        got = [r.amplitude, r.phase]
                    }
                    bound = 64 * epsilon
                } else {
                    got = try transform(name, a, single)
                    bound = max(1, Double(row[4])!) * 32 * Double(numbers(a[3]).count / 2 + 1) * Double(Int(a[2])! + 1) * epsilon
                }
                XCTAssertEqual(got.count, want.count, name)
                for i in want.indices {
                    XCTAssertLessThanOrEqual(abs(got[i] - want[i]), bound, "\(name) field \(i)")
                }
                counts[name, default: 0] += 1
            }
            XCTAssertEqual(counts.count, 6)
            XCTAssertTrue(counts.values.allSatisfy { $0 == 20 })
        }
    }
}
