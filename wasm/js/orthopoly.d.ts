export declare const STATUS: {
  readonly OK: 0; readonly INVALID_INPUT: 1; readonly ORDER_TOO_LARGE: 2;
  readonly LENGTH_MISMATCH: 3; readonly EMPTY_SLICE: 4; readonly NO_CONVERGENCE: 5;
  readonly NULL_POINTER: 6; readonly PANIC: 7; readonly UNKNOWN_ERROR: 8;
  readonly UNKNOWN_FAMILY: 9; readonly UNKNOWN_ROUTINE: 100;
};
export declare class OrthopolyError extends Error {
  name: "OrthopolyError";
  status: number;
  code: string;
  input: string;
  reason: string;
  value: number;
  limit: number;
  constructor(status: number, code?: string, input?: string, reason?: string, value?: number, limit?: number);
}
export type Family =
  | { name: "legendre" | "chebyshevT" | "chebyshevU" | "hermiteH" | "hermiteHe" }
  | { name: "laguerre"; alpha: number }
  | { name: "gegenbauer"; lambda: number }
  | { name: "jacobi"; alpha: number; beta: number };
export interface Rule<A extends Float64Array | Float32Array> { nodes: A; weights: A; }
export interface Coefficients { alpha: number; beta: number; }
export interface CoefficientTable<A extends Float64Array | Float32Array> { alpha: A; beta: A; }
export interface Routines<A extends Float64Array | Float32Array> {
  legendreP(n: number, x: number): number;
  legendrePWithDerivative(n: number, x: number): [number, number];
  legendrePAll(x: number, count: number): A;
  chebyshevT(n: number, x: number): number;
  chebyshevTWithDerivative(n: number, x: number): [number, number];
  chebyshevTAll(x: number, count: number): A;
  chebyshevU(n: number, x: number): number;
  chebyshevUWithDerivative(n: number, x: number): [number, number];
  chebyshevUAll(x: number, count: number): A;
  hermiteH(n: number, x: number): number;
  hermiteHWithDerivative(n: number, x: number): [number, number];
  hermiteHAll(x: number, count: number): A;
  hermiteHe(n: number, x: number): number;
  hermiteHeWithDerivative(n: number, x: number): [number, number];
  hermiteHeAll(x: number, count: number): A;
  laguerreL(n: number, x: number): number;
  laguerreLWithDerivative(n: number, x: number): [number, number];
  laguerreLAll(x: number, count: number): A;
  genLaguerreL(n: number, alpha: number, x: number): number;
  genLaguerreLWithDerivative(n: number, alpha: number, x: number): [number, number];
  genLaguerreLAll(alpha: number, x: number, count: number): A;
  gegenbauerC(n: number, lambda: number, x: number): number;
  gegenbauerCWithDerivative(n: number, lambda: number, x: number): [number, number];
  gegenbauerCAll(lambda: number, x: number, count: number): A;
  jacobiP(n: number, alpha: number, beta: number, x: number): number;
  jacobiPWithDerivative(n: number, alpha: number, beta: number, x: number): [number, number];
  jacobiPAll(alpha: number, beta: number, x: number, count: number): A;
  familyCheck(family: Family): void;
  familySupport(family: Family): [number, number];
  familyIsSymmetric(family: Family): boolean;
  recurrenceCoefficients(family: Family, k: number): Coefficients;
  recurrenceTable(family: Family, count: number): CoefficientTable<A>;
  chebyshevSeries(coeffs: ArrayLike<number>, x: number): number;
  legendreSeries(coeffs: ArrayLike<number>, x: number): number;
  gaussLegendre(n: number): Rule<A>;
  gaussChebyshevT(n: number): Rule<A>;
  gaussChebyshevU(n: number): Rule<A>;
  gaussLobattoLegendre(n: number): Rule<A>;
  gaussRadauLegendre(n: number): Rule<A>;
  gaussHermite(n: number): Rule<A>;
  gaussHermiteE(n: number): Rule<A>;
  gaussLaguerre(n: number): Rule<A>;
  gaussGenLaguerre(alpha: number, n: number): Rule<A>;
  gaussGegenbauer(lambda: number, n: number): Rule<A>;
  gaussJacobi(alpha: number, beta: number, n: number): Rule<A>;
  gaussFromRecurrence(alpha: ArrayLike<number>, beta: ArrayLike<number>): Rule<A>;
  stieltjes(nodes: ArrayLike<number>, weights: ArrayLike<number>, count: number): CoefficientTable<A>;
  lanczos(nodes: ArrayLike<number>, weights: ArrayLike<number>, count: number): CoefficientTable<A>;
}
export interface Orthopoly {
  version: string;
  maxOrder: number;
  exports: WebAssembly.Exports;
  f64: Routines<Float64Array>;
  f32: Routines<Float32Array>;
}
/** File name of the module that the npm package ships next to orthopoly.js. */
export declare const WASM_FILE: "orthopoly.wasm";
/** With no argument, load the module packaged next to orthopoly.js. */
export declare function load(source?: BufferSource | WebAssembly.Module): Promise<Orthopoly>;
