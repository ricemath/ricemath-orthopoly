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
