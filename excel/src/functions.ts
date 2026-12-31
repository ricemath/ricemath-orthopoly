import { OrthopolyError, STATUS } from "../../wasm/js/orthopoly.js";
import type { Family } from "../../wasm/js/orthopoly.js";
import { call, degree, engine } from "./engine.ts";
/**
 * Evaluate the Chebyshev polynomial of the first kind.
 * @customfunction CHEBYSHEV_T
 * @param n Dimensionless integer degree, 0..MAX_ORDER.
 * @param x Finite dimensionless coordinate; outside [-1, 1] overflow is possible.
 * @returns Dimensionless polynomial value.
 */
export function chebyshev_t(n: number, x: number): number {
  return call((): number => engine().f64.chebyshevT(degree(n), x));
}
/**
 * Evaluate the first-kind polynomial and its derivative with respect to x.
 * @customfunction CHEBYSHEV_T_WITH_DERIVATIVE
 * @param n Dimensionless integer degree, 0..MAX_ORDER.
 * @param x Finite dimensionless coordinate; outside [-1, 1] overflow is possible.
 * @returns One dimensionless row in field order: value, derivative.
 */
export function chebyshev_t_with_derivative(n: number, x: number): number[][] {
  return call((): number[][] => [engine().f64.chebyshevTWithDerivative(degree(n), x)]);
}
/**
 * Evaluate consecutive first-kind degrees using the range size.
 * @customfunction CHEBYSHEV_T_ALL
 * @param x Finite dimensionless coordinate; outside [-1, 1] overflow is possible.
 * @param out Dimensionless range of 1..MAX_ORDER+1 cells, counted row by row.
 * @returns Dimensionless column of values for degrees 0..cell count minus one.
 */
export function chebyshev_t_all(x: number, out: number[][]): number[][] {
  return call((): number[][] => column(engine().f64.chebyshevTAll(x, cells(out))));
}
/**
 * Evaluate the Chebyshev polynomial of the second kind.
 * @customfunction CHEBYSHEV_U
 * @param n Dimensionless integer degree, 0..MAX_ORDER.
 * @param x Finite dimensionless coordinate; outside [-1, 1] overflow is possible.
 * @returns Dimensionless polynomial value.
 */
export function chebyshev_u(n: number, x: number): number {
  return call((): number => engine().f64.chebyshevU(degree(n), x));
}
type Rows = number[][];
const cells = (range: number[][]): number => range.flat().length;
const column = (values: ArrayLike<number>): number[][] =>
  Array.from(values, (value: number): number[] => [value]);
const table = (a: ArrayLike<number>, b: ArrayLike<number>): number[][] =>
  Array.from(a, (value: number, i: number): number[] => [value, b[i] ?? NaN]);
/** Reject two ranges of different size before the call. */
function same(first: number[][], second: number[][], name: string): void {
  if (cells(first) !== cells(second)) {
    throw new OrthopolyError(STATUS.LENGTH_MISMATCH, undefined, name, "ranges differ in size");
  }
}
function rule(nodes: Rows, weights: Rows, kind: "gaussChebyshevT" | "gaussChebyshevU"): Rows {
  return call((): number[][] => {
    same(nodes, weights, "weights");
    const result = engine().f64[kind](cells(nodes));
    return table(result.nodes, result.weights);
  });
}
function recurrence(a: number[][][], method: "stieltjes" | "lanczos"): number[][] {
  const [nodes = [], weights = [], alpha = [], beta = []] = a;
  return call((): number[][] => {
    same(nodes, weights, "weights");
    same(alpha, beta, "beta");
    const result = engine().f64[method](nodes.flat(), weights.flat(), cells(alpha));
    return table(result.alpha, result.beta);
  });
}
/**
 * Evaluate the second-kind polynomial and its derivative with respect to x.
 * @customfunction CHEBYSHEV_U_WITH_DERIVATIVE
 * @param n Dimensionless integer degree, 0..MAX_ORDER.
 * @param x Finite dimensionless coordinate; outside [-1, 1] overflow is possible.
 * @returns One dimensionless row in field order: value, derivative.
 */
