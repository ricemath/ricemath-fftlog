// Swift wrapper of the C library. Each function calls one C symbol and throws FftlogError.
import CRiceMathFftlog

/// Namespace of the functions of the library.
public enum Fftlog {

    // MARK: Double precision
    /// Natural log of the complex gamma function. The phase is in radians.
    public static func lnGamma(_ z: Complex) throws -> Complex {
        Complex(try scalar(rm_fftlog_complex()) { rm_fftlog_ln_gamma(z.c, $0, $1) })
    }
    /// Center of the partner grid, in reciprocal center units.
    public static func reciprocalCenter(_ center: Double, _ offset: Double) throws -> Double {
        try scalar(0) { rm_fftlog_reciprocal_center(center, offset, $0, $1) }
    }
    /// Low-ringing offset in natural log units.
    public static func lowRingingOffset(mu: Double, bias: Double, dln: Double, initial: Double) throws -> Double {
        try scalar(0) { rm_fftlog_low_ringing_offset(mu, bias, dln, initial, $0, $1) }
    }
    /// Complex scratch item count.
    public static func fhtScratchLen(_ n: Int) throws -> Int {
        try scalar(0) { rm_fftlog_fht_scratch_len(n, $0, $1) }
    }
    /// Complex value from its real and imaginary parts.
    public static func newComplex(_ re: Double, _ im: Double) throws -> Complex {
        Complex(try scalar(rm_fftlog_complex()) { rm_fftlog_new(re, im, $0, $1) })
    }
    /// Convert a double to this precision.
    public static func fromF64(_ v: Double) throws -> Double {
        try scalar(0) { rm_fftlog_from_f64(v, $0, $1) }
    }
    /// Convert this precision to double.
    public static func toF64(_ v: Double) throws -> Double {
        try scalar(0) { rm_fftlog_to_f64(v, $0, $1) }
    }
    /// True if the value is finite.
    public static func isFinite(_ v: Double) throws -> Bool {
        try scalar(Int32(0)) { rm_fftlog_is_finite(v, $0, $1) } != 0
    }
    /// Natural logarithm of the value.
    public static func ln(_ v: Double) throws -> Double {
        try scalar(0) { rm_fftlog_ln(v, $0, $1) }
    }
    /// Angle of (x, v), in radians.
    public static func atan2(_ v: Double, _ x: Double) throws -> Double {
        try scalar(0) { rm_fftlog_atan2(v, x, $0, $1) }
    }
    /// Length of (v, y), in input units.
    public static func hypot(_ v: Double, _ y: Double) throws -> Double {
        try scalar(0) { rm_fftlog_hypot(v, y, $0, $1) }
    }
    /// Logarithmic grid around center, in center units.
    public static func logGrid(center: Double, dln: Double, n: Int) throws -> [Double] {
        try count(n, "n")
        let out = Buf(count: n, zero: (Double)(0))
        try call { rm_fftlog_log_grid(center, dln, out.p, out.count, $0) }
        return out.array
    }
    /// FFTLog coefficients, with n / 2 + 1 complex items.
    public static func coefficients(mu: Double, bias: Double, n: Int, dln: Double, offset: Double) throws -> [Complex] {
        try count(n, "n")
        let out = Buf(count: n / 2 + 1, zero: rm_fftlog_complex()), work = Buf(count: n / 2 + 1, zero: rm_fftlog_complex())
        try call { rm_fftlog_coefficients(mu, bias, n, dln, offset, out.p, out.count, work.p, work.count, $0) }
        return out.array.map { Complex($0) }
    }
    /// Forward Hankel transform of real log-grid samples.
    public static func fht(_ a: [Double], mu: Double, dln: Double, offset: Double, bias: Double) throws -> [Double] {
        let x = Buf(a), out = Buf(count: a.count, zero: (Double)(0))
        let scratch = Buf(count: a.isEmpty ? 0 : try fhtScratchLen(a.count), zero: rm_fftlog_complex())
        try call { rm_fftlog_fht(x.p, x.count, mu, dln, offset, bias, out.p, out.count, scratch.p, scratch.count, $0) }
        return out.array
    }
    /// Inverse Hankel transform, with the same grid parameters.
    public static func ifht(_ a: [Double], mu: Double, dln: Double, offset: Double, bias: Double) throws -> [Double] {
        let x = Buf(a), out = Buf(count: a.count, zero: (Double)(0))
        let scratch = Buf(count: a.isEmpty ? 0 : try fhtScratchLen(a.count), zero: rm_fftlog_complex())
        try call { rm_fftlog_ifht(x.p, x.count, mu, dln, offset, bias, out.p, out.count, scratch.p, scratch.count, $0) }
        return out.array
    }
    /// Spherical transform of real log-grid samples, in sample units.
    public static func sphericalBessel(_ a: [Double], mu: Double, dln: Double, offset: Double, bias: Double) throws -> [Double] {
        let x = Buf(a), out = Buf(count: a.count, zero: (Double)(0))
        let scratch = Buf(count: a.isEmpty ? 0 : try fhtScratchLen(a.count), zero: rm_fftlog_complex())
        try call { rm_fftlog_spherical_bessel(x.p, x.count, mu, dln, offset, bias, out.p, out.count, scratch.p, scratch.count, $0) }
        return out.array
    }
    /// Inverse spherical transform, in sample units.
    public static func isphericalBessel(_ a: [Double], mu: Double, dln: Double, offset: Double, bias: Double) throws -> [Double] {
        let x = Buf(a), out = Buf(count: a.count, zero: (Double)(0))
        let scratch = Buf(count: a.isEmpty ? 0 : try fhtScratchLen(a.count), zero: rm_fftlog_complex())
        try call { rm_fftlog_ispherical_bessel(x.p, x.count, mu, dln, offset, bias, out.p, out.count, scratch.p, scratch.count, $0) }
        return out.array
    }

