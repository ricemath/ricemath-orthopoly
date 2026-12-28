import RiceMathOrthopoly

do {
    let value = try legendreP(3, 0.5)
    print("P3(0.5) = \(value)")
    let pair = try chebyshevTWithDerivative(4, 0.5)
    print("T4(0.5) = \(pair.value), slope \(pair.derivative)")
    let rule = try gaussLegendre(3)
    let integral = zip(rule.nodes, rule.weights).reduce(0.0) { $0 + $1.1 * $1.0 * $1.0 }
    print("integral of x^2 from -1 to 1 = \(integral)")
    let m = try legendrePU(3, Measured(0.5, stdDev: 0.01))
    print("P3 = \(m.value) +- \(m.stdDev), note: \(m.note.text)")
    _ = try legendreP(3, Double.nan)
} catch let error as OrthopolyError {
    print("error kind: \(error.kind), name: \(error.name)")
}