export function chebyshev_u_with_derivative(n: number, x: number): number[][] {
  return call((): number[][] => [engine().f64.chebyshevUWithDerivative(degree(n), x)]);
}
/**
 * Evaluate consecutive second-kind degrees using the range size.
 * @customfunction CHEBYSHEV_U_ALL
 * @param x Finite dimensionless coordinate; outside [-1, 1] overflow is possible.
 * @param out Dimensionless range of 1..MAX_ORDER+1 cells, counted row by row.
 * @returns Dimensionless column of values for degrees 0..cell count minus one.
 */
export function chebyshev_u_all(x: number, out: number[][]): number[][] {
  return call((): number[][] => column(engine().f64.chebyshevUAll(x, cells(out))));
}
/**
 * Build the Gauss-Chebyshev first-kind rule with as many points as the range has cells.
 * @customfunction GAUSS_CHEBYSHEV_T
 * @param nodes Dimensionless range for the nodes; its cell count is the rule size.
 * @param weights Dimensionless range for the weights; same cell count as nodes.
 * @returns Two dimensionless columns in field order: nodes, weights.
 */
export function gauss_chebyshev_t(nodes: number[][], weights: number[][]): number[][] {
  return rule(nodes, weights, "gaussChebyshevT");
}
/**
 * Build the Gauss-Chebyshev second-kind rule with as many points as the range has cells.
 * @customfunction GAUSS_CHEBYSHEV_U
 * @param nodes Dimensionless range for the nodes; its cell count is the rule size.
 * @param weights Dimensionless range for the weights; same cell count as nodes.
 * @returns Two dimensionless columns in field order: nodes, weights.
 */
export function gauss_chebyshev_u(nodes: number[][], weights: number[][]): number[][] {
  return rule(nodes, weights, "gaussChebyshevU");
}
/**
 * Rebuild recurrence coefficients of a discrete measure by the Stieltjes procedure.
 * @customfunction STIELTJES
 * @param nodes Dimensionless range of the support points of the measure.
 * @param weights Dimensionless range of the point weights; same cell count as nodes.
 * @param alpha Dimensionless range for the alpha coefficients; its cell count is the output size.
 * @param beta Dimensionless range for the beta coefficients; same cell count as alpha.
 * @param work Unused scratch range, kept for the Rust argument list.
 * @returns Two dimensionless columns in field order: alpha, beta.
 */
export function stieltjes(nodes: Rows, weights: Rows, alpha: Rows, beta: Rows, work: Rows): Rows {
  return recurrence([nodes, weights, alpha, beta, work], "stieltjes");
}
/**
 * Rebuild recurrence coefficients of a discrete measure by the Lanczos procedure.
 * @customfunction LANCZOS
 * @param nodes Dimensionless range of the support points of the measure.
 * @param weights Dimensionless range of the point weights; same cell count as nodes.
 * @param alpha Dimensionless range for the alpha coefficients; its cell count is the output size.
 * @param beta Dimensionless range for the beta coefficients; same cell count as alpha.
 * @param work Unused scratch range, kept for the Rust argument list.
 * @returns Two dimensionless columns in field order: alpha, beta.
 */
export function lanczos(nodes: Rows, weights: Rows, alpha: Rows, beta: Rows, work: Rows): Rows {
  return recurrence([nodes, weights, alpha, beta, work], "lanczos");
}
/**
 * Evaluate the Gegenbauer polynomial.
 * @customfunction GEGENBAUER_C
 * @param n Dimensionless integer degree, 0..MAX_ORDER.
 * @param lambda Finite dimensionless parameter, greater than -1/2 and not zero.
 * @param x Finite dimensionless coordinate; outside [-1, 1] overflow is possible.
 * @returns Dimensionless polynomial value.
 */