    /// Complex scratch item count.
    public static func mellinScratchLen(_ n: Int) throws -> Int {
        try scalar(0) { rm_fftlog_mellin_scratch_len(n, $0, $1) }
    }
    /// Complex scratch item count.
    public static func fhtUScratchLen(_ n: Int) throws -> Int {
        try scalar(0) { rm_fftlog_fht_u_scratch_len(n, $0, $1) }
    }
    /// Forward Hankel transform with independent output uncertainties.
    public static func fhtU(_ a: [Double], stdDev: [Double], mu: Double, dln: Double, offset: Double, bias: Double) throws -> RealUncertainty {
        let x = Buf(a), s = Buf(stdDev), out = Buf(count: a.count, zero: (Double)(0)), outStd = Buf(count: a.count, zero: (Double)(0))
        let scratch = Buf(count: a.isEmpty ? 0 : try fhtUScratchLen(a.count), zero: rm_fftlog_complex())
        try call { rm_fftlog_fht_u(x.p, x.count, s.p, s.count, mu, dln, offset, bias, out.p, out.count, outStd.p, outStd.count, scratch.p, scratch.count, $0) }
        return RealUncertainty(values: out.array, stdDev: outStd.array)
    }
    /// Inverse Hankel transform with independent output uncertainties.
    public static func ifhtU(_ a: [Double], stdDev: [Double], mu: Double, dln: Double, offset: Double, bias: Double) throws -> RealUncertainty {
        let x = Buf(a), s = Buf(stdDev), out = Buf(count: a.count, zero: (Double)(0)), outStd = Buf(count: a.count, zero: (Double)(0))
        let scratch = Buf(count: a.isEmpty ? 0 : try fhtUScratchLen(a.count), zero: rm_fftlog_complex())
        try call { rm_fftlog_ifht_u(x.p, x.count, s.p, s.count, mu, dln, offset, bias, out.p, out.count, outStd.p, outStd.count, scratch.p, scratch.count, $0) }
        return RealUncertainty(values: out.array, stdDev: outStd.array)
    }
    /// Spherical transform with independent output uncertainties.
    public static func sphericalBesselU(_ a: [Double], stdDev: [Double], mu: Double, dln: Double, offset: Double, bias: Double) throws -> RealUncertainty {
        let x = Buf(a), s = Buf(stdDev), out = Buf(count: a.count, zero: (Double)(0)), outStd = Buf(count: a.count, zero: (Double)(0))
        let scratch = Buf(count: a.isEmpty ? 0 : try fhtUScratchLen(a.count), zero: rm_fftlog_complex())
        try call { rm_fftlog_spherical_bessel_u(x.p, x.count, s.p, s.count, mu, dln, offset, bias, out.p, out.count, outStd.p, outStd.count, scratch.p, scratch.count, $0) }
        return RealUncertainty(values: out.array, stdDev: outStd.array)
    }
    /// Inverse spherical transform with independent output uncertainties.
    public static func isphericalBesselU(_ a: [Double], stdDev: [Double], mu: Double, dln: Double, offset: Double, bias: Double) throws -> RealUncertainty {
        let x = Buf(a), s = Buf(stdDev), out = Buf(count: a.count, zero: (Double)(0)), outStd = Buf(count: a.count, zero: (Double)(0))
        let scratch = Buf(count: a.isEmpty ? 0 : try fhtUScratchLen(a.count), zero: rm_fftlog_complex())
        try call { rm_fftlog_ispherical_bessel_u(x.p, x.count, s.p, s.count, mu, dln, offset, bias, out.p, out.count, outStd.p, outStd.count, scratch.p, scratch.count, $0) }
        return RealUncertainty(values: out.array, stdDev: outStd.array)
    }

