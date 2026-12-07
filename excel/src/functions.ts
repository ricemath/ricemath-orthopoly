import { OrthopolyError, STATUS } from "../../wasm/js/orthopoly.js";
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
  return call((): number[][] =>
    Array.from(engine().f64.chebyshevTAll(x, out.flat().length), (value: number): number[] => [
      value,
    ]),
  );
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

/** Count the cells of a range, counted row by row. */
function cells(range: number[][]): number {
  return range.flat().length;
}

/** Make a column from a result list. */
function column(values: ArrayLike<number>): number[][] {
  return Array.from(values, (value: number): number[] => [value]);
}

/** Make a two-column table from two result lists of equal length. */
function table(first: ArrayLike<number>, second: ArrayLike<number>): number[][] {
  return Array.from(first, (value: number, i: number): number[] => [value, second[i] ?? NaN]);
}

/** Reject two ranges of different size before the call. */
function same(first: number[][], second: number[][], name: string): void {
  if (cells(first) !== cells(second)) {
    throw new OrthopolyError(STATUS.LENGTH_MISMATCH, undefined, name, "ranges differ in size");
  }
}

/** Build a Gauss-Chebyshev rule as a two-column table. */
function rule(nodes: number[][], weights: number[][], build: "gaussChebyshevT" | "gaussChebyshevU") {
  return call((): number[][] => {
    same(nodes, weights, "weights");
    const result = engine().f64[build](cells(nodes));
    return table(result.nodes, result.weights);
  });
}

/** Rebuild recurrence coefficients of a discrete measure as a two-column table. */
function recurrence(
  nodes: number[][],
  weights: number[][],
  alpha: number[][],
  beta: number[][],
  method: "stieltjes" | "lanczos",
): number[][] {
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
export function stieltjes(
  nodes: number[][],
  weights: number[][],
  alpha: number[][],
  beta: number[][],
  work: number[][],
): number[][] {
  void work;
  return recurrence(nodes, weights, alpha, beta, "stieltjes");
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
export function lanczos(
  nodes: number[][],
  weights: number[][],
  alpha: number[][],
  beta: number[][],
  work: number[][],
): number[][] {
  void work;
  return recurrence(nodes, weights, alpha, beta, "lanczos");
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
  alpha: number[][],
  beta: number[][],
  nodes: number[][],
  weights: number[][],
  work: number[][],
): number[][] {
  void [nodes, weights, work];
  return call((): number[][] => {
    same(alpha, beta, "beta");
    const rule = engine().f64.gaussFromRecurrence(alpha.flat(), beta.flat());
    return table(rule.nodes, rule.weights);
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
export function jacobi_p_with_derivative(
  n: number,
  alpha: number,
  beta: number,
  x: number,
): number[][] {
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