export function gegenbauer_c(n: number, lambda: number, x: number): number {
  return call((): number => engine().f64.gegenbauerC(degree(n), lambda, x));
}
/**
 * Evaluate the Gegenbauer polynomial and its derivative with respect to x.
 * @customfunction GEGENBAUER_C_WITH_DERIVATIVE
 * @param n Dimensionless integer degree, 0..MAX_ORDER.
 * @param lambda Finite dimensionless parameter, greater than -1/2 and not zero.
 * @param x Finite dimensionless coordinate; outside [-1, 1] overflow is possible.
 * @returns One dimensionless row in field order: value, derivative.
 */
export function gegenbauer_c_with_derivative(n: number, lambda: number, x: number): number[][] {
  return call((): number[][] => [engine().f64.gegenbauerCWithDerivative(degree(n), lambda, x)]);
}
/**
 * Evaluate consecutive Gegenbauer degrees using the range size.
 * @customfunction GEGENBAUER_C_ALL
 * @param lambda Finite dimensionless parameter, greater than -1/2 and not zero.
 * @param x Finite dimensionless coordinate; outside [-1, 1] overflow is possible.
 * @param out Dimensionless range of 1..MAX_ORDER+1 cells, counted row by row.
 * @returns Dimensionless column of values for degrees 0..cell count minus one.
 */
export function gegenbauer_c_all(lambda: number, x: number, out: number[][]): number[][] {
  return call((): number[][] => column(engine().f64.gegenbauerCAll(lambda, x, cells(out))));
}
/**
 * Build a Gauss rule from recurrence coefficients by the Golub-Welsch method.
 * @customfunction GAUSS_FROM_RECURRENCE
 * @param alpha Dimensionless range of the alpha coefficients; its cell count is the rule size.
 * @param beta Dimensionless range of the beta coefficients; same cell count as alpha.
 * @param nodes Unused output range, kept for the Rust argument list.
 * @param weights Unused output range, kept for the Rust argument list.
 * @param work Unused scratch range, kept for the Rust argument list.
 * @returns Two dimensionless columns in field order: nodes, weights.
 */
export function gauss_from_recurrence(
  alpha: Rows,
  beta: Rows,
  nodes: Rows,
  weights: Rows,
  work: Rows,
): Rows {
  return call((): number[][] => {
    same(alpha, beta, "beta");
    same(nodes, weights, "weights");
    same(nodes, work, "work");
    const built = engine().f64.gaussFromRecurrence(alpha.flat(), beta.flat());
    return table(built.nodes, built.weights);
  });
}
/**
 * Evaluate the physicists' Hermite polynomial H_n.
 * @customfunction HERMITE_H
 * @param n Dimensionless integer degree, 0..MAX_ORDER.
 * @param x Finite dimensionless coordinate; overflow gives a signed infinity.
 * @returns Dimensionless polynomial value.
 */
export function hermite_h(n: number, x: number): number {
  return call((): number => engine().f64.hermiteH(degree(n), x));
}
/**
 * Evaluate H_n and its derivative with respect to x.
 * @customfunction HERMITE_H_WITH_DERIVATIVE
 * @param n Dimensionless integer degree, 0..MAX_ORDER.
 * @param x Finite dimensionless coordinate; overflow gives a signed infinity.
 * @returns One dimensionless row in field order: value, derivative.
 */
export function hermite_h_with_derivative(n: number, x: number): number[][] {
  return call((): number[][] => [engine().f64.hermiteHWithDerivative(degree(n), x)]);
}
/**
 * Evaluate consecutive physicists' Hermite degrees using the range size.
 * @customfunction HERMITE_H_ALL
 * @param x Finite dimensionless coordinate; overflow gives a signed infinity.
 * @param out Dimensionless range of 1..MAX_ORDER+1 cells, counted row by row.
 * @returns Dimensionless column of values for degrees 0..cell count minus one.
 */
