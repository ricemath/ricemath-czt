import Foundation
import RiceMathCzt
import XCTest

final class ReplayTests: XCTestCase {
    private func numbers(_ text: Substring) -> [Double] {
        text.isEmpty ? [] : text.split(separator: ",").map { Double($0)! }
    }

    private func realParts(_ pairs: [Double]) -> [Double] {
        (0..<(pairs.count / 2)).map { pairs[2 * $0] }
    }

    /// Given the fixtures that the Java test replays, when Swift replays them, then the values agree at the Java tolerance.
    func testReplayOfTheFixtures() throws {
        let text = try readText("tests/fixtures/values.tsv")
        let lines = text.split(separator: "\n", omittingEmptySubsequences: false).dropFirst(2)
        var rows = 0
        var replayed = Set<String>()
        for f32 in [false, true] {
            let epsilon = f32 ? pow(2.0, -23) : pow(2.0, -52)
            for line in lines where !line.isEmpty {
                let row = line.split(separator: "\t", omittingEmptySubsequences: false)
                XCTAssertEqual(row[2], "", "error rows are not replayed")
                let a = row[1].split(separator: ";", omittingEmptySubsequences: false)
                let v = a.filter { !$0.contains(",") && !$0.isEmpty }.map { Double($0)! }
                let scale = row[4].isEmpty ? 0.0 : Double(row[4])!
                let expected = numbers(row[3])
                let got: [Double]
                let bound: Double
                switch row[0] {
                case "czt":
                    let x = numbers(a[3])
                    let m = Int(v[2])
                    got = f32
                        ? try czt(x.map(Float.init), start: Float(v[0]), step: Float(v[1]), m: m).map(Double.init)
                        : try czt(x, start: v[0], step: v[1], m: m)
                    bound = scale * 32 * Double(x.count / 2 + 1)
                case "czt_spiral":
                    let x = numbers(a[5])
                    let m = Int(v[4])
                    got = f32
                        ? try cztSpiral(
                            x.map(Float.init), aRe: Float(v[0]), aIm: Float(v[1]), wRe: Float(v[2]), wIm: Float(v[3]), m: m
                        ).map(Double.init)
                        : try cztSpiral(x, aRe: v[0], aIm: v[1], wRe: v[2], wIm: v[3], m: m)
                    bound = scale * 16 * Double(x.count / 2) * Double(m + 1)
                case "zoom_fft":
                    let x = realParts(numbers(a[5]))
                    let m = Int(v[3])
                    let include = v[4] == 1
                    got = f32
                        ? try zoomFft(
                            x.map(Float.init), low: Float(v[0]), high: Float(v[1]), rate: Float(v[2]),
                            includeHigh: include, m: m
                        ).map(Double.init)
                        : try zoomFft(x, low: v[0], high: v[1], rate: v[2], includeHigh: include, m: m)
                    bound = scale * 32 * Double(x.count + 1)
                case "band_frequencies":
                    let m = Int(v[2])
                    let include = Int(a[3]) == 1
                    got = f32
                        ? try bandFrequencies(low: Float(v[0]), high: Float(v[1]), includeHigh: include, m: m).map(Double.init)
                        : try bandFrequencies(low: v[0], high: v[1], includeHigh: include, m: m)
                    bound = v[1] * 4
                default:
                    XCTFail("unknown function \(row[0])")
                    continue
                }
                replayed.insert(String(row[0]))
                XCTAssertEqual(got.count, expected.count, "length of row \(row[0])")
                for i in got.indices where i < expected.count {
                    XCTAssertLessThanOrEqual(abs(got[i] - expected[i]), bound * epsilon, "\(row[0]) differs at \(i)")
                }
                rows += 1
            }
        }
        XCTAssertGreaterThan(rows, 180, "too few rows replayed")
        let done = Set(replayed.map(camel))
        for name in try headerNames().filter({ !$0.hasSuffix("_f32") }).map(camel) where !done.contains(name) {
            print("no replay data: \(name) (reason: the fixture file tests/fixtures/values.tsv has no rows for it)")
        }
        print("replayed \(rows) rows of \(replayed.sorted())")
    }
}
