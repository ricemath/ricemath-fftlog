import XCTest
import RiceMathFftlog

final class ErrorTests: XCTestCase {
    func testInvalidCenterGivesKindArgumentAndReason() {
        XCTAssertThrowsError(try Fftlog.logGrid(center: -1.0, dln: 0.5, n: 4)) { error in
            guard let error = error as? FftlogError else { return XCTFail("wrong error type") }
            XCTAssertEqual(error.kind, .invalid)
            XCTAssertEqual(error.argument, "center")
            XCTAssertEqual(error.reason, "must be finite and positive")
        }
    }

    func testLengthMismatchGivesLengthKind() {
        XCTAssertThrowsError(try Fftlog.fhtU([1, 2], stdDev: [0.1, 0.1, 0.1], mu: 0, dln: 0.25, offset: 0, bias: 0)) { error in
            XCTAssertEqual((error as? FftlogError)?.kind, .length)
            XCTAssertFalse(((error as? FftlogError)?.reason ?? "").isEmpty)
        }
    }

    func testOverflowGivesOverflowKind() {
        XCTAssertThrowsError(try Fftlog.fhtScratchLen(Int.max)) { error in
            XCTAssertEqual((error as? FftlogError)?.kind, .overflow)
        }
    }

    func testNegativeCountGivesInvalidKindAndFloatPathThrows() throws {
        XCTAssertThrowsError(try Fftlog.logGrid(center: 1.0, dln: 0.5, n: -1)) { error in
            XCTAssertEqual((error as? FftlogError)?.kind, .invalid)
        }
        XCTAssertThrowsError(try Fftlog.logGrid(center: Float(-1), dln: 0.5, n: 3)) { error in
            XCTAssertEqual((error as? FftlogError)?.kind, .invalid)
        }
        XCTAssertEqual(try Fftlog.hypot(3.0, 4.0), 5.0, "the process survives an error")
    }

    func testEmptyInputGivesInvalidKind() {
        XCTAssertThrowsError(try Fftlog.fht([], mu: 0, dln: 0.25, offset: 0, bias: 0)) { error in
            XCTAssertEqual((error as? FftlogError)?.kind, .invalid)
        }
    }

    func testCallbackErrorStopsSamplingAndReachesCaller() {
        struct Sentinel: Error {}
        var calls = 0
        XCTAssertThrowsError(try Fftlog.hankelOgata({ _ in calls += 1; throw Sentinel() }, nu: 0, k: 1.0, n: 8, h: 0.05)) { error in
            XCTAssertTrue(error is Sentinel)
        }
        XCTAssertEqual(calls, 1)
    }

    func testOgataCallbackGivesAnalyticValue() throws {
        let result = try Fftlog.hankelOgata({ exp(-$0 * $0 / 2) }, nu: 0, k: 1.0, n: 2000, h: 0.005)
        XCTAssertEqual(result[0], exp(-0.5), accuracy: 1e-6)
    }

    func testFourThreadsGiveTheSameResult() async throws {
        let data = (0..<256).map { Double($0 % 7) }
        let expected = try Fftlog.fht(data, mu: 0, dln: 0.1, offset: 0, bias: 0)
        let allEqual = await withTaskGroup(of: Bool.self) { group in
            for _ in 0..<4 {
                group.addTask {
                    for _ in 0..<20 {
                        guard let got = try? Fftlog.fht(data, mu: 0, dln: 0.1, offset: 0, bias: 0), got == expected else { return false }
                    }
                    return true
                }
            }
            var all = true
            for await ok in group { all = all && ok }
            return all
        }
        XCTAssertTrue(allEqual)
    }
}
