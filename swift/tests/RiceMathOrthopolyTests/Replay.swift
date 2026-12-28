import Foundation
import RiceMathOrthopoly

/// A real number or a result part that the replay can write as text.
protocol ReplayScalar: Sendable { var hexText: String { get } }

extension Double: ReplayScalar {
    var hexText: String {
        if isNaN { return "nan" }
        let digits = String(bitPattern, radix: 16)
        return String(repeating: "0", count: 16 - digits.count) + digits
    }
}

extension Float: ReplayScalar {
    var hexText: String {
        if isNaN { return "nan" }
        let digits = String(bitPattern, radix: 16)
        return String(repeating: "0", count: 8 - digits.count) + digits
    }
}

/// A result that the replay can write as text.
protocol Replayable { var replayText: String { get } }

extension Double: Replayable { var replayText: String { "x" + hexText } }
extension Float: Replayable { var replayText: String { "x" + hexText } }
extension Bool: Replayable { var replayText: String { self ? "i1" : "i0" } }
extension Array: Replayable where Element: ReplayScalar {
    var replayText: String { "a" + map(\.hexText).joined(separator: ",") }
}
extension Derivative: Replayable where T: ReplayScalar {
    var replayText: String { "x\(value.hexText) x\(derivative.hexText)" }
}
extension Support: Replayable where T: ReplayScalar {
    var replayText: String { "x\(lo.hexText) x\(hi.hexText)" }
}
extension RecurrencePair: Replayable where T: ReplayScalar {
    var replayText: String { "x\(alpha.hexText) x\(beta.hexText)" }
}
extension Rule: Replayable where T: ReplayScalar {
    var replayText: String {
        "a" + nodes.map(\.hexText).joined(separator: ",") + " a"
            + weights.map(\.hexText).joined(separator: ",")
    }
}
extension MonicPairs: Replayable where T: ReplayScalar {
    var replayText: String {
        "a" + alpha.map(\.hexText).joined(separator: ",") + " a"
            + beta.map(\.hexText).joined(separator: ",")
    }
}

struct ReplayFault: Error { let text: String }

enum ReplayArg {
    case int(Int)
    case real(Double)
    case real32(Float)
    case array([Double])
    case array32([Float])
    case family(Family)
}

/// The arguments of one replay row.
struct ReplayArgs {
    let items: [ReplayArg]

    func int(_ i: Int) throws -> Int {
        if case .int(let v) = items[i] { return v }
        throw ReplayFault(text: "argument \(i) is not a whole number")
    }
    func d(_ i: Int) throws -> Double {
        if case .real(let v) = items[i] { return v }
        throw ReplayFault(text: "argument \(i) is not a double")
    }
    func f(_ i: Int) throws -> Float {
        if case .real32(let v) = items[i] { return v }
        throw ReplayFault(text: "argument \(i) is not a float")
    }
    func da(_ i: Int) throws -> [Double] {
        if case .array(let v) = items[i] { return v }
        throw ReplayFault(text: "argument \(i) is not a list of doubles")
    }
    func fa(_ i: Int) throws -> [Float] {
        if case .array32(let v) = items[i] { return v }
        throw ReplayFault(text: "argument \(i) is not a list of floats")
    }
    func family(_ i: Int) throws -> Family {
        if case .family(let v) = items[i] { return v }
        throw ReplayFault(text: "argument \(i) is not a family")
    }

    private static func double(_ hex: Substring) throws -> Double {
        if hex == "nan" { return .nan }
        guard let bits = UInt64(hex, radix: 16) else { throw ReplayFault(text: "bad hex \(hex)") }
        return Double(bitPattern: bits)
    }
    private static func float(_ hex: Substring) throws -> Float {
        if hex == "nan" { return .nan }
        guard let bits = UInt32(hex, radix: 16) else { throw ReplayFault(text: "bad hex \(hex)") }
        return Float(bitPattern: bits)
    }
    private static func family(_ name: Substring) throws -> Family {
        let key = name.replacingOccurrences(of: "_", with: "").lowercased()
        for f in Family.allCases where "\(f)".lowercased() == key { return f }
        throw ReplayFault(text: "unknown family \(name)")
    }

    /// Read the tokens of a row.
    init(text: String, single: Bool) throws {
        var out: [ReplayArg] = []
        for token in text.split(separator: " ") {
            let body = token.dropFirst()
            switch token.first {
            case "i":
                guard let v = Int(body) else { throw ReplayFault(text: "bad whole number") }
                out.append(.int(v))
            case "x":
                out.append(single ? .real32(try Self.float(body)) : .real(try Self.double(body)))
            case "a":
                let parts = body.split(separator: ",", omittingEmptySubsequences: true)
                out.append(
                    single
                        ? .array32(try parts.map(Self.float)) : .array(try parts.map(Self.double)))
            default:
                let parts = body.split(separator: ":", omittingEmptySubsequences: false)
                out.append(.family(try Self.family(parts[0])))
                for k in 1...2 {
                    let h: Substring? = k < parts.count ? parts[k] : nil
                    if single {
                        out.append(.real32(try h.map(Self.float) ?? 0))
                    } else {
                        out.append(.real(try h.map(Self.double) ?? 0))
                    }
                }
            }
        }
        items = out
    }
}

extension Int: Replayable { var replayText: String { "i\(self)" } }
extension ZernikeIndex: Replayable { var replayText: String { "i\(n) i\(m)" } }