export function hermite_h_all(x: number, out: number[][]): number[][] {
  return call((): number[][] => column(engine().f64.hermiteHAll(x, cells(out))));
}
/**
 * Evaluate the probabilists' Hermite polynomial He_n.
 * @customfunction HERMITE_HE
 * @param n Dimensionless integer degree, 0..MAX_ORDER.
 * @param x Finite dimensionless coordinate; overflow gives a signed infinity.
 * @returns Dimensionless polynomial value.
 */
export function hermite_he(n: number, x: number): number {
  return call((): number => engine().f64.hermiteHe(degree(n), x));
}
/**
 * Evaluate He_n and its derivative with respect to x.
 * @customfunction HERMITE_HE_WITH_DERIVATIVE
 * @param n Dimensionless integer degree, 0..MAX_ORDER.
 * @param x Finite dimensionless coordinate; overflow gives a signed infinity.
 * @returns One dimensionless row in field order: value, derivative.
 */
export function hermite_he_with_derivative(n: number, x: number): number[][] {
  return call((): number[][] => [engine().f64.hermiteHeWithDerivative(degree(n), x)]);
}
/**
 * Evaluate consecutive probabilists' Hermite degrees using the range size.
 * @customfunction HERMITE_HE_ALL
 * @param x Finite dimensionless coordinate; overflow gives a signed infinity.
 * @param out Dimensionless range of 1..MAX_ORDER+1 cells, counted row by row.
 * @returns Dimensionless column of values for degrees 0..cell count minus one.
 */
export function hermite_he_all(x: number, out: number[][]): number[][] {
  return call((): number[][] => column(engine().f64.hermiteHeAll(x, cells(out))));
}
/**
 * Evaluate the Jacobi polynomial.
 * @customfunction JACOBI_P
 * @param n Dimensionless integer degree, 0..MAX_ORDER.
 * @param alpha Finite dimensionless parameter, greater than -1.
 * @param beta Finite dimensionless parameter, greater than -1.
 * @param x Finite dimensionless coordinate; outside [-1, 1] overflow is possible.
 * @returns Dimensionless polynomial value.
 */
export function jacobi_p(n: number, alpha: number, beta: number, x: number): number {
  return call((): number => engine().f64.jacobiP(degree(n), alpha, beta, x));
}
/**
 * Evaluate the Jacobi polynomial and its derivative with respect to x.
 * @customfunction JACOBI_P_WITH_DERIVATIVE
 * @param n Dimensionless integer degree, 0..MAX_ORDER.
 * @param alpha Finite dimensionless parameter, greater than -1.
 * @param beta Finite dimensionless parameter, greater than -1.
 * @param x Finite dimensionless coordinate; outside [-1, 1] overflow is possible.
 * @returns One dimensionless row in field order: value, derivative.
 */
export function jacobi_p_with_derivative(n: number, alpha: number, beta: number, x: number): Rows {
  return call((): number[][] => [engine().f64.jacobiPWithDerivative(degree(n), alpha, beta, x)]);
}
/**
 * Evaluate consecutive Jacobi degrees using the range size.
 * @customfunction JACOBI_P_ALL
 * @param alpha Finite dimensionless parameter, greater than -1.
 * @param beta Finite dimensionless parameter, greater than -1.
 * @param x Finite dimensionless coordinate; outside [-1, 1] overflow is possible.
 * @param out Dimensionless range of 1..MAX_ORDER+1 cells, counted row by row.
 * @returns Dimensionless column of values for degrees 0..cell count minus one.
 */
export function jacobi_p_all(alpha: number, beta: number, x: number, out: number[][]): number[][] {
  return call((): number[][] => column(engine().f64.jacobiPAll(alpha, beta, x, cells(out))));
}
/**
 * Evaluate the Laguerre polynomial L_n.
 * @customfunction LAGUERRE_L
 * @param n Dimensionless integer degree, 0..MAX_ORDER.
 * @param x Finite dimensionless coordinate; negative x is accepted.
 * @returns Dimensionless polynomial value.
 */
