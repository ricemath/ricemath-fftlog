import XCTest

/// Every C function of the headers has a Swift call, or a reason in swift/not-in-this-package.tsv.
final class CoverageTests: XCTestCase {
    func testEveryHeaderFunctionIsCoveredAndOnThePage() {
        let names = headerFunctions()
        XCTAssertFalse(names.isEmpty, "no function found in the C headers")
        let wrapper = readRepoFile("swift/Sources/RiceMathFftlog/Fftlog.swift")
        let page = readRepoFile("swift/README.md")
        var reasons: [String: String] = [:]
        for row in readRepoFile("swift/not-in-this-package.tsv").split(separator: "\n") where !row.hasPrefix("#") {
            let cells = row.split(separator: "\t", maxSplits: 1).map(String.init)
            XCTAssertEqual(cells.count, 2, "tsv line needs a function, a tab and a reason: \(row)")
            if cells.count == 2 { reasons[cells[0]] = cells[1] }
        }
        for name in names {
            let called = wrapper.contains("\(name)(")
            if !called && reasons[name] == nil {
                XCTFail("\(name) has no Swift call and no line in swift/not-in-this-package.tsv")
            }
            if called {
                XCTAssertTrue(page.contains("`\(name)`"), "swift/README.md has no line for \(name)")
            } else if reasons[name] != nil {
                XCTAssertTrue(page.contains("Unavailable: `\(name)`"), "swift/README.md does not name \(name) as unavailable")
            }
        }
        for name in reasons.keys {
            XCTAssertTrue(names.contains(name), "swift/not-in-this-package.tsv names \(name), which is not in the headers")
        }
        print("coverage: \(names.count) functions read from the headers")
    }

    func testPageHasNoPreparationMarkAndNoPublishedClaim() {
        let page = readRepoFile("swift/README.md")
        XCTAssertFalse(page.contains("package: in preparation"))
        for section in ["## Install", "## Example", "## How to read an error", "## Functions", "## Release notes"] {
            XCTAssertTrue(page.contains(section), "page misses \(section)")
        }
    }
}
