import Foundation
import XCTest

/// The root of the repository, found from the place of this file.
let repoRoot: URL = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent().deletingLastPathComponent()
    .deletingLastPathComponent().deletingLastPathComponent()

/// Read a text file of the repository. A missing file is a failure, never a skip.
func readText(_ relative: String) throws -> String {
    try String(contentsOf: repoRoot.appendingPathComponent(relative), encoding: .utf8)
}

/// The function names of the C headers (without the prefix `rm_czt_`), read when the test runs.
func headerNames() throws -> [String] {
    let dir = repoRoot.appendingPathComponent("capi/include")
    let files = try FileManager.default.contentsOfDirectory(atPath: dir.path)
        .filter { $0.hasSuffix(".h") }.sorted()
    let pattern = try NSRegularExpression(pattern: "^\\w+\\s+\\**rm_czt_(\\w+)\\(", options: [.anchorsMatchLines])
    var names: [String] = []
    for file in files {
        let text = try readText("capi/include/\(file)")
        let range = NSRange(text.startIndex..., in: text)
        for match in pattern.matches(in: text, range: range) {
            if let r = Range(match.range(at: 1), in: text) { names.append(String(text[r])) }
        }
    }
    return names
}

/// The names that the package leaves out, each with its reason.
func notInPackage() throws -> [String: String] {
    var map: [String: String] = [:]
    for line in try readText("swift/not-in-this-package.tsv").split(separator: "\n", omittingEmptySubsequences: true) {
        if line.hasPrefix("#") { continue }
        let parts = line.split(separator: "\t", maxSplits: 1, omittingEmptySubsequences: false)
        guard parts.count == 2, !parts[1].trimmingCharacters(in: .whitespaces).isEmpty else {
            throw NSError(domain: "tsv", code: 1, userInfo: [NSLocalizedDescriptionKey: "no reason: \(line)"])
        }
        map[String(parts[0])] = String(parts[1])
    }
    return map
}

/// The text of the Swift sources of the library.
func librarySource() throws -> String {
    let dir = repoRoot.appendingPathComponent("swift/Sources/RiceMathCzt")
    let files = try FileManager.default.contentsOfDirectory(atPath: dir.path).filter { $0.hasSuffix(".swift") }.sorted()
    return try files.map { try readText("swift/Sources/RiceMathCzt/\($0)") }.joined(separator: "\n")
}

func camel(_ snake: String) -> String {
    var out = ""
    var up = false
    for c in snake {
        if c == "_" { up = true } else { out += up ? c.uppercased() : String(c); up = false }
    }
    return out
}