export function laguerre_l(n: number, x: number): number {
  return call((): number => engine().f64.laguerreL(degree(n), x));
}
/**
 * Evaluate L_n and its derivative with respect to x.
 * @customfunction LAGUERRE_L_WITH_DERIVATIVE
 * @param n Dimensionless integer degree, 0..MAX_ORDER.
 * @param x Finite dimensionless coordinate; negative x is accepted.
 * @returns One dimensionless row in field order: value, derivative.
 */
export function laguerre_l_with_derivative(n: number, x: number): number[][] {
  return call((): number[][] => [engine().f64.laguerreLWithDerivative(degree(n), x)]);
}
/**
 * Evaluate consecutive Laguerre degrees using the range size.
 * @customfunction LAGUERRE_L_ALL
 * @param x Finite dimensionless coordinate; negative x is accepted.
 * @param out Dimensionless range of 1..MAX_ORDER+1 cells, counted row by row.
 * @returns Dimensionless column of values for degrees 0..cell count minus one.
 */
export function laguerre_l_all(x: number, out: Rows): Rows {
  return call((): Rows => column(engine().f64.laguerreLAll(x, cells(out))));
}
/**
 * Evaluate the generalized Laguerre polynomial.
 * @customfunction GEN_LAGUERRE_L
 * @param n Dimensionless integer degree, 0..MAX_ORDER.
 * @param alpha Finite dimensionless parameter, greater than -1.
 * @param x Finite dimensionless coordinate; negative x is accepted.
 * @returns Dimensionless polynomial value.
 */
export function gen_laguerre_l(n: number, alpha: number, x: number): number {
  return call((): number => engine().f64.genLaguerreL(degree(n), alpha, x));
}
/**
 * Evaluate the generalized Laguerre polynomial and its derivative with respect to x.
 * @customfunction GEN_LAGUERRE_L_WITH_DERIVATIVE
 * @param n Dimensionless integer degree, 0..MAX_ORDER.
 * @param alpha Finite dimensionless parameter, greater than -1.
 * @param x Finite dimensionless coordinate; negative x is accepted.
 * @returns One dimensionless row in field order: value, derivative.
 */
export function gen_laguerre_l_with_derivative(n: number, alpha: number, x: number): Rows {
  return call((): Rows => [engine().f64.genLaguerreLWithDerivative(degree(n), alpha, x)]);
}
/**
 * Evaluate consecutive generalized Laguerre degrees using the range size.
 * @customfunction GEN_LAGUERRE_L_ALL
 * @param alpha Finite dimensionless parameter, greater than -1.
 * @param x Finite dimensionless coordinate; negative x is accepted.
 * @param out Dimensionless range of 1..MAX_ORDER+1 cells, counted row by row.
 * @returns Dimensionless column of values for degrees 0..cell count minus one.
 */
export function gen_laguerre_l_all(alpha: number, x: number, out: Rows): Rows {
  return call((): Rows => column(engine().f64.genLaguerreLAll(alpha, x, cells(out))));
}
/**
 * Evaluate the Legendre polynomial.
 * @customfunction LEGENDRE_P
 * @param n Dimensionless integer degree, 0..MAX_ORDER.
 * @param x Finite dimensionless coordinate; outside [-1, 1] overflow is possible.
 * @returns Dimensionless polynomial value.
 */
export function legendre_p(n: number, x: number): number {
  return call((): number => engine().f64.legendreP(degree(n), x));
}
/**
 * Evaluate the Legendre polynomial and its derivative with respect to x.
 * @customfunction LEGENDRE_P_WITH_DERIVATIVE
 * @param n Dimensionless integer degree, 0..MAX_ORDER.
 * @param x Finite dimensionless coordinate; outside [-1, 1] overflow is possible.
 * @returns One dimensionless row in field order: value, derivative.
 */
