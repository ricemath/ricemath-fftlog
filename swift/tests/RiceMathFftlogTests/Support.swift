import Foundation
import XCTest

/// The root of the repository, found from this file.
let repoRoot: URL = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent().deletingLastPathComponent()
    .deletingLastPathComponent().deletingLastPathComponent()

/// Read a text file of the repository. A missing file is a failure, never a skip.
func readRepoFile(_ path: String, file: StaticString = #filePath, line: UInt = #line) -> String {
    do {
        return try String(contentsOf: repoRoot.appendingPathComponent(path), encoding: .utf8)
    } catch {
        XCTFail("cannot read \(path): \(error)", file: file, line: line)
        return ""
    }
}

/// The C function names of the headers, read when the test runs.
func headerFunctions() -> [String] {
    let header = readRepoFile("capi/include/ricemath_fftlog.h")
    guard let regex = try? NSRegularExpression(pattern: "int32_t (rm_fftlog_\\w+)\\(") else { return [] }
    let range = NSRange(header.startIndex..., in: header)
    return regex.matches(in: header, range: range).compactMap { match in
        Range(match.range(at: 1), in: header).map { String(header[$0]) }
    }
}

/// Check that two arrays agree at a tolerance.
func near(_ got: [Double], _ want: [Double], _ tolerance: Double, _ context: String,
          file: StaticString = #filePath, line: UInt = #line) {
    guard got.count == want.count else {
        XCTFail("\(context): length \(got.count) != \(want.count)", file: file, line: line)
        return
    }
    for i in got.indices where !(abs(got[i] - want[i]) <= tolerance) {
        XCTFail("\(context) [\(i)]: \(got[i]) != \(want[i])", file: file, line: line)
    }
}
