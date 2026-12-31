import Foundation
import XCTest
import RiceMathFftlog

private func d(_ c: Complex) -> [Double] { [c.re, c.im] }
private func d(_ c: ComplexF32) -> [Double] { [Double(c.re), Double(c.im)] }
private func d(_ c: [Complex]) -> [Double] { c.flatMap(d) }
private func d(_ c: [ComplexF32]) -> [Double] { c.flatMap(d) }
private func d(_ a: [Float]) -> [Double] { a.map(Double.init) }
private func d(_ a: [Double]) -> [Double] { a }
private func d(_ x: Double) -> [Double] { [x] }
private func d(_ x: Float) -> [Double] { [Double(x)] }
private func d(_ n: Int) -> [Double] { [Double(n)] }
private func d(_ b: Bool) -> [Double] { [b ? 1 : 0] }
private func d(_ u: RealUncertainty) -> [Double] { u.values + u.stdDev }
private func d(_ u: RealUncertaintyF32) -> [Double] { d(u.values) + d(u.stdDev) }
private func d(_ u: MellinUncertainty) -> [Double] { d(u.values) + u.covariance }
private func d(_ u: MellinUncertaintyF32) -> [Double] { d(u.values) + d(u.covariance) }

private let x4: [Double] = [1, 2, 3, 4]
private let f4: [Float] = [1, 2, 3, 4]
private let ones = [Complex](repeating: Complex(re: 1, im: 0), count: 4)
private let onesF = [ComplexF32](repeating: ComplexF32(re: 1, im: 0), count: 4)