export function legendre_p_with_derivative(n: number, x: number): Rows {
  return call((): Rows => [engine().f64.legendrePWithDerivative(degree(n), x)]);
}
/**
 * Evaluate consecutive Legendre degrees using the range size.
 * @customfunction LEGENDRE_P_ALL
 * @param x Finite dimensionless coordinate; outside [-1, 1] overflow is possible.
 * @param out Dimensionless range of 1..MAX_ORDER+1 cells, counted row by row.
 * @returns Dimensionless column of values for degrees 0..cell count minus one.
 */
export function legendre_p_all(x: number, out: Rows): Rows {
  return call((): Rows => column(engine().f64.legendrePAll(x, cells(out))));
}
type Make = (n: number) => { nodes: ArrayLike<number>; weights: ArrayLike<number> };
/** Build a rule; each given range has as many cells as the nodes range. */
function gauss(nodes: Rows, weights: Rows, work: Rows | undefined, make: Make): Rows {
  return call((): Rows => {
    same(nodes, weights, "weights");
    if (work) same(nodes, work, "work");
    const result = make(cells(nodes));
    return table(result.nodes, result.weights);
  });
}
/**
 * Build the Gauss-Legendre rule with as many points as the range has cells.
 * @customfunction GAUSS_LEGENDRE
 * @param nodes Dimensionless range for the nodes; its cell count is the rule size.
 * @param weights Dimensionless range for the weights; same cell count as nodes.
 * @returns Two dimensionless columns in field order: nodes, weights.
 */
export function gauss_legendre(nodes: Rows, weights: Rows): Rows {
  return gauss(nodes, weights, undefined, (n: number) => engine().f64.gaussLegendre(n));
}
/**
 * Build the Gauss-Lobatto-Legendre rule with as many points as the range has cells.
 * @customfunction GAUSS_LOBATTO_LEGENDRE
 * @param nodes Dimensionless range for the nodes; its cell count is the rule size.
 * @param weights Dimensionless range for the weights; same cell count as nodes.
 * @returns Two dimensionless columns in field order: nodes, weights.
 */
export function gauss_lobatto_legendre(nodes: Rows, weights: Rows): Rows {
  return gauss(nodes, weights, undefined, (n: number) => engine().f64.gaussLobattoLegendre(n));
}
/**
 * Build the Gauss-Radau-Legendre rule with as many points as the range has cells.
 * @customfunction GAUSS_RADAU_LEGENDRE
 * @param nodes Dimensionless range for the nodes; its cell count is the rule size.
 * @param weights Dimensionless range for the weights; same cell count as nodes.
 * @returns Two dimensionless columns in field order: nodes, weights.
 */
export function gauss_radau_legendre(nodes: Rows, weights: Rows): Rows {
  return gauss(nodes, weights, undefined, (n: number) => engine().f64.gaussRadauLegendre(n));
}
const simple = ["legendre", "chebyshevT", "chebyshevU", "hermiteH", "hermiteHe"] as const;
/** Turn the family number of the wrapper's table (0..7) and its parameters into a family. */
function family(code: number, a: number, b: number): Family {
  const name = simple[code];
  if (name) return { name };
  if (code === 5) return { name: "laguerre", alpha: a };
  if (code === 6) return { name: "gegenbauer", lambda: a };
  if (code === 7) return { name: "jacobi", alpha: a, beta: b };
  throw new OrthopolyError(STATUS.UNKNOWN_FAMILY, undefined, "family", "unknown family number");
}
/**
 * Check that the parameters of an orthogonal family are valid.
 * @customfunction FAMILY_CHECK
 * @param code Family number: 0 Legendre, 1 Chebyshev T, 2 Chebyshev U, 3 Hermite H, 4 Hermite He, 5 Laguerre, 6 Gegenbauer, 7 Jacobi.
 * @param a Optional dimensionless first parameter: alpha (5, 7) or lambda (6).
 * @param b Optional dimensionless beta of Jacobi.
 * @returns Dimensionless 1 when valid; an Excel error otherwise.
 */