    /// Mellin sum of real log-grid samples, in sample units.
    public static func mellin(_ a: [Double], dln: Double, c: Double) throws -> [Complex] {
        let x = Buf(a), out = Buf(count: a.count, zero: rm_fftlog_complex())
        let scratch = Buf(count: a.isEmpty ? 0 : try mellinScratchLen(a.count), zero: rm_fftlog_complex())
        try call { rm_fftlog_mellin(x.p, x.count, dln, c, out.p, out.count, scratch.p, scratch.count, $0) }
        return out.array.map { Complex($0) }
    }
    /// Mellin values with independent uncertainties. The covariance holds triples (varRe, varIm, covReIm).
    public static func mellinU(_ a: [Double], stdDev: [Double], dln: Double, c: Double) throws -> MellinUncertainty {
        let x = Buf(a), s = Buf(stdDev), out = Buf(count: a.count, zero: rm_fftlog_complex())
        let cov = Buf(count: a.count * 3, zero: (Double)(0))
        let scratch = Buf(count: a.isEmpty ? 0 : try mellinScratchLen(a.count), zero: rm_fftlog_complex())
        try call { rm_fftlog_mellin_u(x.p, x.count, s.p, s.count, dln, c, out.p, out.count, cov.p, cov.count, scratch.p, scratch.count, $0) }
        return MellinUncertainty(values: out.array.map { Complex($0) }, covariance: cov.array)
    }
    /// Inverse Mellin sum, returning real samples in sample units.
    public static func inverseMellin(_ a: [Complex], dln: Double, c: Double) throws -> [Double] {
        let x = Buf(a.map { $0.c }), out = Buf(count: a.count, zero: (Double)(0))
        let scratch = Buf(count: a.isEmpty ? 0 : try mellinScratchLen(a.count), zero: rm_fftlog_complex())
        try call { rm_fftlog_inverse_mellin(x.p, x.count, dln, c, out.p, out.count, scratch.p, scratch.count, $0) }
        return out.array
    }
    /// Amplitude and phase standard uncertainties, in sample units and radians.
    public static func amplitudePhaseStd(re: Double, im: Double, varRe: Double, varIm: Double, cov: Double) throws -> [Double] {
        let out = Buf(count: 2, zero: (Double)(0))
        try call { rm_fftlog_amplitude_phase_std(re, im, varRe, varIm, cov, out.p, $0) }
        return out.array
    }

