// @generated number-form sections: tools/gen_wasm_number_forms.py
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
export interface Measured { value: number; stdDev: number; }
export type MeasuredInput = number | Measured;
export interface MeasuredWarning { kind: "near_limit"; input: string; message: string; }
export interface MeasuredResult { value: number; stdDev: number; gradient: number[]; warnings: MeasuredWarning[]; }
export interface MeasuredPair extends Array<MeasuredResult | null> {
  0: MeasuredResult | null; 1: MeasuredResult | null;
  warnings: MeasuredWarning[];
  unavailable: { output: "value" | "derivative"; reason: string }[];
}
export type MeasuredFamily =
  | { name: "laguerre"; alpha: MeasuredInput }
  | { name: "gegenbauer"; lambda: MeasuredInput }
  | { name: "jacobi"; alpha: MeasuredInput; beta: MeasuredInput };
export interface MeasuredCoefficients { alpha: MeasuredResult | null; beta: MeasuredResult | null; }
export interface AssocOptions { phase?: "condonShortley" | "omitted"; }
export interface ZernikeOptions { norm?: "unit" | "orthonormal"; }
export interface WavefrontOptions extends ZernikeOptions { order?: "osa" | "noll"; }
export interface ValueSlope { value: number; dtheta: number; }
export interface RadialValue { value: number; derivative: number; }
export interface ZernikeGradient { value: number; dx: number; dy: number; }
export interface Complex { re: number; im: number; }
export interface RadialOrders { n: number; m: number; }
export interface Routines<A extends Float64Array | Float32Array> extends NumberForms {
  legendreP(n: number, x: number): number;
  legendreP(n: number, x: MeasuredInput): MeasuredResult;
  legendrePWithDerivative(n: number, x: number): [number, number];
  legendrePWithDerivative(n: number, x: MeasuredInput): MeasuredPair;
  legendrePAll(x: number, count: number): A;
  chebyshevT(n: number, x: number): number;
  chebyshevT(n: number, x: MeasuredInput): MeasuredResult;
  chebyshevTWithDerivative(n: number, x: number): [number, number];
  chebyshevTWithDerivative(n: number, x: MeasuredInput): MeasuredPair;
  chebyshevTAll(x: number, count: number): A;
  chebyshevU(n: number, x: number): number;
  chebyshevU(n: number, x: MeasuredInput): MeasuredResult;
  chebyshevUWithDerivative(n: number, x: number): [number, number];
  chebyshevUWithDerivative(n: number, x: MeasuredInput): MeasuredPair;
  chebyshevUAll(x: number, count: number): A;
  hermiteH(n: number, x: number): number;
  hermiteH(n: number, x: MeasuredInput): MeasuredResult;
  hermiteHWithDerivative(n: number, x: number): [number, number];
  hermiteHWithDerivative(n: number, x: MeasuredInput): MeasuredPair;
  hermiteHAll(x: number, count: number): A;
  hermiteHe(n: number, x: number): number;
  hermiteHe(n: number, x: MeasuredInput): MeasuredResult;
  hermiteHeWithDerivative(n: number, x: number): [number, number];
  hermiteHeWithDerivative(n: number, x: MeasuredInput): MeasuredPair;
  hermiteHeAll(x: number, count: number): A;
  laguerreL(n: number, x: number): number;
  laguerreL(n: number, x: MeasuredInput): MeasuredResult;
  laguerreLWithDerivative(n: number, x: number): [number, number];
  laguerreLWithDerivative(n: number, x: MeasuredInput): MeasuredPair;
  laguerreLAll(x: number, count: number): A;
  genLaguerreL(n: number, alpha: number, x: number): number;
  genLaguerreL(n: number, alpha: MeasuredInput, x: MeasuredInput): MeasuredResult;
  genLaguerreLWithDerivative(n: number, alpha: number, x: number): [number, number];
  genLaguerreLWithDerivative(n: number, alpha: MeasuredInput, x: MeasuredInput): MeasuredPair;
  genLaguerreLAll(alpha: number, x: number, count: number): A;
  gegenbauerC(n: number, lambda: number, x: number): number;
  gegenbauerC(n: number, lambda: MeasuredInput, x: MeasuredInput): MeasuredResult;
  gegenbauerCWithDerivative(n: number, lambda: number, x: number): [number, number];
  gegenbauerCWithDerivative(n: number, lambda: MeasuredInput, x: MeasuredInput): MeasuredPair;
  gegenbauerCAll(lambda: number, x: number, count: number): A;
  jacobiP(n: number, alpha: number, beta: number, x: number): number;
  jacobiP(n: number, alpha: MeasuredInput, beta: MeasuredInput, x: MeasuredInput): MeasuredResult;
  jacobiPWithDerivative(n: number, alpha: number, beta: number, x: number): [number, number];
  jacobiPWithDerivative(n: number, alpha: MeasuredInput, beta: MeasuredInput, x: MeasuredInput): MeasuredPair;
  jacobiPAll(alpha: number, beta: number, x: number, count: number): A;
  familyCheck(family: Family): void;
  familySupport(family: Family): [number, number];
  familyIsSymmetric(family: Family): boolean;
  recurrenceCoefficients(family: Family, k: number): Coefficients;
  recurrenceCoefficients(family: MeasuredFamily, k: number): MeasuredCoefficients;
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
  assocLegendreP(l: number, m: number, x: number, options?: AssocOptions): number;
  assocLegendrePWithDtheta(l: number, m: number, theta: number, options?: AssocOptions): ValueSlope;
  assocLegendrePAll(lmax: number, x: number, options?: AssocOptions): A;
  assocLegendrePOrthonormal(l: number, m: number, x: number, options?: AssocOptions): number;
  assocLegendrePOrthonormalWithDtheta(l: number, m: number, theta: number, options?: AssocOptions): ValueSlope;
  assocLegendrePOrthonormalAll(lmax: number, x: number, options?: AssocOptions): A;
  assocLegendrePSchmidt(l: number, m: number, x: number, options?: AssocOptions): number;
  assocLegendrePSchmidtWithDtheta(l: number, m: number, theta: number, options?: AssocOptions): ValueSlope;
  assocLegendrePSchmidtAll(lmax: number, x: number, options?: AssocOptions): A;
  complexSphericalHarmonic(l: number, m: number, theta: number, phi: number, options?: AssocOptions): Complex;
  realSphericalHarmonic(l: number, m: number, theta: number, phi: number, options?: AssocOptions): number;
  zernikeRadial(n: number, m: number, rho: number): number;
  zernikeRadialWithDerivative(n: number, m: number, rho: number): RadialValue;
  zernike(n: number, m: number, rho: number, theta: number, options?: ZernikeOptions): number;
  zernikeWithGradient(n: number, m: number, x: number, y: number, options?: ZernikeOptions): ZernikeGradient;
  zernikeWavefront(coeffs: ArrayLike<number>, rho: number, theta: number, options?: WavefrontOptions): number;
  zernikeWavefrontWithGradient(coeffs: ArrayLike<number>, x: number, y: number, options?: WavefrontOptions): ZernikeGradient;
  zernikeFit(xs: ArrayLike<number>, ys: ArrayLike<number>, values: ArrayLike<number>, ncoeffs: number, options?: WavefrontOptions): A;
  zernikeFitWorkLen(ncoeffs: number): number;
  zernikeRms(coeffs: ArrayLike<number>, options?: WavefrontOptions): number;
  zernikeRmsTotal(coeffs: ArrayLike<number>, options?: WavefrontOptions): number;
  zernikeOsaToNm(j: number): RadialOrders;
  zernikeNollToNm(j: number): RadialOrders;
  zernikeNmToOsa(n: number, m: number): number;
  zernikeNmToNoll(n: number, m: number): number;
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

// BEGIN GENERATED NUMBER FORMS
export type ExactInput = bigint | { num: bigint; den: bigint };
export interface NumberForms {
  assocLegendrePF32(l: number, m: number, x: number, options?: AssocOptions): number;
  assocLegendrePRatio(l: number, m: number, x: ExactInput, options?: AssocOptions): number;
  assocLegendrePOrthonormalF32(l: number, m: number, x: number, options?: AssocOptions): number;
  assocLegendrePOrthonormalRatio(l: number, m: number, x: ExactInput, options?: AssocOptions): number;
  assocLegendrePSchmidtF32(l: number, m: number, x: number, options?: AssocOptions): number;
  assocLegendrePSchmidtRatio(l: number, m: number, x: ExactInput, options?: AssocOptions): number;
  assocLegendrePWithDthetaF32(l: number, m: number, theta: number, options?: AssocOptions): ValueSlope;
  assocLegendrePWithDthetaRatio(l: number, m: number, theta: ExactInput, options?: AssocOptions): ValueSlope;
  assocLegendrePOrthonormalWithDthetaF32(l: number, m: number, theta: number, options?: AssocOptions): ValueSlope;
  assocLegendrePOrthonormalWithDthetaRatio(l: number, m: number, theta: ExactInput, options?: AssocOptions): ValueSlope;
  assocLegendrePSchmidtWithDthetaF32(l: number, m: number, theta: number, options?: AssocOptions): ValueSlope;
  assocLegendrePSchmidtWithDthetaRatio(l: number, m: number, theta: ExactInput, options?: AssocOptions): ValueSlope;
  assocLegendrePAllF32(lmax: number, x: number, options?: AssocOptions): Float32Array;
  assocLegendrePOrthonormalAllF32(lmax: number, x: number, options?: AssocOptions): Float32Array;
  assocLegendrePSchmidtAllF32(lmax: number, x: number, options?: AssocOptions): Float32Array;
  complexSphericalHarmonicF32(l: number, m: number, theta: number, phi: number, options?: AssocOptions): Complex;
  complexSphericalHarmonicRatio(l: number, m: number, theta: ExactInput, phi: ExactInput, options?: AssocOptions): Complex;
  realSphericalHarmonicF32(l: number, m: number, theta: number, phi: number, options?: AssocOptions): number;
  realSphericalHarmonicRatio(l: number, m: number, theta: ExactInput, phi: ExactInput, options?: AssocOptions): number;
  chebyshevTF32(n: number, x: number): number;
  chebyshevTRatio(n: number, x: ExactInput): number;
  chebyshevTWithDerivativeF32(n: number, x: number): [number, number];
  chebyshevTWithDerivativeRatio(n: number, x: ExactInput): [number, number];
  chebyshevTAllF32(x: number, count: number): Float32Array;
  chebyshevUF32(n: number, x: number): number;
  chebyshevURatio(n: number, x: ExactInput): number;
  chebyshevUWithDerivativeF32(n: number, x: number): [number, number];
  chebyshevUWithDerivativeRatio(n: number, x: ExactInput): [number, number];
  chebyshevUAllF32(x: number, count: number): Float32Array;
  stieltjesF32(nodes: ArrayLike<number>, weights: ArrayLike<number>, count: number): CoefficientTable<Float32Array>;
  lanczosF32(nodes: ArrayLike<number>, weights: ArrayLike<number>, count: number): CoefficientTable<Float32Array>;
  gaussChebyshevTF32(n: number): Rule<Float32Array>;
  gaussChebyshevUF32(n: number): Rule<Float32Array>;
  gaussHermiteF32(n: number): Rule<Float32Array>;
  gaussHermiteEF32(n: number): Rule<Float32Array>;
  gaussLaguerreF32(n: number): Rule<Float32Array>;
  gaussGenLaguerreF32(alpha: number, n: number): Rule<Float32Array>;
  gaussGegenbauerF32(lambda: number, n: number): Rule<Float32Array>;
  gaussJacobiF32(alpha: number, beta: number, n: number): Rule<Float32Array>;
  gaussLegendreF32(n: number): Rule<Float32Array>;
  gaussLobattoLegendreF32(n: number): Rule<Float32Array>;
  gaussRadauLegendreF32(n: number): Rule<Float32Array>;
  gegenbauerCF32(n: number, lambda: number, x: number): number;
  gegenbauerCRatio(n: number, lambda: ExactInput, x: ExactInput): number;
  gegenbauerCWithDerivativeF32(n: number, lambda: number, x: number): [number, number];
  gegenbauerCWithDerivativeRatio(n: number, lambda: ExactInput, x: ExactInput): [number, number];
  gegenbauerCAllF32(lambda: number, x: number, count: number): Float32Array;
  gaussFromRecurrenceF32(alpha: ArrayLike<number>, beta: ArrayLike<number>): Rule<Float32Array>;
  hermiteHF32(n: number, x: number): number;
  hermiteHRatio(n: number, x: ExactInput): number;
  hermiteHWithDerivativeF32(n: number, x: number): [number, number];
  hermiteHWithDerivativeRatio(n: number, x: ExactInput): [number, number];
  hermiteHAllF32(x: number, count: number): Float32Array;
  hermiteHeF32(n: number, x: number): number;
  hermiteHeRatio(n: number, x: ExactInput): number;
  hermiteHeWithDerivativeF32(n: number, x: number): [number, number];
  hermiteHeWithDerivativeRatio(n: number, x: ExactInput): [number, number];
  hermiteHeAllF32(x: number, count: number): Float32Array;
  jacobiPF32(n: number, alpha: number, beta: number, x: number): number;
  jacobiPRatio(n: number, alpha: ExactInput, beta: ExactInput, x: ExactInput): number;
  jacobiPWithDerivativeF32(n: number, alpha: number, beta: number, x: number): [number, number];
  jacobiPWithDerivativeRatio(n: number, alpha: ExactInput, beta: ExactInput, x: ExactInput): [number, number];
  jacobiPAllF32(alpha: number, beta: number, x: number, count: number): Float32Array;
  laguerreLF32(n: number, x: number): number;
  laguerreLRatio(n: number, x: ExactInput): number;
  laguerreLWithDerivativeF32(n: number, x: number): [number, number];
  laguerreLWithDerivativeRatio(n: number, x: ExactInput): [number, number];
  laguerreLAllF32(x: number, count: number): Float32Array;
  genLaguerreLF32(n: number, alpha: number, x: number): number;
  genLaguerreLRatio(n: number, alpha: ExactInput, x: ExactInput): number;
  genLaguerreLWithDerivativeF32(n: number, alpha: number, x: number): [number, number];
  genLaguerreLWithDerivativeRatio(n: number, alpha: ExactInput, x: ExactInput): [number, number];
  genLaguerreLAllF32(alpha: number, x: number, count: number): Float32Array;
  legendrePF32(n: number, x: number): number;
  legendrePRatio(n: number, x: ExactInput): number;
  legendrePWithDerivativeF32(n: number, x: number): [number, number];
  legendrePWithDerivativeRatio(n: number, x: ExactInput): [number, number];
  legendrePAllF32(x: number, count: number): Float32Array;
  recurrenceCoefficientsF32(family: Family, k: number): Coefficients;
  recurrenceTableF32(family: Family, count: number): CoefficientTable<Float32Array>;
  chebyshevSeriesF32(coeffs: ArrayLike<number>, x: number): number;
  chebyshevSeriesRatio(coeffs: ArrayLike<ExactInput>, x: ExactInput): number;
  legendreSeriesF32(coeffs: ArrayLike<number>, x: number): number;
  legendreSeriesRatio(coeffs: ArrayLike<ExactInput>, x: ExactInput): number;
  zernikeRadialF32(n: number, m: number, rho: number): number;
  zernikeRadialRatio(n: number, m: number, rho: ExactInput): number;
  zernikeRadialWithDerivativeF32(n: number, m: number, rho: number): RadialValue;
  zernikeRadialWithDerivativeRatio(n: number, m: number, rho: ExactInput): RadialValue;
  zernikeF32(n: number, m: number, rho: number, theta: number, options?: ZernikeOptions): number;
  zernikeRatio(n: number, m: number, rho: ExactInput, theta: ExactInput, options?: ZernikeOptions): number;
  zernikeWithGradientF32(n: number, m: number, x: number, y: number, options?: ZernikeOptions): ZernikeGradient;
  zernikeWithGradientRatio(n: number, m: number, x: ExactInput, y: ExactInput, options?: ZernikeOptions): ZernikeGradient;
  zernikeWavefrontF32(coeffs: ArrayLike<number>, rho: number, theta: number, options?: WavefrontOptions): number;
  zernikeWavefrontRatio(coeffs: ArrayLike<ExactInput>, rho: ExactInput, theta: ExactInput, options?: WavefrontOptions): number;
  zernikeWavefrontWithGradientF32(coeffs: ArrayLike<number>, x: number, y: number, options?: WavefrontOptions): ZernikeGradient;
  zernikeWavefrontWithGradientRatio(coeffs: ArrayLike<ExactInput>, x: ExactInput, y: ExactInput, options?: WavefrontOptions): ZernikeGradient;
  zernikeFitF32(xs: ArrayLike<number>, ys: ArrayLike<number>, values: ArrayLike<number>, ncoeffs: number, options?: WavefrontOptions): Float32Array;
  zernikeRmsF32(coeffs: ArrayLike<number>, options?: WavefrontOptions): number;
  zernikeRmsRatio(coeffs: ArrayLike<ExactInput>, options?: WavefrontOptions): number;
  zernikeRmsTotalF32(coeffs: ArrayLike<number>, options?: WavefrontOptions): number;
  zernikeRmsTotalRatio(coeffs: ArrayLike<ExactInput>, options?: WavefrontOptions): number;
}
// END GENERATED NUMBER FORMS