export function family_check(code: number, a = 0, b = 0): number {
  return call((): number => {
    engine().f64.familyCheck(family(code, a, b));
    return 1;
  });
}
/**
 * Check whether the weight of an orthogonal family is symmetric about zero.
 * @customfunction FAMILY_IS_SYMMETRIC
 * @param code Family number: 0 Legendre, 1 Chebyshev T, 2 Chebyshev U, 3 Hermite H, 4 Hermite He, 5 Laguerre, 6 Gegenbauer, 7 Jacobi.
 * @param a Optional dimensionless first parameter: alpha (5, 7) or lambda (6).
 * @param b Optional dimensionless beta of Jacobi.
 * @returns Dimensionless 1 for a symmetric weight, 0 otherwise.
 */
export function family_is_symmetric(code: number, a = 0, b = 0): number {
  return call((): number => Number(engine().f64.familyIsSymmetric(family(code, a, b))));
}
/**
 * Give the monic recurrence coefficients of one orthogonal family.
 * @customfunction RECURRENCE_COEFFICIENTS
 * @param code Family number: 0 Legendre, 1 Chebyshev T, 2 Chebyshev U, 3 Hermite H, 4 Hermite He, 5 Laguerre, 6 Gegenbauer, 7 Jacobi.
 * @param k Dimensionless integer index, 0..MAX_ORDER.
 * @param a Optional dimensionless first parameter: alpha (5, 7) or lambda (6).
 * @param b Optional dimensionless beta of Jacobi.
 * @returns One dimensionless row in field order: alpha, beta.
 */
export function recurrence_coefficients(code: number, k: number, a = 0, b = 0): Rows {
  return call((): Rows => {
    const c = engine().f64.recurrenceCoefficients(family(code, a, b), k);
    return [[c.alpha, c.beta]];
  });
}
/**
 * Give the monic recurrence coefficients of one family for indices 0 to the range size minus one.
 * @customfunction RECURRENCE_TABLE
 * @param code Family number: 0 Legendre, 1 Chebyshev T, 2 Chebyshev U, 3 Hermite H, 4 Hermite He, 5 Laguerre, 6 Gegenbauer, 7 Jacobi.
 * @param alpha Dimensionless range for the alpha coefficients; its cell count is the table size.
 * @param beta Dimensionless range for the beta coefficients; same cell count as alpha.
 * @param a Optional dimensionless first parameter: alpha (5, 7) or lambda (6).
 * @param b Optional dimensionless beta of Jacobi.
 * @returns Two dimensionless columns in field order: alpha, beta.
 */
export function recurrence_table(code: number, alpha: Rows, beta: Rows, a = 0, b = 0): Rows {
  return call((): Rows => {
    same(alpha, beta, "beta");
    const result = engine().f64.recurrenceTable(family(code, a, b), cells(alpha));
    return table(result.alpha, result.beta);
  });
}
/**
 * Build the Gauss-Hermite rule (weight exp(-x^2)) with as many points as the range has cells.
 * @customfunction GAUSS_HERMITE
 * @param nodes Dimensionless range for the nodes; its cell count is the rule size.
 * @param weights Dimensionless range for the weights; same cell count as nodes.
 * @param work Dimensionless scratch range; same cell count as nodes.
 * @returns Two dimensionless columns in field order: nodes, weights.
 */
export function gauss_hermite(nodes: Rows, weights: Rows, work: Rows): Rows {
  return gauss(nodes, weights, work, (n: number) => engine().f64.gaussHermite(n));
}
/**
 * Build the probabilists' Gauss-Hermite rule with as many points as the range has cells.
 * @customfunction GAUSS_HERMITE_E
 * @param nodes Dimensionless range for the nodes; its cell count is the rule size.
 * @param weights Dimensionless range for the weights; same cell count as nodes.
 * @param work Dimensionless scratch range; same cell count as nodes.
 * @returns Two dimensionless columns in field order: nodes, weights.
 */
