// Types and helpers of the Swift wrapper.
import CRiceMathFftlog

/// A complex number in double precision.
public struct Complex: Sendable, Equatable {
    /// Real part.
    public var re: Double
    /// Imaginary part.
    public var im: Double
    /// Make a complex number from its parts.
    public init(re: Double, im: Double) { self.re = re; self.im = im }
    init(_ c: rm_fftlog_complex) { re = c.re; im = c.im }
    var c: rm_fftlog_complex { rm_fftlog_complex(re: re, im: im) }
}

/// A complex number in single precision.
public struct ComplexF32: Sendable, Equatable {
    /// Real part.
    public var re: Float
    /// Imaginary part.
    public var im: Float
    /// Make a complex number from its parts.
    public init(re: Float, im: Float) { self.re = re; self.im = im }
    init(_ c: rm_fftlog_complex_f32) { re = c.re; im = c.im }
    var c: rm_fftlog_complex_f32 { rm_fftlog_complex_f32(re: re, im: im) }
}

/// Values with one independent standard uncertainty for each value, in double precision.
public struct RealUncertainty: Sendable, Equatable {
    /// Transform values.
    public let values: [Double]
    /// Standard uncertainties, in output units.
    public let stdDev: [Double]
}

/// Values with one independent standard uncertainty for each value, in single precision.
public struct RealUncertaintyF32: Sendable, Equatable {
    /// Transform values.
    public let values: [Float]
    /// Standard uncertainties, in output units.
    public let stdDev: [Float]
}

/// Mellin values with covariance triples (varRe, varIm, covReIm), in double precision.
public struct MellinUncertainty: Sendable, Equatable {
    /// Mellin values.
    public let values: [Complex]
    /// A flat array of triples, in squared output units.
    public let covariance: [Double]
}

/// Mellin values with covariance triples (varRe, varIm, covReIm), in single precision.
public struct MellinUncertaintyF32: Sendable, Equatable {
    /// Mellin values.
    public let values: [ComplexF32]
    /// A flat array of triples, in squared output units.
    public let covariance: [Float]
}

/// The error of a call: the kind and the two C detail strings.
public struct FftlogError: Error, Sendable, CustomStringConvertible {
    /// The kind of an error.
    public enum Kind: Sendable, Equatable {
        /// An argument has an invalid value.
        case invalid
        /// A length does not fit.
        case length
        /// A size overflows.
        case overflow
        /// A null pointer was passed.
        case null
        /// A fault inside the library.
        case internalFault
        /// A status that this package does not know.
        case unknown(Int32)
    }
    /// The kind of the error.
    public let kind: Kind
    /// The name of the argument that the library rejected; it can be empty.
    public let argument: String
    /// The reason that the library gave.
    public let reason: String
    /// A line with the kind, the argument and the reason.
    public var description: String { "\(kind) \(argument) \(reason)" }
}

func text<T>(_ tuple: T) -> String {
    withUnsafeBytes(of: tuple) { String(decoding: $0.prefix { $0 != 0 }, as: UTF8.self) }
}

func call(_ body: (UnsafeMutablePointer<rm_fftlog_detail>) -> Int32) throws {
    var detail = rm_fftlog_detail()
    let status = withUnsafeMutablePointer(to: &detail) { body($0) }
    if status == 0 { return }
    let kind: FftlogError.Kind
    switch status {
    case 1: kind = .invalid
    case 2: kind = .length
    case 3: kind = .overflow
    case 4: kind = .null
    case 5: kind = .internalFault
    default: kind = .unknown(status)
    }
    throw FftlogError(kind: kind, argument: text(detail.argument), reason: text(detail.reason))
}

func scalar<T>(_ zero: T, _ body: (UnsafeMutablePointer<T>, UnsafeMutablePointer<rm_fftlog_detail>) -> Int32) throws -> T {
    var out = zero
    try call { detail in withUnsafeMutablePointer(to: &out) { body($0, detail) } }
    return out
}

func count(_ n: Int, _ name: String) throws {
    if n < 0 { throw FftlogError(kind: .invalid, argument: name, reason: "must not be negative") }
}

/// A native buffer for one call. It always holds at least one item, so its pointer is never null.
final class Buf<T> {
    let p: UnsafeMutablePointer<T>
    let count: Int
    init(count: Int, zero: T) {
        self.count = count
        p = UnsafeMutablePointer<T>.allocate(capacity: max(count, 1))
        p.initialize(repeating: zero, count: max(count, 1))
    }
    init(_ a: [T]) {
        count = a.count
        p = UnsafeMutablePointer<T>.allocate(capacity: max(a.count, 1))
        a.withUnsafeBufferPointer { if let base = $0.baseAddress { p.initialize(from: base, count: a.count) } }
    }
    var array: [T] { Array(UnsafeBufferPointer(start: p, count: count)) }
    deinit { p.deallocate() }
}