    // MARK: Float precision
    /// Natural log of the complex gamma function. The phase is in radians.
    public static func lnGamma(_ z: ComplexF32) throws -> ComplexF32 {
        ComplexF32(try scalar(rm_fftlog_complex_f32()) { rm_fftlog_ln_gamma_f32(z.c, $0, $1) })
    }
    /// Center of the partner grid, in reciprocal center units.
    public static func reciprocalCenter(_ center: Float, _ offset: Float) throws -> Float {
        try scalar(0) { rm_fftlog_reciprocal_center_f32(center, offset, $0, $1) }
    }
    /// Low-ringing offset in natural log units.
    public static func lowRingingOffset(mu: Float, bias: Float, dln: Float, initial: Float) throws -> Float {
        try scalar(0) { rm_fftlog_low_ringing_offset_f32(mu, bias, dln, initial, $0, $1) }
    }
    /// Complex scratch item count.
    public static func fhtScratchLenF32(_ n: Int) throws -> Int {
        try scalar(0) { rm_fftlog_fht_scratch_len_f32(n, $0, $1) }
    }
    /// Complex value from its real and imaginary parts.
    public static func newComplex(_ re: Float, _ im: Float) throws -> ComplexF32 {
        ComplexF32(try scalar(rm_fftlog_complex_f32()) { rm_fftlog_new_f32(re, im, $0, $1) })
    }
    /// Convert a double to this precision.
    public static func fromF64F32(_ v: Double) throws -> Float {
        try scalar(0) { rm_fftlog_from_f64_f32(v, $0, $1) }
    }
    /// Convert this precision to double.
    public static func toF64(_ v: Float) throws -> Double {
        try scalar(0) { rm_fftlog_to_f64_f32(v, $0, $1) }
    }
    /// True if the value is finite.
    public static func isFinite(_ v: Float) throws -> Bool {
        try scalar(Int32(0)) { rm_fftlog_is_finite_f32(v, $0, $1) } != 0
    }
    /// Natural logarithm of the value.
    public static func ln(_ v: Float) throws -> Float {
        try scalar(0) { rm_fftlog_ln_f32(v, $0, $1) }
    }
    /// Angle of (x, v), in radians.
    public static func atan2(_ v: Float, _ x: Float) throws -> Float {
        try scalar(0) { rm_fftlog_atan2_f32(v, x, $0, $1) }
    }
    /// Length of (v, y), in input units.
    public static func hypot(_ v: Float, _ y: Float) throws -> Float {
        try scalar(0) { rm_fftlog_hypot_f32(v, y, $0, $1) }
    }
    /// Logarithmic grid around center, in center units.
    public static func logGrid(center: Float, dln: Float, n: Int) throws -> [Float] {
        try count(n, "n")
        let out = Buf(count: n, zero: (Float)(0))
        try call { rm_fftlog_log_grid_f32(center, dln, out.p, out.count, $0) }
        return out.array
    }
    /// FFTLog coefficients, with n / 2 + 1 complex items.
    public static func coefficients(mu: Float, bias: Float, n: Int, dln: Float, offset: Float) throws -> [ComplexF32] {
        try count(n, "n")
        let out = Buf(count: n / 2 + 1, zero: rm_fftlog_complex_f32()), work = Buf(count: n / 2 + 1, zero: rm_fftlog_complex_f32())
        try call { rm_fftlog_coefficients_f32(mu, bias, n, dln, offset, out.p, out.count, work.p, work.count, $0) }
        return out.array.map { ComplexF32($0) }
    }
    /// Forward Hankel transform of real log-grid samples.
    public static func fht(_ a: [Float], mu: Float, dln: Float, offset: Float, bias: Float) throws -> [Float] {
        let x = Buf(a), out = Buf(count: a.count, zero: (Float)(0))
        let scratch = Buf(count: a.isEmpty ? 0 : try fhtScratchLenF32(a.count), zero: rm_fftlog_complex_f32())
        try call { rm_fftlog_fht_f32(x.p, x.count, mu, dln, offset, bias, out.p, out.count, scratch.p, scratch.count, $0) }
        return out.array
    }
    /// Inverse Hankel transform, with the same grid parameters.
    public static func ifht(_ a: [Float], mu: Float, dln: Float, offset: Float, bias: Float) throws -> [Float] {
        let x = Buf(a), out = Buf(count: a.count, zero: (Float)(0))
        let scratch = Buf(count: a.isEmpty ? 0 : try fhtScratchLenF32(a.count), zero: rm_fftlog_complex_f32())
        try call { rm_fftlog_ifht_f32(x.p, x.count, mu, dln, offset, bias, out.p, out.count, scratch.p, scratch.count, $0) }
        return out.array
    }
    /// Spherical transform of real log-grid samples, in sample units.
    public static func sphericalBessel(_ a: [Float], mu: Float, dln: Float, offset: Float, bias: Float) throws -> [Float] {
        let x = Buf(a), out = Buf(count: a.count, zero: (Float)(0))
        let scratch = Buf(count: a.isEmpty ? 0 : try fhtScratchLenF32(a.count), zero: rm_fftlog_complex_f32())
        try call { rm_fftlog_spherical_bessel_f32(x.p, x.count, mu, dln, offset, bias, out.p, out.count, scratch.p, scratch.count, $0) }
        return out.array
    }
    /// Inverse spherical transform, in sample units.
    public static func isphericalBessel(_ a: [Float], mu: Float, dln: Float, offset: Float, bias: Float) throws -> [Float] {
        let x = Buf(a), out = Buf(count: a.count, zero: (Float)(0))
        let scratch = Buf(count: a.isEmpty ? 0 : try fhtScratchLenF32(a.count), zero: rm_fftlog_complex_f32())
        try call { rm_fftlog_ispherical_bessel_f32(x.p, x.count, mu, dln, offset, bias, out.p, out.count, scratch.p, scratch.count, $0) }
        return out.array
    }