export function gauss_hermite_e(nodes: Rows, weights: Rows, work: Rows): Rows {
  return gauss(nodes, weights, work, (n: number) => engine().f64.gaussHermiteE(n));
}
/**
 * Build the Gauss-Laguerre rule with as many points as the range has cells.
 * @customfunction GAUSS_LAGUERRE
 * @param nodes Dimensionless range for the nodes; its cell count is the rule size.
 * @param weights Dimensionless range for the weights; same cell count as nodes.
 * @param work Dimensionless scratch range; same cell count as nodes.
 * @returns Two dimensionless columns in field order: nodes, weights.
 */
export function gauss_laguerre(nodes: Rows, weights: Rows, work: Rows): Rows {
  return gauss(nodes, weights, work, (n: number) => engine().f64.gaussLaguerre(n));
}
/**
 * Build the generalized Gauss-Laguerre rule with as many points as the range has cells.
 * @customfunction GAUSS_GEN_LAGUERRE
 * @param alpha Finite dimensionless parameter, greater than -1.
 * @param nodes Dimensionless range for the nodes; its cell count is the rule size.
 * @param weights Dimensionless range for the weights; same cell count as nodes.
 * @param work Dimensionless scratch range; same cell count as nodes.
 * @returns Two dimensionless columns in field order: nodes, weights.
 */
export function gauss_gen_laguerre(alpha: number, nodes: Rows, weights: Rows, work: Rows): Rows {
  return gauss(nodes, weights, work, (n: number) => engine().f64.gaussGenLaguerre(alpha, n));
}
/**
 * Build the Gauss-Gegenbauer rule with as many points as the range has cells.
 * @customfunction GAUSS_GEGENBAUER
 * @param lambda Finite dimensionless parameter, greater than -1/2 and not zero.
 * @param nodes Dimensionless range for the nodes; its cell count is the rule size.
 * @param weights Dimensionless range for the weights; same cell count as nodes.
 * @param work Dimensionless scratch range; same cell count as nodes.
 * @returns Two dimensionless columns in field order: nodes, weights.
 */
export function gauss_gegenbauer(lambda: number, nodes: Rows, weights: Rows, work: Rows): Rows {
  return gauss(nodes, weights, work, (n: number) => engine().f64.gaussGegenbauer(lambda, n));
}
/**
 * Build the Gauss-Jacobi rule with as many points as the range has cells.
 * @customfunction GAUSS_JACOBI
 * @param alpha Finite dimensionless parameter, greater than -1.
 * @param beta Finite dimensionless parameter, greater than -1.
 * @param nodes Dimensionless range for the nodes; its cell count is the rule size.
 * @param weights Dimensionless range for the weights; same cell count as nodes.
 * @param work Dimensionless scratch range; same cell count as nodes.
 * @returns Two dimensionless columns in field order: nodes, weights.
 */
export function gauss_jacobi(
  alpha: number,
  beta: number,
  nodes: Rows,
  weights: Rows,
  work: Rows,
): Rows {
  return gauss(nodes, weights, work, (n: number) => engine().f64.gaussJacobi(alpha, beta, n));
}
/**
 * Sum a Chebyshev series.
 * @customfunction CHEBYSHEV_SERIES
 * @param coeffs Dimensionless range of coefficients, counted row by row, at least one cell.
 * @param x Finite dimensionless coordinate.
 * @returns Dimensionless sum of the series.
 */
export function chebyshev_series(coeffs: Rows, x: number): number {
  return call((): number => engine().f64.chebyshevSeries(coeffs.flat(), x));
}
/**
 * Sum a Legendre series.
 * @customfunction LEGENDRE_SERIES
 * @param coeffs Dimensionless range of coefficients, counted row by row, at least one cell.
 * @param x Finite dimensionless coordinate.
 * @returns Dimensionless sum of the series.
 */
export function legendre_series(coeffs: Rows, x: number): number {
  return call((): number => engine().f64.legendreSeries(coeffs.flat(), x));
}
