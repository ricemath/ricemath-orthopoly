// DO NOT EDIT. Written by tools/gen_swift.py from the C headers.

import CRiceMathOrthopoly

public func legendreP(_ n: Int, _ x: Double) throws -> Double {
    let n_ = try size(n, "n")
    var out: Double = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_legendre_p(n_, x, &out, &detail)
    try check(status, detail)
    return out
}

public func legendreP(_ n: Int, _ x: Float) throws -> Float {
    let n_ = try size(n, "n")
    var out: Float = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_legendre_p_f32(n_, x, &out, &detail)
    try check(status, detail)
    return out
}

public func legendrePWithDerivative(_ n: Int, _ x: Double) throws -> Derivative<Double> {
    let n_ = try size(n, "n")
    var value: Double = 0
    var derivative: Double = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_legendre_p_with_derivative(n_, x, &value, &derivative, &detail)
    try check(status, detail)
    return Derivative(value: value, derivative: derivative)
}

public func legendrePWithDerivative(_ n: Int, _ x: Float) throws -> Derivative<Float> {
    let n_ = try size(n, "n")
    var value: Float = 0
    var derivative: Float = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_legendre_p_with_derivative_f32(n_, x, &value, &derivative, &detail)
    try check(status, detail)
    return Derivative(value: value, derivative: derivative)
}