/// One direct comparison with the C reference output: the same calls as the Java replay.
private let cCalls: [(String, @Sendable () throws -> [Double])] = [
    ("ln_gamma", { d(try Fftlog.lnGamma(Complex(re: 1, im: 0))) }),
    ("reciprocal_center", { d(try Fftlog.reciprocalCenter(1.0, 0.0)) }),
    ("low_ringing_offset", { d(try Fftlog.lowRingingOffset(mu: 0, bias: 0, dln: 0.25, initial: 0)) }),
    ("fht_scratch_len", { d(try Fftlog.fhtScratchLen(4)) }),
    ("new", { d(try Fftlog.newComplex(3.0, 4.0)) }),
    ("from_f64", { d(try Fftlog.fromF64(1.0)) }),
    ("to_f64", { d(try Fftlog.toF64(1.0)) }),
    ("is_finite", { d(try Fftlog.isFinite(1.0)) }),
    ("ln", { d(try Fftlog.ln(1.0)) }),
    ("atan2", { d(try Fftlog.atan2(1.0, 1.0)) }),
    ("hypot", { d(try Fftlog.hypot(1.0, 4.0)) }),
    ("log_grid", { d(try Fftlog.logGrid(center: 1.0, dln: 0.25, n: 4)) }),
    ("coefficients", { d(try Fftlog.coefficients(mu: 0, bias: 0, n: 4, dln: 0.25, offset: 0)) }),
    ("fht", { d(try Fftlog.fht(x4, mu: 0, dln: 0.25, offset: 0, bias: 0)) }),
    ("ifht", { d(try Fftlog.ifht(x4, mu: 0, dln: 0.25, offset: 0, bias: 0)) }),
    ("ln_gamma_f32", { d(try Fftlog.lnGamma(ComplexF32(re: 1, im: 0))) }),
    ("reciprocal_center_f32", { d(try Fftlog.reciprocalCenter(Float(1), Float(0))) }),
    ("low_ringing_offset_f32", { d(try Fftlog.lowRingingOffset(mu: Float(0), bias: 0, dln: 0.25, initial: 0)) }),
    ("fht_scratch_len_f32", { d(try Fftlog.fhtScratchLenF32(4)) }),
    ("new_f32", { d(try Fftlog.newComplex(Float(3), Float(4))) }),
    ("from_f64_f32", { d(try Fftlog.fromF64F32(1.0)) }),
    ("to_f64_f32", { d(try Fftlog.toF64(Float(1))) }),
    ("is_finite_f32", { d(try Fftlog.isFinite(Float(1))) }),
    ("ln_f32", { d(try Fftlog.ln(Float(1))) }),
    ("atan2_f32", { d(try Fftlog.atan2(Float(1), Float(1))) }),
    ("hypot_f32", { d(try Fftlog.hypot(Float(1), Float(4))) }),
    ("log_grid_f32", { d(try Fftlog.logGrid(center: Float(1), dln: 0.25, n: 4)) }),
    ("coefficients_f32", { d(try Fftlog.coefficients(mu: Float(0), bias: 0, n: 4, dln: 0.25, offset: 0)) }),
    ("fht_f32", { d(try Fftlog.fht(f4, mu: 0, dln: 0.25, offset: 0, bias: 0)) }),
    ("ifht_f32", { d(try Fftlog.ifht(f4, mu: 0, dln: 0.25, offset: 0, bias: 0)) }),
    ("spherical_bessel", { d(try Fftlog.sphericalBessel(x4, mu: 0, dln: 0.25, offset: 0, bias: 0)) }),
    ("ispherical_bessel", { d(try Fftlog.isphericalBessel(x4, mu: 0, dln: 0.25, offset: 0, bias: 0)) }),
    ("spherical_bessel_f32", { d(try Fftlog.sphericalBessel(f4, mu: 0, dln: 0.25, offset: 0, bias: 0)) }),
    ("ispherical_bessel_f32", { d(try Fftlog.isphericalBessel(f4, mu: 0, dln: 0.25, offset: 0, bias: 0)) }),
    ("mellin_scratch_len", { d(try Fftlog.mellinScratchLen(4)) }),
    ("fht_u_scratch_len", { d(try Fftlog.fhtUScratchLen(4)) }),
    ("fht_u", { d(try Fftlog.fhtU(x4, stdDev: [0.1], mu: 0, dln: 0.25, offset: 0, bias: 0)) }),
    ("ifht_u", { d(try Fftlog.ifhtU(x4, stdDev: [0.1], mu: 0, dln: 0.25, offset: 0, bias: 0)) }),
    ("spherical_bessel_u", { d(try Fftlog.sphericalBesselU(x4, stdDev: [0.1], mu: 0, dln: 0.25, offset: 0, bias: 0)) }),
    ("ispherical_bessel_u", { d(try Fftlog.isphericalBesselU(x4, stdDev: [0.1], mu: 0, dln: 0.25, offset: 0, bias: 0)) }),
    ("mellin", { d(try Fftlog.mellin(x4, dln: 0.25, c: 0)) }),
    ("mellin_u", { d(try Fftlog.mellinU(x4, stdDev: [0.1], dln: 0.25, c: 0)) }),
    ("inverse_mellin", { d(try Fftlog.inverseMellin(ones, dln: 0.25, c: 0)) }),
    ("amplitude_phase_std", { d(try Fftlog.amplitudePhaseStd(re: 3, im: 4, varRe: 0.01, varIm: 0.01, cov: 0)) }),
    ("mellin_scratch_len_f32", { d(try Fftlog.mellinScratchLenF32(4)) }),
    ("fht_u_scratch_len_f32", { d(try Fftlog.fhtUScratchLenF32(4)) }),
    ("fht_u_f32", { d(try Fftlog.fhtU(f4, stdDev: [0.1], mu: 0, dln: 0.25, offset: 0, bias: 0)) }),
    ("ifht_u_f32", { d(try Fftlog.ifhtU(f4, stdDev: [0.1], mu: 0, dln: 0.25, offset: 0, bias: 0)) }),
    ("spherical_bessel_u_f32", { d(try Fftlog.sphericalBesselU(f4, stdDev: [0.1], mu: 0, dln: 0.25, offset: 0, bias: 0)) }),
    ("ispherical_bessel_u_f32", { d(try Fftlog.isphericalBesselU(f4, stdDev: [0.1], mu: 0, dln: 0.25, offset: 0, bias: 0)) }),
    ("mellin_f32", { d(try Fftlog.mellin(f4, dln: 0.25, c: 0)) }),
    ("mellin_u_f32", { d(try Fftlog.mellinU(f4, stdDev: [0.1], dln: 0.25, c: 0)) }),
    ("inverse_mellin_f32", { d(try Fftlog.inverseMellin(onesF, dln: 0.25, c: 0)) }),
    ("amplitude_phase_std_f32", { d(try Fftlog.amplitudePhaseStd(re: Float(3), im: 4, varRe: 0.01, varIm: 0.01, cov: 0)) }),
    ("hankel_ogata_nodes", { d(try Fftlog.hankelOgataNodes(nu: 0, k: 1.0, n: 4, h: 0.05)) }),
    ("hankel_ogata", { d(try Fftlog.hankelOgata(x4, nu: 0, k: 1.0, n: 4, h: 0.05)) }),
]

