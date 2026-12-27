import XCTest

final class CoverageTests: XCTestCase {
    /// Given each function of the C headers, then it has a call in the wrapper or a line with a reason.
    func testEachHeaderFunctionHasACallOrAReason() throws {
        let names = try headerNames()
        XCTAssertFalse(names.isEmpty, "no function name found in the C headers")
        let skip = try notInPackage()
        let source = try librarySource()
        let missing = names.filter { !source.contains("rm_czt_\($0)(") && skip[$0] == nil }
        XCTAssertTrue(missing.isEmpty, "no Swift call and no line in not-in-this-package.tsv for: \(missing)")
    }

    /// Given a line of not-in-this-package.tsv, then its function is in the headers.
    func testEachReasonNamesAHeaderFunction() throws {
        let names = Set(try headerNames())
        for name in try notInPackage().keys {
            XCTAssertTrue(names.contains(name), "not-in-this-package.tsv names \(name), which is not in the headers")
        }
    }

    /// Given the page, then it has no preparation line and names each header function.
    func testPageNamesEachFunction() throws {
        let page = try readText("swift/README.md")
        XCTAssertFalse(page.contains("<!-- package: in preparation -->"))
        let skip = try notInPackage()
        for name in try headerNames() {
            let base = camel(name.hasSuffix("_f32") ? String(name.dropLast(4)) : name)
            let token = skip[name] != nil ? "rm_czt_\(name)" : base
            XCTAssertTrue(page.contains("`\(token)"), "the page does not name \(token)")
        }
    }
}