    /// Complex scratch item count.
    public static func mellinScratchLenF32(_ n: Int) throws -> Int {
        try scalar(0) { rm_fftlog_mellin_scratch_len_f32(n, $0, $1) }
    }
    /// Complex scratch item count.
    public static func fhtUScratchLenF32(_ n: Int) throws -> Int {
        try scalar(0) { rm_fftlog_fht_u_scratch_len_f32(n, $0, $1) }
    }
    /// Forward Hankel transform with independent output uncertainties.
    public static func fhtU(_ a: [Float], stdDev: [Float], mu: Float, dln: Float, offset: Float, bias: Float) throws -> RealUncertaintyF32 {
        let x = Buf(a), s = Buf(stdDev), out = Buf(count: a.count, zero: (Float)(0)), outStd = Buf(count: a.count, zero: (Float)(0))
        let scratch = Buf(count: a.isEmpty ? 0 : try fhtUScratchLenF32(a.count), zero: rm_fftlog_complex_f32())
        try call { rm_fftlog_fht_u_f32(x.p, x.count, s.p, s.count, mu, dln, offset, bias, out.p, out.count, outStd.p, outStd.count, scratch.p, scratch.count, $0) }
        return RealUncertaintyF32(values: out.array, stdDev: outStd.array)
    }
    /// Inverse Hankel transform with independent output uncertainties.
    public static func ifhtU(_ a: [Float], stdDev: [Float], mu: Float, dln: Float, offset: Float, bias: Float) throws -> RealUncertaintyF32 {
        let x = Buf(a), s = Buf(stdDev), out = Buf(count: a.count, zero: (Float)(0)), outStd = Buf(count: a.count, zero: (Float)(0))
        let scratch = Buf(count: a.isEmpty ? 0 : try fhtUScratchLenF32(a.count), zero: rm_fftlog_complex_f32())
        try call { rm_fftlog_ifht_u_f32(x.p, x.count, s.p, s.count, mu, dln, offset, bias, out.p, out.count, outStd.p, outStd.count, scratch.p, scratch.count, $0) }
        return RealUncertaintyF32(values: out.array, stdDev: outStd.array)
    }
    /// Spherical transform with independent output uncertainties.
    public static func sphericalBesselU(_ a: [Float], stdDev: [Float], mu: Float, dln: Float, offset: Float, bias: Float) throws -> RealUncertaintyF32 {
        let x = Buf(a), s = Buf(stdDev), out = Buf(count: a.count, zero: (Float)(0)), outStd = Buf(count: a.count, zero: (Float)(0))
        let scratch = Buf(count: a.isEmpty ? 0 : try fhtUScratchLenF32(a.count), zero: rm_fftlog_complex_f32())
        try call { rm_fftlog_spherical_bessel_u_f32(x.p, x.count, s.p, s.count, mu, dln, offset, bias, out.p, out.count, outStd.p, outStd.count, scratch.p, scratch.count, $0) }
        return RealUncertaintyF32(values: out.array, stdDev: outStd.array)
    }
    /// Inverse spherical transform with independent output uncertainties.
    public static func isphericalBesselU(_ a: [Float], stdDev: [Float], mu: Float, dln: Float, offset: Float, bias: Float) throws -> RealUncertaintyF32 {
        let x = Buf(a), s = Buf(stdDev), out = Buf(count: a.count, zero: (Float)(0)), outStd = Buf(count: a.count, zero: (Float)(0))
        let scratch = Buf(count: a.isEmpty ? 0 : try fhtUScratchLenF32(a.count), zero: rm_fftlog_complex_f32())
        try call { rm_fftlog_ispherical_bessel_u_f32(x.p, x.count, s.p, s.count, mu, dln, offset, bias, out.p, out.count, outStd.p, outStd.count, scratch.p, scratch.count, $0) }
        return RealUncertaintyF32(values: out.array, stdDev: outStd.array)
    }