final class ReplayTests: XCTestCase {
    /// Each result of a Swift call is equal to the output of the same call in C.
    func testDirectCReplay() throws {
        guard let path = ProcessInfo.processInfo.environment["RICEMATH_SWIFT_ORACLE"] else {
            return XCTFail("the variable RICEMATH_SWIFT_ORACLE is not set")
        }
        let text = try String(contentsOfFile: path, encoding: .utf8)
        var rows: [String: [Double]] = [:]
        for line in text.split(separator: "\n") {
            let parts = line.split(separator: " ")
            rows[String(parts[0])] = parts.dropFirst().map { Double($0) ?? .nan }
        }
        XCTAssertFalse(rows.isEmpty, "the C reference output has no row")
        for (name, call) in cCalls {
            guard let want = rows.removeValue(forKey: name) else { XCTFail("no C row for \(name)"); continue }
            near(try call(), want, 0, name)
        }
        XCTAssertTrue(rows.isEmpty, "C rows with no Swift call: \(rows.keys.sorted())")
        let header = Set(headerFunctions().map { String($0.dropFirst("rm_fftlog_".count)) })
        // The replay table covers wrapped calls; the coverage test checks each declared exclusion.
        let excluded = Set(readRepoFile("swift/not-in-this-package.tsv")
            .split(separator: "\n").filter { !$0.hasPrefix("#") }
            .compactMap { $0.split(separator: "\t").first }
            .map { String($0.dropFirst("rm_fftlog_".count)) })
        XCTAssertEqual(header, Set(cCalls.map { $0.0 }).union(excluded),
                       "the replay table, exclusions and headers differ")
    }

    private func fixtureRows() -> [[String]] {
        let lines = readRepoFile("tests/fixtures/values.tsv").split(separator: "\n", omittingEmptySubsequences: true)
        return lines.dropFirst(2).map { $0.split(separator: "\t", omittingEmptySubsequences: false).map(String.init) }
    }

    private func numbers(_ text: String) -> [Double] { text.split(separator: ",").map { Double($0)! } }

