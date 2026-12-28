import CRiceMathOrthopoly

/// The kind of an error that the C library reports.
public enum ErrorKind: Int32, Sendable, Equatable {
    case invalidInput = 1
    case orderTooLarge = 2
    case lengthMismatch = 3
    case emptySlice = 4
    case noConvergence = 5
    case nullPointer = 6
    case panic = 7
    case unknownError = 8
    case unknownFamily = 9
    case badStdDev = 10
    case badCorrelation = 11
    case unavailable = 12

    /// Make a kind from a status code. An unknown code gives `unknownError`.
    public init(status: Int32) {
        self = ErrorKind(rawValue: status) ?? .unknownError
    }
}

/// The error that each throwing function gives.
public struct OrthopolyError: Error, Sendable, CustomStringConvertible {
    public let kind: ErrorKind
    public let status: Int32
    public let name: String
    public let reason: String
    public let value: UInt64
    public let limit: UInt64

    public var description: String {
        let text = String(cString: rm_orthopoly_status_name(status))
        return "orthopoly error \(text) (status \(status)) name '\(name)' reason '\(reason)'"
    }

    init(status: Int32, name: String = "", reason: String = "", value: UInt64 = 0,
         limit: UInt64 = 0) {
        self.kind = ErrorKind(status: status)
        self.status = status
        self.name = name
        self.reason = reason
        self.value = value
        self.limit = limit
    }
}

private func text<T>(_ field: T) -> String {
    withUnsafeBytes(of: field) { raw in
        let bytes = raw.prefix { $0 != 0 }
        return String(decoding: bytes, as: UTF8.self)
    }
}

func check(_ status: Int32, _ detail: rm_orthopoly_error) throws {
    if status == 0 { return }
    throw OrthopolyError(
        status: status, name: text(detail.name), reason: text(detail.reason),
        value: detail.value, limit: detail.limit)
}

func checkStatus(_ status: Int32) throws {
    if status != 0 { throw OrthopolyError(status: status) }
}

func size(_ value: Int, _ name: String) throws -> Int {
    if value < 0 {
        throw OrthopolyError(status: 1, name: name, reason: "must not be negative")
    }
    return value
}

func sameLength(_ found: Int, _ expected: Int, _ name: String) throws {
    if found != expected {
        throw OrthopolyError(
            status: 3, name: name, value: UInt64(found), limit: UInt64(expected))
    }
}

/// The version of the C library.
public func version() -> String { String(cString: rm_orthopoly_version()) }

/// The largest order that the library accepts.
public func maxOrder() -> Int { Int(rm_orthopoly_max_order()) }

/// The name of a status code.
public func statusName(_ status: Int32) -> String {
    String(cString: rm_orthopoly_status_name(status))
}

/// The length of the work array that the Zernike fit needs.
public func zernikeFitWorkLen(_ ncoeffs: Int) throws -> Int {
    Int(rm_orthopoly_zernike_fit_work_len(try size(ncoeffs, "ncoeffs")))
}

/// The text of a note code of an uncertain result.
public func noteText(_ note: UInt32) -> String {
    String(cString: rm_orthopoly_note_text(note))
}

/// The family of the orthogonal polynomials.
public enum Family: Int32, Sendable, CaseIterable {
    case legendre = 0, chebyshevT, chebyshevU, hermiteH, hermiteHe, laguerre, gegenbauer, jacobi
}

/// The phase rule of the associated Legendre functions.
public enum Phase: Int32, Sendable {
    case condonShortley = 0
    case omitted = 1
}

/// The index order of the Zernike terms.
public enum ZernikeOrder: Int32, Sendable {
    case osa = 0
    case noll = 1
}

/// The norm of the Zernike terms.
public enum ZernikeNorm: Int32, Sendable {
    case unit = 0
    case orthonormal = 1
}

/// A value and its slope.
public struct Derivative<T: Sendable>: Sendable { public let value: T, derivative: T }
/// A value and its slope in theta.
public struct ThetaDerivative<T: Sendable>: Sendable { public let value: T, dtheta: T }
/// The two ends of a support.
public struct Support<T: Sendable>: Sendable { public let lo: T, hi: T }
/// The recurrence pair alpha and beta.
public struct RecurrencePair<T: Sendable>: Sendable { public let alpha: T, beta: T }
/// A real and an imaginary part.
public struct ComplexValue<T: Sendable>: Sendable { public let re: T, im: T }
/// A value and its Cartesian gradient.
public struct Gradient<T: Sendable>: Sendable { public let value: T, dx: T, dy: T }
/// The nodes and weights of a quadrature rule.
public struct Rule<T: Sendable>: Sendable { public let nodes: [T], weights: [T] }
/// The monic recurrence pairs.
public struct MonicPairs<T: Sendable>: Sendable { public let alpha: [T], beta: [T] }
/// The radial order and the azimuthal frequency of a Zernike term.
public struct ZernikeIndex: Sendable { public let n: Int, m: Int }

/// A number with its standard deviation.
public struct Measured<T: Sendable>: Sendable {
    public var value: T
    public var stdDev: T
    public init(_ value: T, stdDev: T) {
        self.value = value
        self.stdDev = stdDev
    }
}

/// The note of an uncertain result.
public struct Note: Sendable, Equatable {
    public let code: UInt32
    /// 0 none, 1 near limit, 2 unavailable.
    public var kind: UInt32 { code & 0xff }
    /// The one-based position of the input, or 0.
    public var input: UInt32 { code >> 8 }
    public var text: String { noteText(code) }
}

/// A result with a standard deviation and a note.
public struct MeasuredResult<T: Sendable>: Sendable {
    public let value: T, stdDev: T
    public let note: Note
}

/// A result pair with standard deviations and notes.
public struct MeasuredPair<T: Sendable>: Sendable {
    public let value: MeasuredResult<T>, derivative: MeasuredResult<T>
}

/// The result of a propagation call: one entry for each output.
public struct Propagated<T: Sendable>: Sendable {
    public let values: [T], stdDevs: [T]
    public let notes: [Note]
    /// The gradient, row by row (output by input).
    public let gradient: [T]
}

extension Measured where T == Double {
    var c: rm_measured { rm_measured(value: value, std_dev: stdDev) }
}
extension Measured where T == Float {
    var c: rm_measured_f32 { rm_measured_f32(value: value, std_dev: stdDev) }
}
extension MeasuredResult where T == Double {
    init(_ o: rm_measured_out) { self.init(value: o.value, stdDev: o.std_dev, note: Note(code: o.note)) }
}
extension MeasuredResult where T == Float {
    init(_ o: rm_measured_out_f32) {
        self.init(value: o.value, stdDev: o.std_dev, note: Note(code: o.note))
    }
}
extension MeasuredPair where T == Double {
    init(_ o: rm_measured_pair_out) {
        self.init(value: MeasuredResult(o.value), derivative: MeasuredResult(o.derivative))
    }
}
extension MeasuredPair where T == Float {
    init(_ o: rm_measured_pair_out_f32) {
        self.init(value: MeasuredResult(o.value), derivative: MeasuredResult(o.derivative))
    }
}