    /// Mellin sum of real log-grid samples, in sample units.
    public static func mellin(_ a: [Float], dln: Float, c: Float) throws -> [ComplexF32] {
        let x = Buf(a), out = Buf(count: a.count, zero: rm_fftlog_complex_f32())
        let scratch = Buf(count: a.isEmpty ? 0 : try mellinScratchLenF32(a.count), zero: rm_fftlog_complex_f32())
        try call { rm_fftlog_mellin_f32(x.p, x.count, dln, c, out.p, out.count, scratch.p, scratch.count, $0) }
        return out.array.map { ComplexF32($0) }
    }
    /// Mellin values with independent uncertainties. The covariance holds triples (varRe, varIm, covReIm).
    public static func mellinU(_ a: [Float], stdDev: [Float], dln: Float, c: Float) throws -> MellinUncertaintyF32 {
        let x = Buf(a), s = Buf(stdDev), out = Buf(count: a.count, zero: rm_fftlog_complex_f32())
        let cov = Buf(count: a.count * 3, zero: (Float)(0))
        let scratch = Buf(count: a.isEmpty ? 0 : try mellinScratchLenF32(a.count), zero: rm_fftlog_complex_f32())
        try call { rm_fftlog_mellin_u_f32(x.p, x.count, s.p, s.count, dln, c, out.p, out.count, cov.p, cov.count, scratch.p, scratch.count, $0) }
        return MellinUncertaintyF32(values: out.array.map { ComplexF32($0) }, covariance: cov.array)
    }
    /// Inverse Mellin sum, returning real samples in sample units.
    public static func inverseMellin(_ a: [ComplexF32], dln: Float, c: Float) throws -> [Float] {
        let x = Buf(a.map { $0.c }), out = Buf(count: a.count, zero: (Float)(0))
        let scratch = Buf(count: a.isEmpty ? 0 : try mellinScratchLenF32(a.count), zero: rm_fftlog_complex_f32())
        try call { rm_fftlog_inverse_mellin_f32(x.p, x.count, dln, c, out.p, out.count, scratch.p, scratch.count, $0) }
        return out.array
    }
    /// Amplitude and phase standard uncertainties, in sample units and radians.
    public static func amplitudePhaseStd(re: Float, im: Float, varRe: Float, varIm: Float, cov: Float) throws -> [Float] {
        let out = Buf(count: 2, zero: (Float)(0))
        try call { rm_fftlog_amplitude_phase_std_f32(re, im, varRe, varIm, cov, out.p, $0) }
        return out.array
    }

    // MARK: Ogata (double precision only)
    /// Ogata sample positions, in reciprocal k units.
    public static func hankelOgataNodes(nu: Int32, k: Double, n: Int, h: Double) throws -> [Double] {
        try count(n, "n")
        let out = Buf(count: n, zero: 0.0)
        try call { rm_fftlog_hankel_ogata_nodes(nu, k, n, h, out.p, out.count, $0) }
        return out.array
    }
    /// Ogata integral and truncation estimate. The estimate is not a bound or a standard uncertainty.
    public static func hankelOgata(_ a: [Double], nu: Int32, k: Double, n: Int, h: Double) throws -> [Double] {
        try count(n, "n")
        let x = Buf(a), out = Buf(count: 2, zero: 0.0)
        try call { rm_fftlog_hankel_ogata(x.p, x.count, nu, k, n, h, out.p, out.count, $0) }
        return out.array
    }
    /// Ogata integral of a function. The function runs at each node before the solve; its error stops the call.
    public static func hankelOgata(_ function: (Double) throws -> Double, nu: Int32, k: Double, n: Int, h: Double) throws -> [Double] {
        let samples = try hankelOgataNodes(nu: nu, k: k, n: n, h: h).map { try function($0) }
        return try hankelOgata(samples, nu: nu, k: k, n: n, h: h)
    }
}
