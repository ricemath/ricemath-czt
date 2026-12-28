import Dispatch
import Foundation
import RiceMathCzt
import XCTest

/// A box that four threads write to, one slot each.
private final class Slots: @unchecked Sendable {
    private let lock = NSLock()
    private var items: [[Double]]
    init(count: Int) { items = Array(repeating: [], count: count) }
    func set(_ index: Int, _ value: [Double]) { lock.lock(); items[index] = value; lock.unlock() }
    var all: [[Double]] { lock.lock(); defer { lock.unlock() }; return items }
}

final class ThreadTests: XCTestCase {
    /// Given four threads that call the library at the same time, then each result equals the single-thread result.
    func testFourThreads() throws {
        var x: [Double] = []
        for i in 0..<64 { x += [Double(i % 5), Double(i % 3) - 1] }
        let expected = try (0..<4).map { try czt(x, start: 0, step: 0.01 * Double($0 + 1), m: 48) }
        let slots = Slots(count: 4)
        let input = x
        for _ in 0..<20 {
            DispatchQueue.concurrentPerform(iterations: 4) { index in
                let result = (try? czt(input, start: 0, step: 0.01 * Double(index + 1), m: 48)) ?? []
                slots.set(index, result)
            }
            XCTAssertEqual(slots.all, expected)
        }
    }
}