public func legendrePAll(_ x: Double, count: Int) throws -> [Double] {
    let count_ = try size(count, "count")
    var out = [Double](repeating: 0, count: count_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_legendre_p_all(x, &out, count_, &detail)
    try check(status, detail)
    return out
}

public func legendrePAll(_ x: Float, count: Int) throws -> [Float] {
    let count_ = try size(count, "count")
    var out = [Float](repeating: 0, count: count_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_legendre_p_all_f32(x, &out, count_, &detail)
    try check(status, detail)
    return out
}

public func chebyshevT(_ n: Int, _ x: Double) throws -> Double {
    let n_ = try size(n, "n")
    var out: Double = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_chebyshev_t(n_, x, &out, &detail)
    try check(status, detail)
    return out
}

public func chebyshevT(_ n: Int, _ x: Float) throws -> Float {
    let n_ = try size(n, "n")
    var out: Float = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_chebyshev_t_f32(n_, x, &out, &detail)
    try check(status, detail)
    return out
}

public func chebyshevTWithDerivative(_ n: Int, _ x: Double) throws -> Derivative<Double> {
    let n_ = try size(n, "n")
    var value: Double = 0
    var derivative: Double = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_chebyshev_t_with_derivative(n_, x, &value, &derivative, &detail)
    try check(status, detail)
    return Derivative(value: value, derivative: derivative)
}

public func chebyshevTWithDerivative(_ n: Int, _ x: Float) throws -> Derivative<Float> {
    let n_ = try size(n, "n")
    var value: Float = 0
    var derivative: Float = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_chebyshev_t_with_derivative_f32(n_, x, &value, &derivative, &detail)
    try check(status, detail)
    return Derivative(value: value, derivative: derivative)
}

public func chebyshevTAll(_ x: Double, count: Int) throws -> [Double] {
    let count_ = try size(count, "count")
    var out = [Double](repeating: 0, count: count_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_chebyshev_t_all(x, &out, count_, &detail)
    try check(status, detail)
    return out
}

public func chebyshevTAll(_ x: Float, count: Int) throws -> [Float] {
    let count_ = try size(count, "count")
    var out = [Float](repeating: 0, count: count_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_chebyshev_t_all_f32(x, &out, count_, &detail)
    try check(status, detail)
    return out
}

public func chebyshevU(_ n: Int, _ x: Double) throws -> Double {
    let n_ = try size(n, "n")
    var out: Double = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_chebyshev_u(n_, x, &out, &detail)
    try check(status, detail)
    return out
}

public func chebyshevU(_ n: Int, _ x: Float) throws -> Float {
    let n_ = try size(n, "n")
    var out: Float = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_chebyshev_u_f32(n_, x, &out, &detail)
    try check(status, detail)
    return out
}

public func chebyshevUWithDerivative(_ n: Int, _ x: Double) throws -> Derivative<Double> {
    let n_ = try size(n, "n")
    var value: Double = 0
    var derivative: Double = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_chebyshev_u_with_derivative(n_, x, &value, &derivative, &detail)
    try check(status, detail)
    return Derivative(value: value, derivative: derivative)
}

public func chebyshevUWithDerivative(_ n: Int, _ x: Float) throws -> Derivative<Float> {
    let n_ = try size(n, "n")
    var value: Float = 0
    var derivative: Float = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_chebyshev_u_with_derivative_f32(n_, x, &value, &derivative, &detail)
    try check(status, detail)
    return Derivative(value: value, derivative: derivative)
}

public func chebyshevUAll(_ x: Double, count: Int) throws -> [Double] {
    let count_ = try size(count, "count")
    var out = [Double](repeating: 0, count: count_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_chebyshev_u_all(x, &out, count_, &detail)
    try check(status, detail)
    return out
}

public func chebyshevUAll(_ x: Float, count: Int) throws -> [Float] {
    let count_ = try size(count, "count")
    var out = [Float](repeating: 0, count: count_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_chebyshev_u_all_f32(x, &out, count_, &detail)
    try check(status, detail)
    return out
}

public func hermiteH(_ n: Int, _ x: Double) throws -> Double {
    let n_ = try size(n, "n")
    var out: Double = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_hermite_h(n_, x, &out, &detail)
    try check(status, detail)
    return out
}

public func hermiteH(_ n: Int, _ x: Float) throws -> Float {
    let n_ = try size(n, "n")
    var out: Float = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_hermite_h_f32(n_, x, &out, &detail)
    try check(status, detail)
    return out
}

public func hermiteHWithDerivative(_ n: Int, _ x: Double) throws -> Derivative<Double> {
    let n_ = try size(n, "n")
    var value: Double = 0
    var derivative: Double = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_hermite_h_with_derivative(n_, x, &value, &derivative, &detail)
    try check(status, detail)
    return Derivative(value: value, derivative: derivative)
}

public func hermiteHWithDerivative(_ n: Int, _ x: Float) throws -> Derivative<Float> {
    let n_ = try size(n, "n")
    var value: Float = 0
    var derivative: Float = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_hermite_h_with_derivative_f32(n_, x, &value, &derivative, &detail)
    try check(status, detail)
    return Derivative(value: value, derivative: derivative)
}

public func hermiteHAll(_ x: Double, count: Int) throws -> [Double] {
    let count_ = try size(count, "count")
    var out = [Double](repeating: 0, count: count_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_hermite_h_all(x, &out, count_, &detail)
    try check(status, detail)
    return out
}

public func hermiteHAll(_ x: Float, count: Int) throws -> [Float] {
    let count_ = try size(count, "count")
    var out = [Float](repeating: 0, count: count_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_hermite_h_all_f32(x, &out, count_, &detail)
    try check(status, detail)
    return out
}

public func hermiteHe(_ n: Int, _ x: Double) throws -> Double {
    let n_ = try size(n, "n")
    var out: Double = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_hermite_he(n_, x, &out, &detail)
    try check(status, detail)
    return out
}

public func hermiteHe(_ n: Int, _ x: Float) throws -> Float {
    let n_ = try size(n, "n")
    var out: Float = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_hermite_he_f32(n_, x, &out, &detail)
    try check(status, detail)
    return out
}

public func hermiteHeWithDerivative(_ n: Int, _ x: Double) throws -> Derivative<Double> {
    let n_ = try size(n, "n")
    var value: Double = 0
    var derivative: Double = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_hermite_he_with_derivative(n_, x, &value, &derivative, &detail)
    try check(status, detail)
    return Derivative(value: value, derivative: derivative)
}

public func hermiteHeWithDerivative(_ n: Int, _ x: Float) throws -> Derivative<Float> {
    let n_ = try size(n, "n")
    var value: Float = 0
    var derivative: Float = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_hermite_he_with_derivative_f32(n_, x, &value, &derivative, &detail)
    try check(status, detail)
    return Derivative(value: value, derivative: derivative)
}

public func hermiteHeAll(_ x: Double, count: Int) throws -> [Double] {
    let count_ = try size(count, "count")
    var out = [Double](repeating: 0, count: count_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_hermite_he_all(x, &out, count_, &detail)
    try check(status, detail)
    return out
}

public func hermiteHeAll(_ x: Float, count: Int) throws -> [Float] {
    let count_ = try size(count, "count")
    var out = [Float](repeating: 0, count: count_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_hermite_he_all_f32(x, &out, count_, &detail)
    try check(status, detail)
    return out
}

public func laguerreL(_ n: Int, _ x: Double) throws -> Double {
    let n_ = try size(n, "n")
    var out: Double = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_laguerre_l(n_, x, &out, &detail)
    try check(status, detail)
    return out
}

public func laguerreL(_ n: Int, _ x: Float) throws -> Float {
    let n_ = try size(n, "n")
    var out: Float = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_laguerre_l_f32(n_, x, &out, &detail)
    try check(status, detail)
    return out
}

public func laguerreLWithDerivative(_ n: Int, _ x: Double) throws -> Derivative<Double> {
    let n_ = try size(n, "n")
    var value: Double = 0
    var derivative: Double = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_laguerre_l_with_derivative(n_, x, &value, &derivative, &detail)
    try check(status, detail)
    return Derivative(value: value, derivative: derivative)
}

public func laguerreLWithDerivative(_ n: Int, _ x: Float) throws -> Derivative<Float> {
    let n_ = try size(n, "n")
    var value: Float = 0
    var derivative: Float = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_laguerre_l_with_derivative_f32(n_, x, &value, &derivative, &detail)
    try check(status, detail)
    return Derivative(value: value, derivative: derivative)
}

public func laguerreLAll(_ x: Double, count: Int) throws -> [Double] {
    let count_ = try size(count, "count")
    var out = [Double](repeating: 0, count: count_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_laguerre_l_all(x, &out, count_, &detail)
    try check(status, detail)
    return out
}

public func laguerreLAll(_ x: Float, count: Int) throws -> [Float] {
    let count_ = try size(count, "count")
    var out = [Float](repeating: 0, count: count_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_laguerre_l_all_f32(x, &out, count_, &detail)
    try check(status, detail)
    return out
}

public func genLaguerreL(_ n: Int, _ alpha: Double, _ x: Double) throws -> Double {
    let n_ = try size(n, "n")
    var out: Double = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gen_laguerre_l(n_, alpha, x, &out, &detail)
    try check(status, detail)
    return out
}

public func genLaguerreL(_ n: Int, _ alpha: Float, _ x: Float) throws -> Float {
    let n_ = try size(n, "n")
    var out: Float = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gen_laguerre_l_f32(n_, alpha, x, &out, &detail)
    try check(status, detail)
    return out
}

public func genLaguerreLWithDerivative(_ n: Int, _ alpha: Double, _ x: Double) throws -> Derivative<Double> {
    let n_ = try size(n, "n")
    var value: Double = 0
    var derivative: Double = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gen_laguerre_l_with_derivative(n_, alpha, x, &value, &derivative, &detail)
    try check(status, detail)
    return Derivative(value: value, derivative: derivative)
}

public func genLaguerreLWithDerivative(_ n: Int, _ alpha: Float, _ x: Float) throws -> Derivative<Float> {
    let n_ = try size(n, "n")
    var value: Float = 0
    var derivative: Float = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gen_laguerre_l_with_derivative_f32(n_, alpha, x, &value, &derivative, &detail)
    try check(status, detail)
    return Derivative(value: value, derivative: derivative)
}

public func genLaguerreLAll(_ alpha: Double, _ x: Double, count: Int) throws -> [Double] {
    let count_ = try size(count, "count")
    var out = [Double](repeating: 0, count: count_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gen_laguerre_l_all(alpha, x, &out, count_, &detail)
    try check(status, detail)
    return out
}

public func genLaguerreLAll(_ alpha: Float, _ x: Float, count: Int) throws -> [Float] {
    let count_ = try size(count, "count")
    var out = [Float](repeating: 0, count: count_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gen_laguerre_l_all_f32(alpha, x, &out, count_, &detail)
    try check(status, detail)
    return out
}

public func gegenbauerC(_ n: Int, _ lambda: Double, _ x: Double) throws -> Double {
    let n_ = try size(n, "n")
    var out: Double = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gegenbauer_c(n_, lambda, x, &out, &detail)
    try check(status, detail)
    return out
}

public func gegenbauerC(_ n: Int, _ lambda: Float, _ x: Float) throws -> Float {
    let n_ = try size(n, "n")
    var out: Float = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gegenbauer_c_f32(n_, lambda, x, &out, &detail)
    try check(status, detail)
    return out
}

public func gegenbauerCWithDerivative(_ n: Int, _ lambda: Double, _ x: Double) throws -> Derivative<Double> {
    let n_ = try size(n, "n")
    var value: Double = 0
    var derivative: Double = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gegenbauer_c_with_derivative(n_, lambda, x, &value, &derivative, &detail)
    try check(status, detail)
    return Derivative(value: value, derivative: derivative)
}

public func gegenbauerCWithDerivative(_ n: Int, _ lambda: Float, _ x: Float) throws -> Derivative<Float> {
    let n_ = try size(n, "n")
    var value: Float = 0
    var derivative: Float = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gegenbauer_c_with_derivative_f32(n_, lambda, x, &value, &derivative, &detail)
    try check(status, detail)
    return Derivative(value: value, derivative: derivative)
}

public func gegenbauerCAll(_ lambda: Double, _ x: Double, count: Int) throws -> [Double] {
    let count_ = try size(count, "count")
    var out = [Double](repeating: 0, count: count_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gegenbauer_c_all(lambda, x, &out, count_, &detail)
    try check(status, detail)
    return out
}

public func gegenbauerCAll(_ lambda: Float, _ x: Float, count: Int) throws -> [Float] {
    let count_ = try size(count, "count")
    var out = [Float](repeating: 0, count: count_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gegenbauer_c_all_f32(lambda, x, &out, count_, &detail)
    try check(status, detail)
    return out
}

public func jacobiP(_ n: Int, _ alpha: Double, _ beta: Double, _ x: Double) throws -> Double {
    let n_ = try size(n, "n")
    var out: Double = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_jacobi_p(n_, alpha, beta, x, &out, &detail)
    try check(status, detail)
    return out
}

public func jacobiP(_ n: Int, _ alpha: Float, _ beta: Float, _ x: Float) throws -> Float {
    let n_ = try size(n, "n")
    var out: Float = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_jacobi_p_f32(n_, alpha, beta, x, &out, &detail)
    try check(status, detail)
    return out
}

public func jacobiPWithDerivative(_ n: Int, _ alpha: Double, _ beta: Double, _ x: Double) throws -> Derivative<Double> {
    let n_ = try size(n, "n")
    var value: Double = 0
    var derivative: Double = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_jacobi_p_with_derivative(n_, alpha, beta, x, &value, &derivative, &detail)
    try check(status, detail)
    return Derivative(value: value, derivative: derivative)
}

public func jacobiPWithDerivative(_ n: Int, _ alpha: Float, _ beta: Float, _ x: Float) throws -> Derivative<Float> {
    let n_ = try size(n, "n")
    var value: Float = 0
    var derivative: Float = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_jacobi_p_with_derivative_f32(n_, alpha, beta, x, &value, &derivative, &detail)
    try check(status, detail)
    return Derivative(value: value, derivative: derivative)
}

public func jacobiPAll(_ alpha: Double, _ beta: Double, _ x: Double, count: Int) throws -> [Double] {
    let count_ = try size(count, "count")
    var out = [Double](repeating: 0, count: count_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_jacobi_p_all(alpha, beta, x, &out, count_, &detail)
    try check(status, detail)
    return out
}

public func jacobiPAll(_ alpha: Float, _ beta: Float, _ x: Float, count: Int) throws -> [Float] {
    let count_ = try size(count, "count")
    var out = [Float](repeating: 0, count: count_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_jacobi_p_all_f32(alpha, beta, x, &out, count_, &detail)
    try check(status, detail)
    return out
}

public func familyCheck(_ family: Family, _ a: Double, _ b: Double) throws -> Void {
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_family_check(family.rawValue, a, b, &detail)
    try check(status, detail)
}

public func familyCheck(_ family: Family, _ a: Float, _ b: Float) throws -> Void {
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_family_check_f32(family.rawValue, a, b, &detail)
    try check(status, detail)
}

public func familySupport(_ family: Family, _ a: Double, _ b: Double) throws -> Support<Double> {
    var lo: Double = 0
    var hi: Double = 0
    let status = rm_orthopoly_family_support(family.rawValue, a, b, &lo, &hi)
    try checkStatus(status)
    return Support(lo: lo, hi: hi)
}

public func familySupport(_ family: Family, _ a: Float, _ b: Float) throws -> Support<Float> {
    var lo: Float = 0
    var hi: Float = 0
    let status = rm_orthopoly_family_support_f32(family.rawValue, a, b, &lo, &hi)
    try checkStatus(status)
    return Support(lo: lo, hi: hi)
}

public func familyIsSymmetric(_ family: Family, _ a: Double, _ b: Double) throws -> Bool {
    var out: Int32 = 0
    let status = rm_orthopoly_family_is_symmetric(family.rawValue, a, b, &out)
    try checkStatus(status)
    return out != 0
}

public func familyIsSymmetric(_ family: Family, _ a: Float, _ b: Float) throws -> Bool {
    var out: Int32 = 0
    let status = rm_orthopoly_family_is_symmetric_f32(family.rawValue, a, b, &out)
    try checkStatus(status)
    return out != 0
}

public func recurrenceCoefficients(_ family: Family, _ a: Double, _ b: Double, _ k: Int) throws -> RecurrencePair<Double> {
    let k_ = try size(k, "k")
    var alpha: Double = 0
    var beta: Double = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_recurrence_coefficients(family.rawValue, a, b, k_, &alpha, &beta, &detail)
    try check(status, detail)
    return RecurrencePair(alpha: alpha, beta: beta)
}

public func recurrenceCoefficients(_ family: Family, _ a: Float, _ b: Float, _ k: Int) throws -> RecurrencePair<Float> {
    let k_ = try size(k, "k")
    var alpha: Float = 0
    var beta: Float = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_recurrence_coefficients_f32(family.rawValue, a, b, k_, &alpha, &beta, &detail)
    try check(status, detail)
    return RecurrencePair(alpha: alpha, beta: beta)
}

public func recurrenceTable(_ family: Family, _ a: Double, _ b: Double, count: Int) throws -> MonicPairs<Double> {
    let count_ = try size(count, "count")
    var alpha = [Double](repeating: 0, count: count_)
    var beta = [Double](repeating: 0, count: count_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_recurrence_table(family.rawValue, a, b, &alpha, &beta, count_, &detail)
    try check(status, detail)
    return MonicPairs(alpha: alpha, beta: beta)
}

public func recurrenceTable(_ family: Family, _ a: Float, _ b: Float, count: Int) throws -> MonicPairs<Float> {
    let count_ = try size(count, "count")
    var alpha = [Float](repeating: 0, count: count_)
    var beta = [Float](repeating: 0, count: count_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_recurrence_table_f32(family.rawValue, a, b, &alpha, &beta, count_, &detail)
    try check(status, detail)
    return MonicPairs(alpha: alpha, beta: beta)
}

public func chebyshevSeries(_ coeffs: [Double], _ x: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_chebyshev_series(coeffs, coeffs.count, x, &out, &detail)
    try check(status, detail)
    return out
}

public func chebyshevSeries(_ coeffs: [Float], _ x: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_chebyshev_series_f32(coeffs, coeffs.count, x, &out, &detail)
    try check(status, detail)
    return out
}

public func legendreSeries(_ coeffs: [Double], _ x: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_legendre_series(coeffs, coeffs.count, x, &out, &detail)
    try check(status, detail)
    return out
}

public func legendreSeries(_ coeffs: [Float], _ x: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_legendre_series_f32(coeffs, coeffs.count, x, &out, &detail)
    try check(status, detail)
    return out
}

public func gaussLegendre(_ n: Int) throws -> Rule<Double> {
    let n_ = try size(n, "n")
    var nodes = [Double](repeating: 0, count: n_)
    var weights = [Double](repeating: 0, count: n_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gauss_legendre(&nodes, &weights, n_, &detail)
    try check(status, detail)
    return Rule(nodes: nodes, weights: weights)
}

public func gaussLegendreF32(_ n: Int) throws -> Rule<Float> {
    let n_ = try size(n, "n")
    var nodes = [Float](repeating: 0, count: n_)
    var weights = [Float](repeating: 0, count: n_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gauss_legendre_f32(&nodes, &weights, n_, &detail)
    try check(status, detail)
    return Rule(nodes: nodes, weights: weights)
}

public func gaussChebyshevT(_ n: Int) throws -> Rule<Double> {
    let n_ = try size(n, "n")
    var nodes = [Double](repeating: 0, count: n_)
    var weights = [Double](repeating: 0, count: n_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gauss_chebyshev_t(&nodes, &weights, n_, &detail)
    try check(status, detail)
    return Rule(nodes: nodes, weights: weights)
}

public func gaussChebyshevTF32(_ n: Int) throws -> Rule<Float> {
    let n_ = try size(n, "n")
    var nodes = [Float](repeating: 0, count: n_)
    var weights = [Float](repeating: 0, count: n_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gauss_chebyshev_t_f32(&nodes, &weights, n_, &detail)
    try check(status, detail)
    return Rule(nodes: nodes, weights: weights)
}

public func gaussChebyshevU(_ n: Int) throws -> Rule<Double> {
    let n_ = try size(n, "n")
    var nodes = [Double](repeating: 0, count: n_)
    var weights = [Double](repeating: 0, count: n_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gauss_chebyshev_u(&nodes, &weights, n_, &detail)
    try check(status, detail)
    return Rule(nodes: nodes, weights: weights)
}

public func gaussChebyshevUF32(_ n: Int) throws -> Rule<Float> {
    let n_ = try size(n, "n")
    var nodes = [Float](repeating: 0, count: n_)
    var weights = [Float](repeating: 0, count: n_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gauss_chebyshev_u_f32(&nodes, &weights, n_, &detail)
    try check(status, detail)
    return Rule(nodes: nodes, weights: weights)
}

public func gaussLobattoLegendre(_ n: Int) throws -> Rule<Double> {
    let n_ = try size(n, "n")
    var nodes = [Double](repeating: 0, count: n_)
    var weights = [Double](repeating: 0, count: n_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gauss_lobatto_legendre(&nodes, &weights, n_, &detail)
    try check(status, detail)
    return Rule(nodes: nodes, weights: weights)
}

public func gaussLobattoLegendreF32(_ n: Int) throws -> Rule<Float> {
    let n_ = try size(n, "n")
    var nodes = [Float](repeating: 0, count: n_)
    var weights = [Float](repeating: 0, count: n_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gauss_lobatto_legendre_f32(&nodes, &weights, n_, &detail)
    try check(status, detail)
    return Rule(nodes: nodes, weights: weights)
}

public func gaussRadauLegendre(_ n: Int) throws -> Rule<Double> {
    let n_ = try size(n, "n")
    var nodes = [Double](repeating: 0, count: n_)
    var weights = [Double](repeating: 0, count: n_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gauss_radau_legendre(&nodes, &weights, n_, &detail)
    try check(status, detail)
    return Rule(nodes: nodes, weights: weights)
}

public func gaussRadauLegendreF32(_ n: Int) throws -> Rule<Float> {
    let n_ = try size(n, "n")
    var nodes = [Float](repeating: 0, count: n_)
    var weights = [Float](repeating: 0, count: n_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gauss_radau_legendre_f32(&nodes, &weights, n_, &detail)
    try check(status, detail)
    return Rule(nodes: nodes, weights: weights)
}

public func gaussHermite(_ n: Int) throws -> Rule<Double> {
    let n_ = try size(n, "n")
    var nodes = [Double](repeating: 0, count: n_)
    var weights = [Double](repeating: 0, count: n_)
    var work = [Double](repeating: 0, count: n_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gauss_hermite(&nodes, &weights, &work, n_, &detail)
    try check(status, detail)
    return Rule(nodes: nodes, weights: weights)
}

public func gaussHermiteF32(_ n: Int) throws -> Rule<Float> {
    let n_ = try size(n, "n")
    var nodes = [Float](repeating: 0, count: n_)
    var weights = [Float](repeating: 0, count: n_)
    var work = [Float](repeating: 0, count: n_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gauss_hermite_f32(&nodes, &weights, &work, n_, &detail)
    try check(status, detail)
    return Rule(nodes: nodes, weights: weights)
}

public func gaussHermiteE(_ n: Int) throws -> Rule<Double> {
    let n_ = try size(n, "n")
    var nodes = [Double](repeating: 0, count: n_)
    var weights = [Double](repeating: 0, count: n_)
    var work = [Double](repeating: 0, count: n_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gauss_hermite_e(&nodes, &weights, &work, n_, &detail)
    try check(status, detail)
    return Rule(nodes: nodes, weights: weights)
}

public func gaussHermiteEF32(_ n: Int) throws -> Rule<Float> {
    let n_ = try size(n, "n")
    var nodes = [Float](repeating: 0, count: n_)
    var weights = [Float](repeating: 0, count: n_)
    var work = [Float](repeating: 0, count: n_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gauss_hermite_e_f32(&nodes, &weights, &work, n_, &detail)
    try check(status, detail)
    return Rule(nodes: nodes, weights: weights)
}

public func gaussLaguerre(_ n: Int) throws -> Rule<Double> {
    let n_ = try size(n, "n")
    var nodes = [Double](repeating: 0, count: n_)
    var weights = [Double](repeating: 0, count: n_)
    var work = [Double](repeating: 0, count: n_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gauss_laguerre(&nodes, &weights, &work, n_, &detail)
    try check(status, detail)
    return Rule(nodes: nodes, weights: weights)
}

public func gaussLaguerreF32(_ n: Int) throws -> Rule<Float> {
    let n_ = try size(n, "n")
    var nodes = [Float](repeating: 0, count: n_)
    var weights = [Float](repeating: 0, count: n_)
    var work = [Float](repeating: 0, count: n_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gauss_laguerre_f32(&nodes, &weights, &work, n_, &detail)
    try check(status, detail)
    return Rule(nodes: nodes, weights: weights)
}

public func gaussGenLaguerre(_ alpha: Double, _ n: Int) throws -> Rule<Double> {
    let n_ = try size(n, "n")
    var nodes = [Double](repeating: 0, count: n_)
    var weights = [Double](repeating: 0, count: n_)
    var work = [Double](repeating: 0, count: n_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gauss_gen_laguerre(alpha, &nodes, &weights, &work, n_, &detail)
    try check(status, detail)
    return Rule(nodes: nodes, weights: weights)
}

public func gaussGenLaguerre(_ alpha: Float, _ n: Int) throws -> Rule<Float> {
    let n_ = try size(n, "n")
    var nodes = [Float](repeating: 0, count: n_)
    var weights = [Float](repeating: 0, count: n_)
    var work = [Float](repeating: 0, count: n_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gauss_gen_laguerre_f32(alpha, &nodes, &weights, &work, n_, &detail)
    try check(status, detail)
    return Rule(nodes: nodes, weights: weights)
}

public func gaussGegenbauer(_ lambda: Double, _ n: Int) throws -> Rule<Double> {
    let n_ = try size(n, "n")
    var nodes = [Double](repeating: 0, count: n_)
    var weights = [Double](repeating: 0, count: n_)
    var work = [Double](repeating: 0, count: n_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gauss_gegenbauer(lambda, &nodes, &weights, &work, n_, &detail)
    try check(status, detail)
    return Rule(nodes: nodes, weights: weights)
}

public func gaussGegenbauer(_ lambda: Float, _ n: Int) throws -> Rule<Float> {
    let n_ = try size(n, "n")
    var nodes = [Float](repeating: 0, count: n_)
    var weights = [Float](repeating: 0, count: n_)
    var work = [Float](repeating: 0, count: n_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gauss_gegenbauer_f32(lambda, &nodes, &weights, &work, n_, &detail)
    try check(status, detail)
    return Rule(nodes: nodes, weights: weights)
}

public func gaussJacobi(_ alpha: Double, _ beta: Double, _ n: Int) throws -> Rule<Double> {
    let n_ = try size(n, "n")
    var nodes = [Double](repeating: 0, count: n_)
    var weights = [Double](repeating: 0, count: n_)
    var work = [Double](repeating: 0, count: n_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gauss_jacobi(alpha, beta, &nodes, &weights, &work, n_, &detail)
    try check(status, detail)
    return Rule(nodes: nodes, weights: weights)
}

public func gaussJacobi(_ alpha: Float, _ beta: Float, _ n: Int) throws -> Rule<Float> {
    let n_ = try size(n, "n")
    var nodes = [Float](repeating: 0, count: n_)
    var weights = [Float](repeating: 0, count: n_)
    var work = [Float](repeating: 0, count: n_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gauss_jacobi_f32(alpha, beta, &nodes, &weights, &work, n_, &detail)
    try check(status, detail)
    return Rule(nodes: nodes, weights: weights)
}

public func gaussFromRecurrence(_ alpha: [Double], _ beta: [Double]) throws -> Rule<Double> {
    try sameLength(beta.count, alpha.count, "beta")
    var nodes = [Double](repeating: 0, count: alpha.count)
    var weights = [Double](repeating: 0, count: alpha.count)
    var work = [Double](repeating: 0, count: alpha.count)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gauss_from_recurrence(alpha, beta, &nodes, &weights, &work, alpha.count, &detail)
    try check(status, detail)
    return Rule(nodes: nodes, weights: weights)
}

public func gaussFromRecurrence(_ alpha: [Float], _ beta: [Float]) throws -> Rule<Float> {
    try sameLength(beta.count, alpha.count, "beta")
    var nodes = [Float](repeating: 0, count: alpha.count)
    var weights = [Float](repeating: 0, count: alpha.count)
    var work = [Float](repeating: 0, count: alpha.count)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gauss_from_recurrence_f32(alpha, beta, &nodes, &weights, &work, alpha.count, &detail)
    try check(status, detail)
    return Rule(nodes: nodes, weights: weights)
}

public func stieltjes(_ nodes: [Double], _ weights: [Double], _ m: Int) throws -> MonicPairs<Double> {
    try sameLength(weights.count, nodes.count, "weights")
    let m_ = try size(m, "m")
    var alpha = [Double](repeating: 0, count: m_)
    var beta = [Double](repeating: 0, count: m_)
    var work = [Double](repeating: 0, count: 2 * nodes.count)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_stieltjes(nodes, weights, nodes.count, &alpha, &beta, m_, &work, &detail)
    try check(status, detail)
    return MonicPairs(alpha: alpha, beta: beta)
}

public func stieltjes(_ nodes: [Float], _ weights: [Float], _ m: Int) throws -> MonicPairs<Float> {
    try sameLength(weights.count, nodes.count, "weights")
    let m_ = try size(m, "m")
    var alpha = [Float](repeating: 0, count: m_)
    var beta = [Float](repeating: 0, count: m_)
    var work = [Float](repeating: 0, count: 2 * nodes.count)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_stieltjes_f32(nodes, weights, nodes.count, &alpha, &beta, m_, &work, &detail)
    try check(status, detail)
    return MonicPairs(alpha: alpha, beta: beta)
}

public func lanczos(_ nodes: [Double], _ weights: [Double], _ m: Int) throws -> MonicPairs<Double> {
    try sameLength(weights.count, nodes.count, "weights")
    let m_ = try size(m, "m")
    var alpha = [Double](repeating: 0, count: m_)
    var beta = [Double](repeating: 0, count: m_)
    var work = [Double](repeating: 0, count: 2 * nodes.count)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_lanczos(nodes, weights, nodes.count, &alpha, &beta, m_, &work, &detail)
    try check(status, detail)
    return MonicPairs(alpha: alpha, beta: beta)
}

public func lanczos(_ nodes: [Float], _ weights: [Float], _ m: Int) throws -> MonicPairs<Float> {
    try sameLength(weights.count, nodes.count, "weights")
    let m_ = try size(m, "m")
    var alpha = [Float](repeating: 0, count: m_)
    var beta = [Float](repeating: 0, count: m_)
    var work = [Float](repeating: 0, count: 2 * nodes.count)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_lanczos_f32(nodes, weights, nodes.count, &alpha, &beta, m_, &work, &detail)
    try check(status, detail)
    return MonicPairs(alpha: alpha, beta: beta)
}

public func assocLegendreP(_ l: Int, _ m: Int, _ x: Double, _ phase: Phase) throws -> Double {
    let l_ = try size(l, "l")
    let m_ = try size(m, "m")
    var out: Double = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_assoc_legendre_p(l_, m_, x, phase.rawValue, &out, &detail)
    try check(status, detail)
    return out
}

public func assocLegendreP(_ l: Int, _ m: Int, _ x: Float, _ phase: Phase) throws -> Float {
    let l_ = try size(l, "l")
    let m_ = try size(m, "m")
    var out: Float = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_assoc_legendre_p_f32(l_, m_, x, phase.rawValue, &out, &detail)
    try check(status, detail)
    return out
}

public func assocLegendrePWithDtheta(_ l: Int, _ m: Int, _ theta: Double, _ phase: Phase) throws -> ThetaDerivative<Double> {
    let l_ = try size(l, "l")
    let m_ = try size(m, "m")
    var value: Double = 0
    var dtheta: Double = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_assoc_legendre_p_with_dtheta(l_, m_, theta, phase.rawValue, &value, &dtheta, &detail)
    try check(status, detail)
    return ThetaDerivative(value: value, dtheta: dtheta)
}

public func assocLegendrePWithDtheta(_ l: Int, _ m: Int, _ theta: Float, _ phase: Phase) throws -> ThetaDerivative<Float> {
    let l_ = try size(l, "l")
    let m_ = try size(m, "m")
    var value: Float = 0
    var dtheta: Float = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_assoc_legendre_p_with_dtheta_f32(l_, m_, theta, phase.rawValue, &value, &dtheta, &detail)
    try check(status, detail)
    return ThetaDerivative(value: value, dtheta: dtheta)
}

public func assocLegendrePAll(_ lmax: Int, _ x: Double, _ phase: Phase, count: Int) throws -> [Double] {
    let lmax_ = try size(lmax, "lmax")
    let count_ = try size(count, "count")
    var out = [Double](repeating: 0, count: count_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_assoc_legendre_p_all(lmax_, x, phase.rawValue, &out, count_, &detail)
    try check(status, detail)
    return out
}

public func assocLegendrePAll(_ lmax: Int, _ x: Float, _ phase: Phase, count: Int) throws -> [Float] {
    let lmax_ = try size(lmax, "lmax")
    let count_ = try size(count, "count")
    var out = [Float](repeating: 0, count: count_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_assoc_legendre_p_all_f32(lmax_, x, phase.rawValue, &out, count_, &detail)
    try check(status, detail)
    return out
}

public func assocLegendrePOrthonormal(_ l: Int, _ m: Int, _ x: Double, _ phase: Phase) throws -> Double {
    let l_ = try size(l, "l")
    let m_ = try size(m, "m")
    var out: Double = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_assoc_legendre_p_orthonormal(l_, m_, x, phase.rawValue, &out, &detail)
    try check(status, detail)
    return out
}

public func assocLegendrePOrthonormal(_ l: Int, _ m: Int, _ x: Float, _ phase: Phase) throws -> Float {
    let l_ = try size(l, "l")
    let m_ = try size(m, "m")
    var out: Float = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_assoc_legendre_p_orthonormal_f32(l_, m_, x, phase.rawValue, &out, &detail)
    try check(status, detail)
    return out
}

public func assocLegendrePOrthonormalWithDtheta(_ l: Int, _ m: Int, _ theta: Double, _ phase: Phase) throws -> ThetaDerivative<Double> {
    let l_ = try size(l, "l")
    let m_ = try size(m, "m")
    var value: Double = 0
    var dtheta: Double = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta(l_, m_, theta, phase.rawValue, &value, &dtheta, &detail)
    try check(status, detail)
    return ThetaDerivative(value: value, dtheta: dtheta)
}

public func assocLegendrePOrthonormalWithDtheta(_ l: Int, _ m: Int, _ theta: Float, _ phase: Phase) throws -> ThetaDerivative<Float> {
    let l_ = try size(l, "l")
    let m_ = try size(m, "m")
    var value: Float = 0
    var dtheta: Float = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta_f32(l_, m_, theta, phase.rawValue, &value, &dtheta, &detail)
    try check(status, detail)
    return ThetaDerivative(value: value, dtheta: dtheta)
}

public func assocLegendrePOrthonormalAll(_ lmax: Int, _ x: Double, _ phase: Phase, count: Int) throws -> [Double] {
    let lmax_ = try size(lmax, "lmax")
    let count_ = try size(count, "count")
    var out = [Double](repeating: 0, count: count_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_assoc_legendre_p_orthonormal_all(lmax_, x, phase.rawValue, &out, count_, &detail)
    try check(status, detail)
    return out
}

public func assocLegendrePOrthonormalAll(_ lmax: Int, _ x: Float, _ phase: Phase, count: Int) throws -> [Float] {
    let lmax_ = try size(lmax, "lmax")
    let count_ = try size(count, "count")
    var out = [Float](repeating: 0, count: count_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_assoc_legendre_p_orthonormal_all_f32(lmax_, x, phase.rawValue, &out, count_, &detail)
    try check(status, detail)
    return out
}

public func assocLegendrePSchmidt(_ l: Int, _ m: Int, _ x: Double, _ phase: Phase) throws -> Double {
    let l_ = try size(l, "l")
    let m_ = try size(m, "m")
    var out: Double = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_assoc_legendre_p_schmidt(l_, m_, x, phase.rawValue, &out, &detail)
    try check(status, detail)
    return out
}

public func assocLegendrePSchmidt(_ l: Int, _ m: Int, _ x: Float, _ phase: Phase) throws -> Float {
    let l_ = try size(l, "l")
    let m_ = try size(m, "m")
    var out: Float = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_assoc_legendre_p_schmidt_f32(l_, m_, x, phase.rawValue, &out, &detail)
    try check(status, detail)
    return out
}

public func assocLegendrePSchmidtWithDtheta(_ l: Int, _ m: Int, _ theta: Double, _ phase: Phase) throws -> ThetaDerivative<Double> {
    let l_ = try size(l, "l")
    let m_ = try size(m, "m")
    var value: Double = 0
    var dtheta: Double = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta(l_, m_, theta, phase.rawValue, &value, &dtheta, &detail)
    try check(status, detail)
    return ThetaDerivative(value: value, dtheta: dtheta)
}

public func assocLegendrePSchmidtWithDtheta(_ l: Int, _ m: Int, _ theta: Float, _ phase: Phase) throws -> ThetaDerivative<Float> {
    let l_ = try size(l, "l")
    let m_ = try size(m, "m")
    var value: Float = 0
    var dtheta: Float = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta_f32(l_, m_, theta, phase.rawValue, &value, &dtheta, &detail)
    try check(status, detail)
    return ThetaDerivative(value: value, dtheta: dtheta)
}

public func assocLegendrePSchmidtAll(_ lmax: Int, _ x: Double, _ phase: Phase, count: Int) throws -> [Double] {
    let lmax_ = try size(lmax, "lmax")
    let count_ = try size(count, "count")
    var out = [Double](repeating: 0, count: count_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_assoc_legendre_p_schmidt_all(lmax_, x, phase.rawValue, &out, count_, &detail)
    try check(status, detail)
    return out
}

public func assocLegendrePSchmidtAll(_ lmax: Int, _ x: Float, _ phase: Phase, count: Int) throws -> [Float] {
    let lmax_ = try size(lmax, "lmax")
    let count_ = try size(count, "count")
    var out = [Float](repeating: 0, count: count_)
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_assoc_legendre_p_schmidt_all_f32(lmax_, x, phase.rawValue, &out, count_, &detail)
    try check(status, detail)
    return out
}

public func complexSphericalHarmonic(_ l: Int, _ m: Int, _ theta: Double, _ phi: Double, _ phase: Phase) throws -> ComplexValue<Double> {
    let l_ = try size(l, "l")
    var re: Double = 0
    var im: Double = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_complex_spherical_harmonic(l_, m, theta, phi, phase.rawValue, &re, &im, &detail)
    try check(status, detail)
    return ComplexValue(re: re, im: im)
}

public func complexSphericalHarmonic(_ l: Int, _ m: Int, _ theta: Float, _ phi: Float, _ phase: Phase) throws -> ComplexValue<Float> {
    let l_ = try size(l, "l")
    var re: Float = 0
    var im: Float = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_complex_spherical_harmonic_f32(l_, m, theta, phi, phase.rawValue, &re, &im, &detail)
    try check(status, detail)
    return ComplexValue(re: re, im: im)
}

public func realSphericalHarmonic(_ l: Int, _ m: Int, _ theta: Double, _ phi: Double, _ phase: Phase) throws -> Double {
    let l_ = try size(l, "l")
    var out: Double = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_real_spherical_harmonic(l_, m, theta, phi, phase.rawValue, &out, &detail)
    try check(status, detail)
    return out
}

public func realSphericalHarmonic(_ l: Int, _ m: Int, _ theta: Float, _ phi: Float, _ phase: Phase) throws -> Float {
    let l_ = try size(l, "l")
    var out: Float = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_real_spherical_harmonic_f32(l_, m, theta, phi, phase.rawValue, &out, &detail)
    try check(status, detail)
    return out
}

public func zernikeRadial(_ n: Int, _ m: Int, _ rho: Double) throws -> Double {
    let n_ = try size(n, "n")
    var out: Double = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_zernike_radial(n_, m, rho, &out, &detail)
    try check(status, detail)
    return out
}

public func zernikeRadial(_ n: Int, _ m: Int, _ rho: Float) throws -> Float {
    let n_ = try size(n, "n")
    var out: Float = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_zernike_radial_f32(n_, m, rho, &out, &detail)
    try check(status, detail)
    return out
}

public func zernikeRadialWithDerivative(_ n: Int, _ m: Int, _ rho: Double) throws -> Derivative<Double> {
    let n_ = try size(n, "n")
    var value: Double = 0
    var derivative: Double = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_zernike_radial_with_derivative(n_, m, rho, &value, &derivative, &detail)
    try check(status, detail)
    return Derivative(value: value, derivative: derivative)
}

public func zernikeRadialWithDerivative(_ n: Int, _ m: Int, _ rho: Float) throws -> Derivative<Float> {
    let n_ = try size(n, "n")
    var value: Float = 0
    var derivative: Float = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_zernike_radial_with_derivative_f32(n_, m, rho, &value, &derivative, &detail)
    try check(status, detail)
    return Derivative(value: value, derivative: derivative)
}

public func zernike(_ n: Int, _ m: Int, _ rho: Double, _ theta: Double, _ norm: ZernikeNorm) throws -> Double {
    let n_ = try size(n, "n")
    var out: Double = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_zernike(n_, m, rho, theta, norm.rawValue, &out, &detail)
    try check(status, detail)
    return out
}

public func zernike(_ n: Int, _ m: Int, _ rho: Float, _ theta: Float, _ norm: ZernikeNorm) throws -> Float {
    let n_ = try size(n, "n")
    var out: Float = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_zernike_f32(n_, m, rho, theta, norm.rawValue, &out, &detail)
    try check(status, detail)
    return out
}

public func zernikeWithGradient(_ n: Int, _ m: Int, _ x: Double, _ y: Double, _ norm: ZernikeNorm) throws -> Gradient<Double> {
    let n_ = try size(n, "n")
    var value: Double = 0
    var dx: Double = 0
    var dy: Double = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_zernike_with_gradient(n_, m, x, y, norm.rawValue, &value, &dx, &dy, &detail)
    try check(status, detail)
    return Gradient(value: value, dx: dx, dy: dy)
}

public func zernikeWithGradient(_ n: Int, _ m: Int, _ x: Float, _ y: Float, _ norm: ZernikeNorm) throws -> Gradient<Float> {
    let n_ = try size(n, "n")
    var value: Float = 0
    var dx: Float = 0
    var dy: Float = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_zernike_with_gradient_f32(n_, m, x, y, norm.rawValue, &value, &dx, &dy, &detail)
    try check(status, detail)
    return Gradient(value: value, dx: dx, dy: dy)
}

public func zernikeWavefront(_ coeffs: [Double], _ order: ZernikeOrder, _ norm: ZernikeNorm, _ rho: Double, _ theta: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_zernike_wavefront(coeffs, coeffs.count, order.rawValue, norm.rawValue, rho, theta, &out, &detail)
    try check(status, detail)
    return out
}

public func zernikeWavefront(_ coeffs: [Float], _ order: ZernikeOrder, _ norm: ZernikeNorm, _ rho: Float, _ theta: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_zernike_wavefront_f32(coeffs, coeffs.count, order.rawValue, norm.rawValue, rho, theta, &out, &detail)
    try check(status, detail)
    return out
}

public func zernikeWavefrontWithGradient(_ coeffs: [Double], _ order: ZernikeOrder, _ norm: ZernikeNorm, _ x: Double, _ y: Double) throws -> Gradient<Double> {
    var value: Double = 0
    var dx: Double = 0
    var dy: Double = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_zernike_wavefront_with_gradient(coeffs, coeffs.count, order.rawValue, norm.rawValue, x, y, &value, &dx, &dy, &detail)
    try check(status, detail)
    return Gradient(value: value, dx: dx, dy: dy)
}

public func zernikeWavefrontWithGradient(_ coeffs: [Float], _ order: ZernikeOrder, _ norm: ZernikeNorm, _ x: Float, _ y: Float) throws -> Gradient<Float> {
    var value: Float = 0
    var dx: Float = 0
    var dy: Float = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_zernike_wavefront_with_gradient_f32(coeffs, coeffs.count, order.rawValue, norm.rawValue, x, y, &value, &dx, &dy, &detail)
    try check(status, detail)
    return Gradient(value: value, dx: dx, dy: dy)
}

public func zernikeFit(_ order: ZernikeOrder, _ norm: ZernikeNorm, _ xs: [Double], _ ys: [Double], _ values: [Double], ncoeffs: Int) throws -> [Double] {
    try sameLength(ys.count, xs.count, "ys")
    try sameLength(values.count, xs.count, "values")
    let ncoeffs_ = try size(ncoeffs, "ncoeffs")
    var coeffs = [Double](repeating: 0, count: ncoeffs_)
    var work = [Double](repeating: 0, count: Int(rm_orthopoly_zernike_fit_work_len(ncoeffs_)))
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_zernike_fit(order.rawValue, norm.rawValue, xs, ys, values, xs.count, &coeffs, ncoeffs_, &work, Int(rm_orthopoly_zernike_fit_work_len(ncoeffs_)), &detail)
    try check(status, detail)
    return coeffs
}

public func zernikeFit(_ order: ZernikeOrder, _ norm: ZernikeNorm, _ xs: [Float], _ ys: [Float], _ values: [Float], ncoeffs: Int) throws -> [Float] {
    try sameLength(ys.count, xs.count, "ys")
    try sameLength(values.count, xs.count, "values")
    let ncoeffs_ = try size(ncoeffs, "ncoeffs")
    var coeffs = [Float](repeating: 0, count: ncoeffs_)
    var work = [Float](repeating: 0, count: Int(rm_orthopoly_zernike_fit_work_len(ncoeffs_)))
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_zernike_fit_f32(order.rawValue, norm.rawValue, xs, ys, values, xs.count, &coeffs, ncoeffs_, &work, Int(rm_orthopoly_zernike_fit_work_len(ncoeffs_)), &detail)
    try check(status, detail)
    return coeffs
}

public func zernikeRms(_ coeffs: [Double], _ order: ZernikeOrder, _ norm: ZernikeNorm) throws -> Double {
    var out: Double = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_zernike_rms(coeffs, coeffs.count, order.rawValue, norm.rawValue, &out, &detail)
    try check(status, detail)
    return out
}

public func zernikeRms(_ coeffs: [Float], _ order: ZernikeOrder, _ norm: ZernikeNorm) throws -> Float {
    var out: Float = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_zernike_rms_f32(coeffs, coeffs.count, order.rawValue, norm.rawValue, &out, &detail)
    try check(status, detail)
    return out
}

public func zernikeRmsTotal(_ coeffs: [Double], _ order: ZernikeOrder, _ norm: ZernikeNorm) throws -> Double {
    var out: Double = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_zernike_rms_total(coeffs, coeffs.count, order.rawValue, norm.rawValue, &out, &detail)
    try check(status, detail)
    return out
}

public func zernikeRmsTotal(_ coeffs: [Float], _ order: ZernikeOrder, _ norm: ZernikeNorm) throws -> Float {
    var out: Float = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_zernike_rms_total_f32(coeffs, coeffs.count, order.rawValue, norm.rawValue, &out, &detail)
    try check(status, detail)
    return out
}

public func zernikeOsaToNm(_ j: Int) throws -> ZernikeIndex {
    let j_ = try size(j, "j")
    var n: Int = 0
    var m: Int = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_zernike_osa_to_nm(j_, &n, &m, &detail)
    try check(status, detail)
    return ZernikeIndex(n: n, m: m)
}

public func zernikeNollToNm(_ j: Int) throws -> ZernikeIndex {
    let j_ = try size(j, "j")
    var n: Int = 0
    var m: Int = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_zernike_noll_to_nm(j_, &n, &m, &detail)
    try check(status, detail)
    return ZernikeIndex(n: n, m: m)
}

public func zernikeNmToOsa(_ n: Int, _ m: Int) throws -> Int {
    let n_ = try size(n, "n")
    var j: Int = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_zernike_nm_to_osa(n_, m, &j, &detail)
    try check(status, detail)
    return j
}

public func zernikeNmToNoll(_ n: Int, _ m: Int) throws -> Int {
    let n_ = try size(n, "n")
    var j: Int = 0
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_zernike_nm_to_noll(n_, m, &j, &detail)
    try check(status, detail)
    return j
}

public func chebyshevTPropagate(_ n: Int, values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> Propagated<Double> {
    let n_ = try size(n, "n")
    try sameLength(values.count, 1, "values")
    try sameLength(stdDevs.count, 1, "stdDevs")
    if let corr, corr.count != 1 {
        throw OrthopolyError(status: 11, name: "corr", value: UInt64(corr.count),
                             limit: 1)
    }
    var outValue = [Double](repeating: 0, count: 1)
    var outStdDev = [Double](repeating: 0, count: 1)
    var outNote = [UInt32](repeating: 0, count: 1)
    var outGrad = [Double](repeating: 0, count: 1)
    var detail = rm_orthopoly_error()
    let status = (corr ?? []).withUnsafeBufferPointer { cp in
        let corrPointer = corr == nil ? nil : cp.baseAddress
        return rm_orthopoly_chebyshev_t_propagate(n_, values, stdDevs, corrPointer, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    }
    try check(status, detail)
    return Propagated(values: outValue, stdDevs: outStdDev, notes: outNote.map { Note(code: $0) }, gradient: outGrad)
}

public func chebyshevTPropagatePropagate(_ n: Int, values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> Propagated<Float> {
    let n_ = try size(n, "n")
    try sameLength(values.count, 0, "values")
    try sameLength(stdDevs.count, 0, "stdDevs")
    if let corr, corr.count != 0 {
        throw OrthopolyError(status: 11, name: "corr", value: UInt64(corr.count),
                             limit: 0)
    }
    var outValue = [Float](repeating: 0, count: 1)
    var outStdDev = [Float](repeating: 0, count: 1)
    var outNote = [UInt32](repeating: 0, count: 1)
    var outGrad = [Float](repeating: 0, count: 0)
    var detail = rm_orthopoly_error()
    let status = (corr ?? []).withUnsafeBufferPointer { cp in
        let corrPointer = corr == nil ? nil : cp.baseAddress
        return rm_orthopoly_chebyshev_t_propagate_f32(n_, values, stdDevs, corrPointer, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    }
    try check(status, detail)
    return Propagated(values: outValue, stdDevs: outStdDev, notes: outNote.map { Note(code: $0) }, gradient: outGrad)
}

public func chebyshevTWithDerivativePropagate(_ n: Int, values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> Propagated<Double> {
    let n_ = try size(n, "n")
    try sameLength(values.count, 1, "values")
    try sameLength(stdDevs.count, 1, "stdDevs")
    if let corr, corr.count != 1 {
        throw OrthopolyError(status: 11, name: "corr", value: UInt64(corr.count),
                             limit: 1)
    }
    var outValue = [Double](repeating: 0, count: 2)
    var outStdDev = [Double](repeating: 0, count: 2)
    var outNote = [UInt32](repeating: 0, count: 2)
    var outGrad = [Double](repeating: 0, count: 2)
    var detail = rm_orthopoly_error()
    let status = (corr ?? []).withUnsafeBufferPointer { cp in
        let corrPointer = corr == nil ? nil : cp.baseAddress
        return rm_orthopoly_chebyshev_t_with_derivative_propagate(n_, values, stdDevs, corrPointer, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    }
    try check(status, detail)
    return Propagated(values: outValue, stdDevs: outStdDev, notes: outNote.map { Note(code: $0) }, gradient: outGrad)
}

public func chebyshevTWithDerivativePropagatePropagate(_ n: Int, values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> Propagated<Float> {
    let n_ = try size(n, "n")
    try sameLength(values.count, 0, "values")
    try sameLength(stdDevs.count, 0, "stdDevs")
    if let corr, corr.count != 0 {
        throw OrthopolyError(status: 11, name: "corr", value: UInt64(corr.count),
                             limit: 0)
    }
    var outValue = [Float](repeating: 0, count: 1)
    var outStdDev = [Float](repeating: 0, count: 1)
    var outNote = [UInt32](repeating: 0, count: 1)
    var outGrad = [Float](repeating: 0, count: 0)
    var detail = rm_orthopoly_error()
    let status = (corr ?? []).withUnsafeBufferPointer { cp in
        let corrPointer = corr == nil ? nil : cp.baseAddress
        return rm_orthopoly_chebyshev_t_with_derivative_propagate_f32(n_, values, stdDevs, corrPointer, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    }
    try check(status, detail)
    return Propagated(values: outValue, stdDevs: outStdDev, notes: outNote.map { Note(code: $0) }, gradient: outGrad)
}

public func chebyshevUPropagate(_ n: Int, values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> Propagated<Double> {
    let n_ = try size(n, "n")
    try sameLength(values.count, 1, "values")
    try sameLength(stdDevs.count, 1, "stdDevs")
    if let corr, corr.count != 1 {
        throw OrthopolyError(status: 11, name: "corr", value: UInt64(corr.count),
                             limit: 1)
    }
    var outValue = [Double](repeating: 0, count: 1)
    var outStdDev = [Double](repeating: 0, count: 1)
    var outNote = [UInt32](repeating: 0, count: 1)
    var outGrad = [Double](repeating: 0, count: 1)
    var detail = rm_orthopoly_error()
    let status = (corr ?? []).withUnsafeBufferPointer { cp in
        let corrPointer = corr == nil ? nil : cp.baseAddress
        return rm_orthopoly_chebyshev_u_propagate(n_, values, stdDevs, corrPointer, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    }
    try check(status, detail)
    return Propagated(values: outValue, stdDevs: outStdDev, notes: outNote.map { Note(code: $0) }, gradient: outGrad)
}

public func chebyshevUPropagatePropagate(_ n: Int, values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> Propagated<Float> {
    let n_ = try size(n, "n")
    try sameLength(values.count, 0, "values")
    try sameLength(stdDevs.count, 0, "stdDevs")
    if let corr, corr.count != 0 {
        throw OrthopolyError(status: 11, name: "corr", value: UInt64(corr.count),
                             limit: 0)
    }
    var outValue = [Float](repeating: 0, count: 1)
    var outStdDev = [Float](repeating: 0, count: 1)
    var outNote = [UInt32](repeating: 0, count: 1)
    var outGrad = [Float](repeating: 0, count: 0)
    var detail = rm_orthopoly_error()
    let status = (corr ?? []).withUnsafeBufferPointer { cp in
        let corrPointer = corr == nil ? nil : cp.baseAddress
        return rm_orthopoly_chebyshev_u_propagate_f32(n_, values, stdDevs, corrPointer, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    }
    try check(status, detail)
    return Propagated(values: outValue, stdDevs: outStdDev, notes: outNote.map { Note(code: $0) }, gradient: outGrad)
}

public func chebyshevUWithDerivativePropagate(_ n: Int, values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> Propagated<Double> {
    let n_ = try size(n, "n")
    try sameLength(values.count, 1, "values")
    try sameLength(stdDevs.count, 1, "stdDevs")
    if let corr, corr.count != 1 {
        throw OrthopolyError(status: 11, name: "corr", value: UInt64(corr.count),
                             limit: 1)
    }
    var outValue = [Double](repeating: 0, count: 2)
    var outStdDev = [Double](repeating: 0, count: 2)
    var outNote = [UInt32](repeating: 0, count: 2)
    var outGrad = [Double](repeating: 0, count: 2)
    var detail = rm_orthopoly_error()
    let status = (corr ?? []).withUnsafeBufferPointer { cp in
        let corrPointer = corr == nil ? nil : cp.baseAddress
        return rm_orthopoly_chebyshev_u_with_derivative_propagate(n_, values, stdDevs, corrPointer, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    }
    try check(status, detail)
    return Propagated(values: outValue, stdDevs: outStdDev, notes: outNote.map { Note(code: $0) }, gradient: outGrad)
}

public func chebyshevUWithDerivativePropagatePropagate(_ n: Int, values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> Propagated<Float> {
    let n_ = try size(n, "n")
    try sameLength(values.count, 0, "values")
    try sameLength(stdDevs.count, 0, "stdDevs")
    if let corr, corr.count != 0 {
        throw OrthopolyError(status: 11, name: "corr", value: UInt64(corr.count),
                             limit: 0)
    }
    var outValue = [Float](repeating: 0, count: 1)
    var outStdDev = [Float](repeating: 0, count: 1)
    var outNote = [UInt32](repeating: 0, count: 1)
    var outGrad = [Float](repeating: 0, count: 0)
    var detail = rm_orthopoly_error()
    let status = (corr ?? []).withUnsafeBufferPointer { cp in
        let corrPointer = corr == nil ? nil : cp.baseAddress
        return rm_orthopoly_chebyshev_u_with_derivative_propagate_f32(n_, values, stdDevs, corrPointer, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    }
    try check(status, detail)
    return Propagated(values: outValue, stdDevs: outStdDev, notes: outNote.map { Note(code: $0) }, gradient: outGrad)
}

public func legendrePPropagate(_ n: Int, values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> Propagated<Double> {
    let n_ = try size(n, "n")
    try sameLength(values.count, 1, "values")
    try sameLength(stdDevs.count, 1, "stdDevs")
    if let corr, corr.count != 1 {
        throw OrthopolyError(status: 11, name: "corr", value: UInt64(corr.count),
                             limit: 1)
    }
    var outValue = [Double](repeating: 0, count: 1)
    var outStdDev = [Double](repeating: 0, count: 1)
    var outNote = [UInt32](repeating: 0, count: 1)
    var outGrad = [Double](repeating: 0, count: 1)
    var detail = rm_orthopoly_error()
    let status = (corr ?? []).withUnsafeBufferPointer { cp in
        let corrPointer = corr == nil ? nil : cp.baseAddress
        return rm_orthopoly_legendre_p_propagate(n_, values, stdDevs, corrPointer, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    }
    try check(status, detail)
    return Propagated(values: outValue, stdDevs: outStdDev, notes: outNote.map { Note(code: $0) }, gradient: outGrad)
}

public func legendrePPropagatePropagate(_ n: Int, values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> Propagated<Float> {
    let n_ = try size(n, "n")
    try sameLength(values.count, 0, "values")
    try sameLength(stdDevs.count, 0, "stdDevs")
    if let corr, corr.count != 0 {
        throw OrthopolyError(status: 11, name: "corr", value: UInt64(corr.count),
                             limit: 0)
    }
    var outValue = [Float](repeating: 0, count: 1)
    var outStdDev = [Float](repeating: 0, count: 1)
    var outNote = [UInt32](repeating: 0, count: 1)
    var outGrad = [Float](repeating: 0, count: 0)
    var detail = rm_orthopoly_error()
    let status = (corr ?? []).withUnsafeBufferPointer { cp in
        let corrPointer = corr == nil ? nil : cp.baseAddress
        return rm_orthopoly_legendre_p_propagate_f32(n_, values, stdDevs, corrPointer, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    }
    try check(status, detail)
    return Propagated(values: outValue, stdDevs: outStdDev, notes: outNote.map { Note(code: $0) }, gradient: outGrad)
}

public func legendrePWithDerivativePropagate(_ n: Int, values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> Propagated<Double> {
    let n_ = try size(n, "n")
    try sameLength(values.count, 1, "values")
    try sameLength(stdDevs.count, 1, "stdDevs")
    if let corr, corr.count != 1 {
        throw OrthopolyError(status: 11, name: "corr", value: UInt64(corr.count),
                             limit: 1)
    }
    var outValue = [Double](repeating: 0, count: 2)
    var outStdDev = [Double](repeating: 0, count: 2)
    var outNote = [UInt32](repeating: 0, count: 2)
    var outGrad = [Double](repeating: 0, count: 2)
    var detail = rm_orthopoly_error()
    let status = (corr ?? []).withUnsafeBufferPointer { cp in
        let corrPointer = corr == nil ? nil : cp.baseAddress
        return rm_orthopoly_legendre_p_with_derivative_propagate(n_, values, stdDevs, corrPointer, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    }
    try check(status, detail)
    return Propagated(values: outValue, stdDevs: outStdDev, notes: outNote.map { Note(code: $0) }, gradient: outGrad)
}

public func legendrePWithDerivativePropagatePropagate(_ n: Int, values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> Propagated<Float> {
    let n_ = try size(n, "n")
    try sameLength(values.count, 0, "values")
    try sameLength(stdDevs.count, 0, "stdDevs")
    if let corr, corr.count != 0 {
        throw OrthopolyError(status: 11, name: "corr", value: UInt64(corr.count),
                             limit: 0)
    }
    var outValue = [Float](repeating: 0, count: 1)
    var outStdDev = [Float](repeating: 0, count: 1)
    var outNote = [UInt32](repeating: 0, count: 1)
    var outGrad = [Float](repeating: 0, count: 0)
    var detail = rm_orthopoly_error()
    let status = (corr ?? []).withUnsafeBufferPointer { cp in
        let corrPointer = corr == nil ? nil : cp.baseAddress
        return rm_orthopoly_legendre_p_with_derivative_propagate_f32(n_, values, stdDevs, corrPointer, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    }
    try check(status, detail)
    return Propagated(values: outValue, stdDevs: outStdDev, notes: outNote.map { Note(code: $0) }, gradient: outGrad)
}

public func hermiteHPropagate(_ n: Int, values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> Propagated<Double> {
    let n_ = try size(n, "n")
    try sameLength(values.count, 1, "values")
    try sameLength(stdDevs.count, 1, "stdDevs")
    if let corr, corr.count != 1 {
        throw OrthopolyError(status: 11, name: "corr", value: UInt64(corr.count),
                             limit: 1)
    }
    var outValue = [Double](repeating: 0, count: 1)
    var outStdDev = [Double](repeating: 0, count: 1)
    var outNote = [UInt32](repeating: 0, count: 1)
    var outGrad = [Double](repeating: 0, count: 1)
    var detail = rm_orthopoly_error()
    let status = (corr ?? []).withUnsafeBufferPointer { cp in
        let corrPointer = corr == nil ? nil : cp.baseAddress
        return rm_orthopoly_hermite_h_propagate(n_, values, stdDevs, corrPointer, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    }
    try check(status, detail)
    return Propagated(values: outValue, stdDevs: outStdDev, notes: outNote.map { Note(code: $0) }, gradient: outGrad)
}

public func hermiteHPropagatePropagate(_ n: Int, values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> Propagated<Float> {
    let n_ = try size(n, "n")
    try sameLength(values.count, 0, "values")
    try sameLength(stdDevs.count, 0, "stdDevs")
    if let corr, corr.count != 0 {
        throw OrthopolyError(status: 11, name: "corr", value: UInt64(corr.count),
                             limit: 0)
    }
    var outValue = [Float](repeating: 0, count: 1)
    var outStdDev = [Float](repeating: 0, count: 1)
    var outNote = [UInt32](repeating: 0, count: 1)
    var outGrad = [Float](repeating: 0, count: 0)
    var detail = rm_orthopoly_error()
    let status = (corr ?? []).withUnsafeBufferPointer { cp in
        let corrPointer = corr == nil ? nil : cp.baseAddress
        return rm_orthopoly_hermite_h_propagate_f32(n_, values, stdDevs, corrPointer, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    }
    try check(status, detail)
    return Propagated(values: outValue, stdDevs: outStdDev, notes: outNote.map { Note(code: $0) }, gradient: outGrad)
}

public func hermiteHWithDerivativePropagate(_ n: Int, values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> Propagated<Double> {
    let n_ = try size(n, "n")
    try sameLength(values.count, 1, "values")
    try sameLength(stdDevs.count, 1, "stdDevs")
    if let corr, corr.count != 1 {
        throw OrthopolyError(status: 11, name: "corr", value: UInt64(corr.count),
                             limit: 1)
    }
    var outValue = [Double](repeating: 0, count: 2)
    var outStdDev = [Double](repeating: 0, count: 2)
    var outNote = [UInt32](repeating: 0, count: 2)
    var outGrad = [Double](repeating: 0, count: 2)
    var detail = rm_orthopoly_error()
    let status = (corr ?? []).withUnsafeBufferPointer { cp in
        let corrPointer = corr == nil ? nil : cp.baseAddress
        return rm_orthopoly_hermite_h_with_derivative_propagate(n_, values, stdDevs, corrPointer, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    }
    try check(status, detail)
    return Propagated(values: outValue, stdDevs: outStdDev, notes: outNote.map { Note(code: $0) }, gradient: outGrad)
}

public func hermiteHWithDerivativePropagatePropagate(_ n: Int, values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> Propagated<Float> {
    let n_ = try size(n, "n")
    try sameLength(values.count, 0, "values")
    try sameLength(stdDevs.count, 0, "stdDevs")
    if let corr, corr.count != 0 {
        throw OrthopolyError(status: 11, name: "corr", value: UInt64(corr.count),
                             limit: 0)
    }
    var outValue = [Float](repeating: 0, count: 1)
    var outStdDev = [Float](repeating: 0, count: 1)
    var outNote = [UInt32](repeating: 0, count: 1)
    var outGrad = [Float](repeating: 0, count: 0)
    var detail = rm_orthopoly_error()
    let status = (corr ?? []).withUnsafeBufferPointer { cp in
        let corrPointer = corr == nil ? nil : cp.baseAddress
        return rm_orthopoly_hermite_h_with_derivative_propagate_f32(n_, values, stdDevs, corrPointer, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    }
    try check(status, detail)
    return Propagated(values: outValue, stdDevs: outStdDev, notes: outNote.map { Note(code: $0) }, gradient: outGrad)
}

public func hermiteHePropagate(_ n: Int, values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> Propagated<Double> {
    let n_ = try size(n, "n")
    try sameLength(values.count, 1, "values")
    try sameLength(stdDevs.count, 1, "stdDevs")
    if let corr, corr.count != 1 {
        throw OrthopolyError(status: 11, name: "corr", value: UInt64(corr.count),
                             limit: 1)
    }
    var outValue = [Double](repeating: 0, count: 1)
    var outStdDev = [Double](repeating: 0, count: 1)
    var outNote = [UInt32](repeating: 0, count: 1)
    var outGrad = [Double](repeating: 0, count: 1)
    var detail = rm_orthopoly_error()
    let status = (corr ?? []).withUnsafeBufferPointer { cp in
        let corrPointer = corr == nil ? nil : cp.baseAddress
        return rm_orthopoly_hermite_he_propagate(n_, values, stdDevs, corrPointer, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    }
    try check(status, detail)
    return Propagated(values: outValue, stdDevs: outStdDev, notes: outNote.map { Note(code: $0) }, gradient: outGrad)
}

public func hermiteHePropagatePropagate(_ n: Int, values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> Propagated<Float> {
    let n_ = try size(n, "n")
    try sameLength(values.count, 0, "values")
    try sameLength(stdDevs.count, 0, "stdDevs")
    if let corr, corr.count != 0 {
        throw OrthopolyError(status: 11, name: "corr", value: UInt64(corr.count),
                             limit: 0)
    }
    var outValue = [Float](repeating: 0, count: 1)
    var outStdDev = [Float](repeating: 0, count: 1)
    var outNote = [UInt32](repeating: 0, count: 1)
    var outGrad = [Float](repeating: 0, count: 0)
    var detail = rm_orthopoly_error()
    let status = (corr ?? []).withUnsafeBufferPointer { cp in
        let corrPointer = corr == nil ? nil : cp.baseAddress
        return rm_orthopoly_hermite_he_propagate_f32(n_, values, stdDevs, corrPointer, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    }
    try check(status, detail)
    return Propagated(values: outValue, stdDevs: outStdDev, notes: outNote.map { Note(code: $0) }, gradient: outGrad)
}

public func hermiteHeWithDerivativePropagate(_ n: Int, values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> Propagated<Double> {
    let n_ = try size(n, "n")
    try sameLength(values.count, 1, "values")
    try sameLength(stdDevs.count, 1, "stdDevs")
    if let corr, corr.count != 1 {
        throw OrthopolyError(status: 11, name: "corr", value: UInt64(corr.count),
                             limit: 1)
    }
    var outValue = [Double](repeating: 0, count: 2)
    var outStdDev = [Double](repeating: 0, count: 2)
    var outNote = [UInt32](repeating: 0, count: 2)
    var outGrad = [Double](repeating: 0, count: 2)
    var detail = rm_orthopoly_error()
    let status = (corr ?? []).withUnsafeBufferPointer { cp in
        let corrPointer = corr == nil ? nil : cp.baseAddress
        return rm_orthopoly_hermite_he_with_derivative_propagate(n_, values, stdDevs, corrPointer, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    }
    try check(status, detail)
    return Propagated(values: outValue, stdDevs: outStdDev, notes: outNote.map { Note(code: $0) }, gradient: outGrad)
}

public func hermiteHeWithDerivativePropagatePropagate(_ n: Int, values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> Propagated<Float> {
    let n_ = try size(n, "n")
    try sameLength(values.count, 0, "values")
    try sameLength(stdDevs.count, 0, "stdDevs")
    if let corr, corr.count != 0 {
        throw OrthopolyError(status: 11, name: "corr", value: UInt64(corr.count),
                             limit: 0)
    }
    var outValue = [Float](repeating: 0, count: 1)
    var outStdDev = [Float](repeating: 0, count: 1)
    var outNote = [UInt32](repeating: 0, count: 1)
    var outGrad = [Float](repeating: 0, count: 0)
    var detail = rm_orthopoly_error()
    let status = (corr ?? []).withUnsafeBufferPointer { cp in
        let corrPointer = corr == nil ? nil : cp.baseAddress
        return rm_orthopoly_hermite_he_with_derivative_propagate_f32(n_, values, stdDevs, corrPointer, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    }
    try check(status, detail)
    return Propagated(values: outValue, stdDevs: outStdDev, notes: outNote.map { Note(code: $0) }, gradient: outGrad)
}

public func laguerreLPropagate(_ n: Int, values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> Propagated<Double> {
    let n_ = try size(n, "n")
    try sameLength(values.count, 1, "values")
    try sameLength(stdDevs.count, 1, "stdDevs")
    if let corr, corr.count != 1 {
        throw OrthopolyError(status: 11, name: "corr", value: UInt64(corr.count),
                             limit: 1)
    }
    var outValue = [Double](repeating: 0, count: 1)
    var outStdDev = [Double](repeating: 0, count: 1)
    var outNote = [UInt32](repeating: 0, count: 1)
    var outGrad = [Double](repeating: 0, count: 1)
    var detail = rm_orthopoly_error()
    let status = (corr ?? []).withUnsafeBufferPointer { cp in
        let corrPointer = corr == nil ? nil : cp.baseAddress
        return rm_orthopoly_laguerre_l_propagate(n_, values, stdDevs, corrPointer, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    }
    try check(status, detail)
    return Propagated(values: outValue, stdDevs: outStdDev, notes: outNote.map { Note(code: $0) }, gradient: outGrad)
}

public func laguerreLPropagatePropagate(_ n: Int, values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> Propagated<Float> {
    let n_ = try size(n, "n")
    try sameLength(values.count, 0, "values")
    try sameLength(stdDevs.count, 0, "stdDevs")
    if let corr, corr.count != 0 {
        throw OrthopolyError(status: 11, name: "corr", value: UInt64(corr.count),
                             limit: 0)
    }
    var outValue = [Float](repeating: 0, count: 1)
    var outStdDev = [Float](repeating: 0, count: 1)
    var outNote = [UInt32](repeating: 0, count: 1)
    var outGrad = [Float](repeating: 0, count: 0)
    var detail = rm_orthopoly_error()
    let status = (corr ?? []).withUnsafeBufferPointer { cp in
        let corrPointer = corr == nil ? nil : cp.baseAddress
        return rm_orthopoly_laguerre_l_propagate_f32(n_, values, stdDevs, corrPointer, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    }
    try check(status, detail)
    return Propagated(values: outValue, stdDevs: outStdDev, notes: outNote.map { Note(code: $0) }, gradient: outGrad)
}

public func laguerreLWithDerivativePropagate(_ n: Int, values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> Propagated<Double> {
    let n_ = try size(n, "n")
    try sameLength(values.count, 1, "values")
    try sameLength(stdDevs.count, 1, "stdDevs")
    if let corr, corr.count != 1 {
        throw OrthopolyError(status: 11, name: "corr", value: UInt64(corr.count),
                             limit: 1)
    }
    var outValue = [Double](repeating: 0, count: 2)
    var outStdDev = [Double](repeating: 0, count: 2)
    var outNote = [UInt32](repeating: 0, count: 2)
    var outGrad = [Double](repeating: 0, count: 2)
    var detail = rm_orthopoly_error()
    let status = (corr ?? []).withUnsafeBufferPointer { cp in
        let corrPointer = corr == nil ? nil : cp.baseAddress
        return rm_orthopoly_laguerre_l_with_derivative_propagate(n_, values, stdDevs, corrPointer, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    }
    try check(status, detail)
    return Propagated(values: outValue, stdDevs: outStdDev, notes: outNote.map { Note(code: $0) }, gradient: outGrad)
}

public func laguerreLWithDerivativePropagatePropagate(_ n: Int, values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> Propagated<Float> {
    let n_ = try size(n, "n")
    try sameLength(values.count, 0, "values")
    try sameLength(stdDevs.count, 0, "stdDevs")
    if let corr, corr.count != 0 {
        throw OrthopolyError(status: 11, name: "corr", value: UInt64(corr.count),
                             limit: 0)
    }
    var outValue = [Float](repeating: 0, count: 1)
    var outStdDev = [Float](repeating: 0, count: 1)
    var outNote = [UInt32](repeating: 0, count: 1)
    var outGrad = [Float](repeating: 0, count: 0)
    var detail = rm_orthopoly_error()
    let status = (corr ?? []).withUnsafeBufferPointer { cp in
        let corrPointer = corr == nil ? nil : cp.baseAddress
        return rm_orthopoly_laguerre_l_with_derivative_propagate_f32(n_, values, stdDevs, corrPointer, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    }
    try check(status, detail)
    return Propagated(values: outValue, stdDevs: outStdDev, notes: outNote.map { Note(code: $0) }, gradient: outGrad)
}

public func gegenbauerCPropagate(_ n: Int, values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> Propagated<Double> {
    let n_ = try size(n, "n")
    try sameLength(values.count, 2, "values")
    try sameLength(stdDevs.count, 2, "stdDevs")
    if let corr, corr.count != 4 {
        throw OrthopolyError(status: 11, name: "corr", value: UInt64(corr.count),
                             limit: 4)
    }
    var outValue = [Double](repeating: 0, count: 1)
    var outStdDev = [Double](repeating: 0, count: 1)
    var outNote = [UInt32](repeating: 0, count: 1)
    var outGrad = [Double](repeating: 0, count: 2)
    var detail = rm_orthopoly_error()
    let status = (corr ?? []).withUnsafeBufferPointer { cp in
        let corrPointer = corr == nil ? nil : cp.baseAddress
        return rm_orthopoly_gegenbauer_c_propagate(n_, values, stdDevs, corrPointer, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    }
    try check(status, detail)
    return Propagated(values: outValue, stdDevs: outStdDev, notes: outNote.map { Note(code: $0) }, gradient: outGrad)
}

public func gegenbauerCPropagatePropagate(_ n: Int, values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> Propagated<Float> {
    let n_ = try size(n, "n")
    try sameLength(values.count, 0, "values")
    try sameLength(stdDevs.count, 0, "stdDevs")
    if let corr, corr.count != 0 {
        throw OrthopolyError(status: 11, name: "corr", value: UInt64(corr.count),
                             limit: 0)
    }
    var outValue = [Float](repeating: 0, count: 1)
    var outStdDev = [Float](repeating: 0, count: 1)
    var outNote = [UInt32](repeating: 0, count: 1)
    var outGrad = [Float](repeating: 0, count: 0)
    var detail = rm_orthopoly_error()
    let status = (corr ?? []).withUnsafeBufferPointer { cp in
        let corrPointer = corr == nil ? nil : cp.baseAddress
        return rm_orthopoly_gegenbauer_c_propagate_f32(n_, values, stdDevs, corrPointer, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    }
    try check(status, detail)
    return Propagated(values: outValue, stdDevs: outStdDev, notes: outNote.map { Note(code: $0) }, gradient: outGrad)
}

public func gegenbauerCWithDerivativePropagate(_ n: Int, values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> Propagated<Double> {
    let n_ = try size(n, "n")
    try sameLength(values.count, 2, "values")
    try sameLength(stdDevs.count, 2, "stdDevs")
    if let corr, corr.count != 4 {
        throw OrthopolyError(status: 11, name: "corr", value: UInt64(corr.count),
                             limit: 4)
    }
    var outValue = [Double](repeating: 0, count: 2)
    var outStdDev = [Double](repeating: 0, count: 2)
    var outNote = [UInt32](repeating: 0, count: 2)
    var outGrad = [Double](repeating: 0, count: 4)
    var detail = rm_orthopoly_error()
    let status = (corr ?? []).withUnsafeBufferPointer { cp in
        let corrPointer = corr == nil ? nil : cp.baseAddress
        return rm_orthopoly_gegenbauer_c_with_derivative_propagate(n_, values, stdDevs, corrPointer, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    }
    try check(status, detail)
    return Propagated(values: outValue, stdDevs: outStdDev, notes: outNote.map { Note(code: $0) }, gradient: outGrad)
}

public func gegenbauerCWithDerivativePropagatePropagate(_ n: Int, values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> Propagated<Float> {
    let n_ = try size(n, "n")
    try sameLength(values.count, 0, "values")
    try sameLength(stdDevs.count, 0, "stdDevs")
    if let corr, corr.count != 0 {
        throw OrthopolyError(status: 11, name: "corr", value: UInt64(corr.count),
                             limit: 0)
    }
    var outValue = [Float](repeating: 0, count: 1)
    var outStdDev = [Float](repeating: 0, count: 1)
    var outNote = [UInt32](repeating: 0, count: 1)
    var outGrad = [Float](repeating: 0, count: 0)
    var detail = rm_orthopoly_error()
    let status = (corr ?? []).withUnsafeBufferPointer { cp in
        let corrPointer = corr == nil ? nil : cp.baseAddress
        return rm_orthopoly_gegenbauer_c_with_derivative_propagate_f32(n_, values, stdDevs, corrPointer, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    }
    try check(status, detail)
    return Propagated(values: outValue, stdDevs: outStdDev, notes: outNote.map { Note(code: $0) }, gradient: outGrad)
}

public func genLaguerreLPropagate(_ n: Int, values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> Propagated<Double> {
    let n_ = try size(n, "n")
    try sameLength(values.count, 2, "values")
    try sameLength(stdDevs.count, 2, "stdDevs")
    if let corr, corr.count != 4 {
        throw OrthopolyError(status: 11, name: "corr", value: UInt64(corr.count),
                             limit: 4)
    }
    var outValue = [Double](repeating: 0, count: 1)
    var outStdDev = [Double](repeating: 0, count: 1)
    var outNote = [UInt32](repeating: 0, count: 1)
    var outGrad = [Double](repeating: 0, count: 2)
    var detail = rm_orthopoly_error()
    let status = (corr ?? []).withUnsafeBufferPointer { cp in
        let corrPointer = corr == nil ? nil : cp.baseAddress
        return rm_orthopoly_gen_laguerre_l_propagate(n_, values, stdDevs, corrPointer, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    }
    try check(status, detail)
    return Propagated(values: outValue, stdDevs: outStdDev, notes: outNote.map { Note(code: $0) }, gradient: outGrad)
}

public func genLaguerreLPropagatePropagate(_ n: Int, values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> Propagated<Float> {
    let n_ = try size(n, "n")
    try sameLength(values.count, 0, "values")
    try sameLength(stdDevs.count, 0, "stdDevs")
    if let corr, corr.count != 0 {
        throw OrthopolyError(status: 11, name: "corr", value: UInt64(corr.count),
                             limit: 0)
    }
    var outValue = [Float](repeating: 0, count: 1)
    var outStdDev = [Float](repeating: 0, count: 1)
    var outNote = [UInt32](repeating: 0, count: 1)
    var outGrad = [Float](repeating: 0, count: 0)
    var detail = rm_orthopoly_error()
    let status = (corr ?? []).withUnsafeBufferPointer { cp in
        let corrPointer = corr == nil ? nil : cp.baseAddress
        return rm_orthopoly_gen_laguerre_l_propagate_f32(n_, values, stdDevs, corrPointer, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    }
    try check(status, detail)
    return Propagated(values: outValue, stdDevs: outStdDev, notes: outNote.map { Note(code: $0) }, gradient: outGrad)
}

public func genLaguerreLWithDerivativePropagate(_ n: Int, values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> Propagated<Double> {
    let n_ = try size(n, "n")
    try sameLength(values.count, 2, "values")
    try sameLength(stdDevs.count, 2, "stdDevs")
    if let corr, corr.count != 4 {
        throw OrthopolyError(status: 11, name: "corr", value: UInt64(corr.count),
                             limit: 4)
    }
    var outValue = [Double](repeating: 0, count: 2)
    var outStdDev = [Double](repeating: 0, count: 2)
    var outNote = [UInt32](repeating: 0, count: 2)
    var outGrad = [Double](repeating: 0, count: 4)
    var detail = rm_orthopoly_error()
    let status = (corr ?? []).withUnsafeBufferPointer { cp in
        let corrPointer = corr == nil ? nil : cp.baseAddress
        return rm_orthopoly_gen_laguerre_l_with_derivative_propagate(n_, values, stdDevs, corrPointer, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    }
    try check(status, detail)
    return Propagated(values: outValue, stdDevs: outStdDev, notes: outNote.map { Note(code: $0) }, gradient: outGrad)
}

public func genLaguerreLWithDerivativePropagatePropagate(_ n: Int, values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> Propagated<Float> {
    let n_ = try size(n, "n")
    try sameLength(values.count, 0, "values")
    try sameLength(stdDevs.count, 0, "stdDevs")
    if let corr, corr.count != 0 {
        throw OrthopolyError(status: 11, name: "corr", value: UInt64(corr.count),
                             limit: 0)
    }
    var outValue = [Float](repeating: 0, count: 1)
    var outStdDev = [Float](repeating: 0, count: 1)
    var outNote = [UInt32](repeating: 0, count: 1)
    var outGrad = [Float](repeating: 0, count: 0)
    var detail = rm_orthopoly_error()
    let status = (corr ?? []).withUnsafeBufferPointer { cp in
        let corrPointer = corr == nil ? nil : cp.baseAddress
        return rm_orthopoly_gen_laguerre_l_with_derivative_propagate_f32(n_, values, stdDevs, corrPointer, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    }
    try check(status, detail)
    return Propagated(values: outValue, stdDevs: outStdDev, notes: outNote.map { Note(code: $0) }, gradient: outGrad)
}

public func jacobiPPropagate(_ n: Int, values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> Propagated<Double> {
    let n_ = try size(n, "n")
    try sameLength(values.count, 3, "values")
    try sameLength(stdDevs.count, 3, "stdDevs")
    if let corr, corr.count != 9 {
        throw OrthopolyError(status: 11, name: "corr", value: UInt64(corr.count),
                             limit: 9)
    }
    var outValue = [Double](repeating: 0, count: 1)
    var outStdDev = [Double](repeating: 0, count: 1)
    var outNote = [UInt32](repeating: 0, count: 1)
    var outGrad = [Double](repeating: 0, count: 3)
    var detail = rm_orthopoly_error()
    let status = (corr ?? []).withUnsafeBufferPointer { cp in
        let corrPointer = corr == nil ? nil : cp.baseAddress
        return rm_orthopoly_jacobi_p_propagate(n_, values, stdDevs, corrPointer, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    }
    try check(status, detail)
    return Propagated(values: outValue, stdDevs: outStdDev, notes: outNote.map { Note(code: $0) }, gradient: outGrad)
}

public func jacobiPPropagatePropagate(_ n: Int, values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> Propagated<Float> {
    let n_ = try size(n, "n")
    try sameLength(values.count, 0, "values")
    try sameLength(stdDevs.count, 0, "stdDevs")
    if let corr, corr.count != 0 {
        throw OrthopolyError(status: 11, name: "corr", value: UInt64(corr.count),
                             limit: 0)
    }
    var outValue = [Float](repeating: 0, count: 1)
    var outStdDev = [Float](repeating: 0, count: 1)
    var outNote = [UInt32](repeating: 0, count: 1)
    var outGrad = [Float](repeating: 0, count: 0)
    var detail = rm_orthopoly_error()
    let status = (corr ?? []).withUnsafeBufferPointer { cp in
        let corrPointer = corr == nil ? nil : cp.baseAddress
        return rm_orthopoly_jacobi_p_propagate_f32(n_, values, stdDevs, corrPointer, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    }
    try check(status, detail)
    return Propagated(values: outValue, stdDevs: outStdDev, notes: outNote.map { Note(code: $0) }, gradient: outGrad)
}

public func jacobiPWithDerivativePropagate(_ n: Int, values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> Propagated<Double> {
    let n_ = try size(n, "n")
    try sameLength(values.count, 3, "values")
    try sameLength(stdDevs.count, 3, "stdDevs")
    if let corr, corr.count != 9 {
        throw OrthopolyError(status: 11, name: "corr", value: UInt64(corr.count),
                             limit: 9)
    }
    var outValue = [Double](repeating: 0, count: 2)
    var outStdDev = [Double](repeating: 0, count: 2)
    var outNote = [UInt32](repeating: 0, count: 2)
    var outGrad = [Double](repeating: 0, count: 6)
    var detail = rm_orthopoly_error()
    let status = (corr ?? []).withUnsafeBufferPointer { cp in
        let corrPointer = corr == nil ? nil : cp.baseAddress
        return rm_orthopoly_jacobi_p_with_derivative_propagate(n_, values, stdDevs, corrPointer, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    }
    try check(status, detail)
    return Propagated(values: outValue, stdDevs: outStdDev, notes: outNote.map { Note(code: $0) }, gradient: outGrad)
}

public func jacobiPWithDerivativePropagatePropagate(_ n: Int, values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> Propagated<Float> {
    let n_ = try size(n, "n")
    try sameLength(values.count, 0, "values")
    try sameLength(stdDevs.count, 0, "stdDevs")
    if let corr, corr.count != 0 {
        throw OrthopolyError(status: 11, name: "corr", value: UInt64(corr.count),
                             limit: 0)
    }
    var outValue = [Float](repeating: 0, count: 1)
    var outStdDev = [Float](repeating: 0, count: 1)
    var outNote = [UInt32](repeating: 0, count: 1)
    var outGrad = [Float](repeating: 0, count: 0)
    var detail = rm_orthopoly_error()
    let status = (corr ?? []).withUnsafeBufferPointer { cp in
        let corrPointer = corr == nil ? nil : cp.baseAddress
        return rm_orthopoly_jacobi_p_with_derivative_propagate_f32(n_, values, stdDevs, corrPointer, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    }
    try check(status, detail)
    return Propagated(values: outValue, stdDevs: outStdDev, notes: outNote.map { Note(code: $0) }, gradient: outGrad)
}

public func recurrenceCoefficientsPropagate(_ family: Family, _ k: Int, values: [Double], stdDevs: [Double], corr: [Double]? = nil) throws -> Propagated<Double> {
    let k_ = try size(k, "k")
    try sameLength(values.count, 2, "values")
    try sameLength(stdDevs.count, 2, "stdDevs")
    if let corr, corr.count != 4 {
        throw OrthopolyError(status: 11, name: "corr", value: UInt64(corr.count),
                             limit: 4)
    }
    var outValue = [Double](repeating: 0, count: 2)
    var outStdDev = [Double](repeating: 0, count: 2)
    var outNote = [UInt32](repeating: 0, count: 2)
    var outGrad = [Double](repeating: 0, count: 4)
    var detail = rm_orthopoly_error()
    let status = (corr ?? []).withUnsafeBufferPointer { cp in
        let corrPointer = corr == nil ? nil : cp.baseAddress
        return rm_orthopoly_recurrence_coefficients_propagate(family.rawValue, k_, values, stdDevs, corrPointer, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    }
    try check(status, detail)
    return Propagated(values: outValue, stdDevs: outStdDev, notes: outNote.map { Note(code: $0) }, gradient: outGrad)
}

public func recurrenceCoefficientsPropagatePropagate(_ family: Family, _ k: Int, values: [Float], stdDevs: [Float], corr: [Float]? = nil) throws -> Propagated<Float> {
    let k_ = try size(k, "k")
    try sameLength(values.count, 0, "values")
    try sameLength(stdDevs.count, 0, "stdDevs")
    if let corr, corr.count != 0 {
        throw OrthopolyError(status: 11, name: "corr", value: UInt64(corr.count),
                             limit: 0)
    }
    var outValue = [Float](repeating: 0, count: 1)
    var outStdDev = [Float](repeating: 0, count: 1)
    var outNote = [UInt32](repeating: 0, count: 1)
    var outGrad = [Float](repeating: 0, count: 0)
    var detail = rm_orthopoly_error()
    let status = (corr ?? []).withUnsafeBufferPointer { cp in
        let corrPointer = corr == nil ? nil : cp.baseAddress
        return rm_orthopoly_recurrence_coefficients_propagate_f32(family.rawValue, k_, values, stdDevs, corrPointer, &outValue, &outStdDev, &outNote, &outGrad, &detail)
    }
    try check(status, detail)
    return Propagated(values: outValue, stdDevs: outStdDev, notes: outNote.map { Note(code: $0) }, gradient: outGrad)
}

public func chebyshevTU(_ n: Int, _ x: Measured<Double>) throws -> MeasuredResult<Double> {
    let n_ = try size(n, "n")
    var out: rm_measured_out = rm_measured_out()
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_chebyshev_t_u(n_, x.c, &out, &detail)
    try check(status, detail)
    return MeasuredResult(out)
}

public func chebyshevTU(_ n: Int, _ x: Measured<Float>) throws -> MeasuredResult<Float> {
    let n_ = try size(n, "n")
    var out: rm_measured_out_f32 = rm_measured_out_f32()
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_chebyshev_t_f32_u(n_, x.c, &out, &detail)
    try check(status, detail)
    return MeasuredResult(out)
}

public func chebyshevTWithDerivativeU(_ n: Int, _ x: Measured<Double>) throws -> MeasuredPair<Double> {
    let n_ = try size(n, "n")
    var out: rm_measured_pair_out = rm_measured_pair_out()
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_chebyshev_t_with_derivative_u(n_, x.c, &out, &detail)
    try check(status, detail)
    return MeasuredPair(out)
}

public func chebyshevTWithDerivativeU(_ n: Int, _ x: Measured<Float>) throws -> MeasuredPair<Float> {
    let n_ = try size(n, "n")
    var out: rm_measured_pair_out_f32 = rm_measured_pair_out_f32()
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_chebyshev_t_with_derivative_f32_u(n_, x.c, &out, &detail)
    try check(status, detail)
    return MeasuredPair(out)
}

public func chebyshevUU(_ n: Int, _ x: Measured<Double>) throws -> MeasuredResult<Double> {
    let n_ = try size(n, "n")
    var out: rm_measured_out = rm_measured_out()
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_chebyshev_u_u(n_, x.c, &out, &detail)
    try check(status, detail)
    return MeasuredResult(out)
}

public func chebyshevUU(_ n: Int, _ x: Measured<Float>) throws -> MeasuredResult<Float> {
    let n_ = try size(n, "n")
    var out: rm_measured_out_f32 = rm_measured_out_f32()
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_chebyshev_u_f32_u(n_, x.c, &out, &detail)
    try check(status, detail)
    return MeasuredResult(out)
}

public func chebyshevUWithDerivativeU(_ n: Int, _ x: Measured<Double>) throws -> MeasuredPair<Double> {
    let n_ = try size(n, "n")
    var out: rm_measured_pair_out = rm_measured_pair_out()
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_chebyshev_u_with_derivative_u(n_, x.c, &out, &detail)
    try check(status, detail)
    return MeasuredPair(out)
}

public func chebyshevUWithDerivativeU(_ n: Int, _ x: Measured<Float>) throws -> MeasuredPair<Float> {
    let n_ = try size(n, "n")
    var out: rm_measured_pair_out_f32 = rm_measured_pair_out_f32()
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_chebyshev_u_with_derivative_f32_u(n_, x.c, &out, &detail)
    try check(status, detail)
    return MeasuredPair(out)
}

public func legendrePU(_ n: Int, _ x: Measured<Double>) throws -> MeasuredResult<Double> {
    let n_ = try size(n, "n")
    var out: rm_measured_out = rm_measured_out()
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_legendre_p_u(n_, x.c, &out, &detail)
    try check(status, detail)
    return MeasuredResult(out)
}

public func legendrePU(_ n: Int, _ x: Measured<Float>) throws -> MeasuredResult<Float> {
    let n_ = try size(n, "n")
    var out: rm_measured_out_f32 = rm_measured_out_f32()
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_legendre_p_f32_u(n_, x.c, &out, &detail)
    try check(status, detail)
    return MeasuredResult(out)
}

public func legendrePWithDerivativeU(_ n: Int, _ x: Measured<Double>) throws -> MeasuredPair<Double> {
    let n_ = try size(n, "n")
    var out: rm_measured_pair_out = rm_measured_pair_out()
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_legendre_p_with_derivative_u(n_, x.c, &out, &detail)
    try check(status, detail)
    return MeasuredPair(out)
}

public func legendrePWithDerivativeU(_ n: Int, _ x: Measured<Float>) throws -> MeasuredPair<Float> {
    let n_ = try size(n, "n")
    var out: rm_measured_pair_out_f32 = rm_measured_pair_out_f32()
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_legendre_p_with_derivative_f32_u(n_, x.c, &out, &detail)
    try check(status, detail)
    return MeasuredPair(out)
}

public func hermiteHU(_ n: Int, _ x: Measured<Double>) throws -> MeasuredResult<Double> {
    let n_ = try size(n, "n")
    var out: rm_measured_out = rm_measured_out()
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_hermite_h_u(n_, x.c, &out, &detail)
    try check(status, detail)
    return MeasuredResult(out)
}

public func hermiteHU(_ n: Int, _ x: Measured<Float>) throws -> MeasuredResult<Float> {
    let n_ = try size(n, "n")
    var out: rm_measured_out_f32 = rm_measured_out_f32()
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_hermite_h_f32_u(n_, x.c, &out, &detail)
    try check(status, detail)
    return MeasuredResult(out)
}

public func hermiteHWithDerivativeU(_ n: Int, _ x: Measured<Double>) throws -> MeasuredPair<Double> {
    let n_ = try size(n, "n")
    var out: rm_measured_pair_out = rm_measured_pair_out()
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_hermite_h_with_derivative_u(n_, x.c, &out, &detail)
    try check(status, detail)
    return MeasuredPair(out)
}

public func hermiteHWithDerivativeU(_ n: Int, _ x: Measured<Float>) throws -> MeasuredPair<Float> {
    let n_ = try size(n, "n")
    var out: rm_measured_pair_out_f32 = rm_measured_pair_out_f32()
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_hermite_h_with_derivative_f32_u(n_, x.c, &out, &detail)
    try check(status, detail)
    return MeasuredPair(out)
}

public func hermiteHeU(_ n: Int, _ x: Measured<Double>) throws -> MeasuredResult<Double> {
    let n_ = try size(n, "n")
    var out: rm_measured_out = rm_measured_out()
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_hermite_he_u(n_, x.c, &out, &detail)
    try check(status, detail)
    return MeasuredResult(out)
}

public func hermiteHeU(_ n: Int, _ x: Measured<Float>) throws -> MeasuredResult<Float> {
    let n_ = try size(n, "n")
    var out: rm_measured_out_f32 = rm_measured_out_f32()
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_hermite_he_f32_u(n_, x.c, &out, &detail)
    try check(status, detail)
    return MeasuredResult(out)
}

public func hermiteHeWithDerivativeU(_ n: Int, _ x: Measured<Double>) throws -> MeasuredPair<Double> {
    let n_ = try size(n, "n")
    var out: rm_measured_pair_out = rm_measured_pair_out()
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_hermite_he_with_derivative_u(n_, x.c, &out, &detail)
    try check(status, detail)
    return MeasuredPair(out)
}

public func hermiteHeWithDerivativeU(_ n: Int, _ x: Measured<Float>) throws -> MeasuredPair<Float> {
    let n_ = try size(n, "n")
    var out: rm_measured_pair_out_f32 = rm_measured_pair_out_f32()
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_hermite_he_with_derivative_f32_u(n_, x.c, &out, &detail)
    try check(status, detail)
    return MeasuredPair(out)
}

public func laguerreLU(_ n: Int, _ x: Measured<Double>) throws -> MeasuredResult<Double> {
    let n_ = try size(n, "n")
    var out: rm_measured_out = rm_measured_out()
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_laguerre_l_u(n_, x.c, &out, &detail)
    try check(status, detail)
    return MeasuredResult(out)
}

public func laguerreLU(_ n: Int, _ x: Measured<Float>) throws -> MeasuredResult<Float> {
    let n_ = try size(n, "n")
    var out: rm_measured_out_f32 = rm_measured_out_f32()
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_laguerre_l_f32_u(n_, x.c, &out, &detail)
    try check(status, detail)
    return MeasuredResult(out)
}

public func laguerreLWithDerivativeU(_ n: Int, _ x: Measured<Double>) throws -> MeasuredPair<Double> {
    let n_ = try size(n, "n")
    var out: rm_measured_pair_out = rm_measured_pair_out()
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_laguerre_l_with_derivative_u(n_, x.c, &out, &detail)
    try check(status, detail)
    return MeasuredPair(out)
}

public func laguerreLWithDerivativeU(_ n: Int, _ x: Measured<Float>) throws -> MeasuredPair<Float> {
    let n_ = try size(n, "n")
    var out: rm_measured_pair_out_f32 = rm_measured_pair_out_f32()
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_laguerre_l_with_derivative_f32_u(n_, x.c, &out, &detail)
    try check(status, detail)
    return MeasuredPair(out)
}

public func gegenbauerCU(_ n: Int, _ lambda: Measured<Double>, _ x: Measured<Double>) throws -> MeasuredResult<Double> {
    let n_ = try size(n, "n")
    var out: rm_measured_out = rm_measured_out()
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gegenbauer_c_u(n_, lambda.c, x.c, &out, &detail)
    try check(status, detail)
    return MeasuredResult(out)
}

public func gegenbauerCU(_ n: Int, _ lambda: Measured<Float>, _ x: Measured<Float>) throws -> MeasuredResult<Float> {
    let n_ = try size(n, "n")
    var out: rm_measured_out_f32 = rm_measured_out_f32()
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gegenbauer_c_f32_u(n_, lambda.c, x.c, &out, &detail)
    try check(status, detail)
    return MeasuredResult(out)
}

public func gegenbauerCWithDerivativeU(_ n: Int, _ lambda: Measured<Double>, _ x: Measured<Double>) throws -> MeasuredPair<Double> {
    let n_ = try size(n, "n")
    var out: rm_measured_pair_out = rm_measured_pair_out()
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gegenbauer_c_with_derivative_u(n_, lambda.c, x.c, &out, &detail)
    try check(status, detail)
    return MeasuredPair(out)
}

public func gegenbauerCWithDerivativeU(_ n: Int, _ lambda: Measured<Float>, _ x: Measured<Float>) throws -> MeasuredPair<Float> {
    let n_ = try size(n, "n")
    var out: rm_measured_pair_out_f32 = rm_measured_pair_out_f32()
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gegenbauer_c_with_derivative_f32_u(n_, lambda.c, x.c, &out, &detail)
    try check(status, detail)
    return MeasuredPair(out)
}

public func genLaguerreLU(_ n: Int, _ alpha: Measured<Double>, _ x: Measured<Double>) throws -> MeasuredResult<Double> {
    let n_ = try size(n, "n")
    var out: rm_measured_out = rm_measured_out()
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gen_laguerre_l_u(n_, alpha.c, x.c, &out, &detail)
    try check(status, detail)
    return MeasuredResult(out)
}

public func genLaguerreLU(_ n: Int, _ alpha: Measured<Float>, _ x: Measured<Float>) throws -> MeasuredResult<Float> {
    let n_ = try size(n, "n")
    var out: rm_measured_out_f32 = rm_measured_out_f32()
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gen_laguerre_l_f32_u(n_, alpha.c, x.c, &out, &detail)
    try check(status, detail)
    return MeasuredResult(out)
}

public func genLaguerreLWithDerivativeU(_ n: Int, _ alpha: Measured<Double>, _ x: Measured<Double>) throws -> MeasuredPair<Double> {
    let n_ = try size(n, "n")
    var out: rm_measured_pair_out = rm_measured_pair_out()
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gen_laguerre_l_with_derivative_u(n_, alpha.c, x.c, &out, &detail)
    try check(status, detail)
    return MeasuredPair(out)
}

public func genLaguerreLWithDerivativeU(_ n: Int, _ alpha: Measured<Float>, _ x: Measured<Float>) throws -> MeasuredPair<Float> {
    let n_ = try size(n, "n")
    var out: rm_measured_pair_out_f32 = rm_measured_pair_out_f32()
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_gen_laguerre_l_with_derivative_f32_u(n_, alpha.c, x.c, &out, &detail)
    try check(status, detail)
    return MeasuredPair(out)
}

public func jacobiPU(_ n: Int, _ alpha: Measured<Double>, _ beta: Measured<Double>, _ x: Measured<Double>) throws -> MeasuredResult<Double> {
    let n_ = try size(n, "n")
    var out: rm_measured_out = rm_measured_out()
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_jacobi_p_u(n_, alpha.c, beta.c, x.c, &out, &detail)
    try check(status, detail)
    return MeasuredResult(out)
}

public func jacobiPU(_ n: Int, _ alpha: Measured<Float>, _ beta: Measured<Float>, _ x: Measured<Float>) throws -> MeasuredResult<Float> {
    let n_ = try size(n, "n")
    var out: rm_measured_out_f32 = rm_measured_out_f32()
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_jacobi_p_f32_u(n_, alpha.c, beta.c, x.c, &out, &detail)
    try check(status, detail)
    return MeasuredResult(out)
}

public func jacobiPWithDerivativeU(_ n: Int, _ alpha: Measured<Double>, _ beta: Measured<Double>, _ x: Measured<Double>) throws -> MeasuredPair<Double> {
    let n_ = try size(n, "n")
    var out: rm_measured_pair_out = rm_measured_pair_out()
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_jacobi_p_with_derivative_u(n_, alpha.c, beta.c, x.c, &out, &detail)
    try check(status, detail)
    return MeasuredPair(out)
}

public func jacobiPWithDerivativeU(_ n: Int, _ alpha: Measured<Float>, _ beta: Measured<Float>, _ x: Measured<Float>) throws -> MeasuredPair<Float> {
    let n_ = try size(n, "n")
    var out: rm_measured_pair_out_f32 = rm_measured_pair_out_f32()
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_jacobi_p_with_derivative_f32_u(n_, alpha.c, beta.c, x.c, &out, &detail)
    try check(status, detail)
    return MeasuredPair(out)
}

public func recurrenceCoefficientsU(_ family: Family, _ k: Int, _ a: Measured<Double>, _ b: Measured<Double>) throws -> MeasuredPair<Double> {
    let k_ = try size(k, "k")
    var out: rm_measured_pair_out = rm_measured_pair_out()
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_recurrence_coefficients_u(family.rawValue, k_, a.c, b.c, &out, &detail)
    try check(status, detail)
    return MeasuredPair(out)
}

public func recurrenceCoefficientsU(_ family: Family, _ k: Int, _ a: Measured<Float>, _ b: Measured<Float>) throws -> MeasuredPair<Float> {
    let k_ = try size(k, "k")
    var out: rm_measured_pair_out_f32 = rm_measured_pair_out_f32()
    var detail = rm_orthopoly_error()
    let status = rm_orthopoly_recurrence_coefficients_f32_u(family.rawValue, k_, a.c, b.c, &out, &detail)
    try check(status, detail)
    return MeasuredPair(out)
}