    /// The fixture replay of the Java test, at its tolerances, in double precision.
    func testDoubleFixtures() throws {
        var counts: [String: Int] = [:]
        let eps = Double.ulpOfOne
        for row in fixtureRows() {
            let a = row[1].split(separator: ";", omittingEmptySubsequences: false).map(String.init)
            let scale = row[4].isEmpty ? 1.0 : Double(row[4])!
            counts[row[0], default: 0] += 1
            let want = numbers(row[3])
            switch row[0] {
            case "ln_gamma":
                near(d(try Fftlog.lnGamma(Complex(re: Double(a[0])!, im: Double(a[1])!))), want, 512 * eps * scale, row[0])
            case "low_ringing_offset":
                near([try Fftlog.lowRingingOffset(mu: Double(a[0])!, bias: Double(a[1])!, dln: Double(a[2])!, initial: Double(a[3])!)], want, 512 * eps * scale, row[0])
            case "coefficients":
                near(d(try Fftlog.coefficients(mu: Double(a[0])!, bias: Double(a[1])!, n: Int(a[2])!, dln: Double(a[3])!, offset: Double(a[4])!)), want, 512 * eps * scale, row[0])
            case "fht":
                near(try Fftlog.fht(numbers(a[4]), mu: Double(a[0])!, dln: Double(a[2])!, offset: Double(a[3])!, bias: Double(a[1])!), want, 512 * eps * scale, row[0])
            case "gaussian_pair":
                let step = Double(a[1])!
                let got = try Fftlog.fht(numbers(a[2]), mu: Double(a[0])!, dln: step, offset: 0, bias: 0)
                near(gaussianWindow(got, step), want, (1.6e-6 + 8 * eps) * scale, "Gaussian analytic pair")
            default:
                XCTFail("unknown fixture \(row[0])")
            }
        }
        XCTAssertEqual(counts, ["ln_gamma": 72, "low_ringing_offset": 18, "coefficients": 36, "fht": 18, "gaussian_pair": 2])
    }

    /// The same rows in single precision, at the single precision tolerances of the Java test.
    func testFloatFixtures() throws {
        var count = 0
        let eps = Double(Float.ulpOfOne)
        for row in fixtureRows() {
            let a = row[1].split(separator: ";", omittingEmptySubsequences: false).map(String.init)
            let scale = Double(row[4])!
            let want = numbers(row[3])
            func f(_ i: Int) -> Float { Float(a[i])! }
            var tolerance = 128 * eps * scale
            let got: [Double]
            switch row[0] {
            case "ln_gamma":
                got = d(try Fftlog.lnGamma(ComplexF32(re: f(0), im: f(1)))); tolerance = 64 * eps * scale
            case "low_ringing_offset":
                got = [Double(try Fftlog.lowRingingOffset(mu: f(0), bias: f(1), dln: f(2), initial: f(3)))]
            case "coefficients":
                got = d(try Fftlog.coefficients(mu: f(0), bias: f(1), n: Int(a[2])!, dln: f(3), offset: f(4)))
            case "fht":
                got = d(try Fftlog.fht(numbers(a[4]).map { Float($0) }, mu: f(0), dln: f(2), offset: f(3), bias: f(1))); tolerance = 512 * eps * scale
            case "gaussian_pair":
                let step = Double(a[1])!
                let out = try Fftlog.fht(numbers(a[2]).map { Float($0) }, mu: f(0), dln: f(1), offset: 0, bias: 0)
                got = gaussianWindow(d(out), step); tolerance = (1.6e-6 + 8 * eps) * scale
            default:
                return XCTFail("unknown fixture \(row[0])")
            }
            near(got, want, tolerance, row[0] + " f32")
            count += 1
        }
        XCTAssertEqual(count, 146)
    }

    private func gaussianWindow(_ values: [Double], _ step: Double) -> [Double] {
        var x = -127.5 * step
        var selected: [Double] = []
        for value in values {
            let k = exp(x)
            x += step
            if k > 0.1 && k < 5 { selected.append(value) }
        }
        return selected
    }

    /// Functions with no fixture rows are named here with the reason. This is not a failure.
    func testNamesFunctionsWithNoFixtureData() {
        let withData: Set<String> = ["ln_gamma", "low_ringing_offset", "coefficients", "fht"]
        let missing = headerFunctions().filter { name in
            !withData.contains(String(name.dropFirst("rm_fftlog_".count)).replacingOccurrences(of: "_f32", with: ""))
        }
        for name in missing {
            print("no fixture data: \(name): tests/fixtures/values.tsv has no row for it; it is compared with the C output")
        }
        XCTAssertFalse(missing.isEmpty)
    }
}
