import { OrthopolyError, STATUS } from "../../wasm/js/orthopoly.js";
import { call, engine } from "./engine.ts";
type Rows = number[][];
const PHASES = ["condonShortley", "omitted"] as const;
const NORMS = ["unit", "orthonormal"] as const;
const ORDERS = ["osa", "noll"] as const;
const column = (values: ArrayLike<number>): Rows =>
  Array.from(values, (value: number): number[] => [value]);
/** Translate a numeric option of the sheet to the wrapper name; any other number is invalid input. */
function pick<T extends string>(names: readonly T[], code: number, name: string): T {
  const found = Number.isInteger(code) ? names[code] : undefined;
  if (found === undefined) {
    throw new OrthopolyError(STATUS.INVALID_INPUT, undefined, name, "unknown option code");
  }
  return found;
}
const assoc = (phase: number): { phase: (typeof PHASES)[number] } => ({
  phase: pick(PHASES, phase, "phase"),
});
const zopt = (norm: number): { norm: (typeof NORMS)[number] } => ({
  norm: pick(NORMS, norm, "norm"),
});
const wopt = (
  order: number,
  norm: number,
): { order: (typeof ORDERS)[number]; norm: (typeof NORMS)[number] } => ({
  order: pick(ORDERS, order, "order"),
  norm: pick(NORMS, norm, "norm"),
});
/**
 * Evaluate the Associated Legendre function at one point.
 * @customfunction ASSOC_LEGENDRE_P
 * @param l Dimensionless integer degree l, 0..MAX_ORDER.
 * @param m Dimensionless integer order m, 0..l.
 * @param x Dimensionless x = cos(theta), in [-1, 1].
 * @param phase Optional dimensionless code: 0 keeps the Condon-Shortley sign (default), 1 leaves it out.
 * @returns Dimensionless value.
 */
export function assoc_legendre_p(l: number, m: number, x: number, phase = 0): number {
  return call((): number => engine().f64.assocLegendreP(l, m, x, assoc(phase)));
}
/**
 * Evaluate the Associated Legendre function and its derivative with respect to theta.
 * @customfunction ASSOC_LEGENDRE_P_WITH_DTHETA
 * @param l Dimensionless integer degree l, 0..MAX_ORDER.
 * @param m Dimensionless integer order m, 0..l.
 * @param theta Colatitude theta in radians, in [0, pi].
 * @param phase Optional dimensionless code: 0 keeps the Condon-Shortley sign (default), 1 leaves it out.
 * @returns One dimensionless row in field order: value, derivative with respect to theta.
 */
export function assoc_legendre_p_with_dtheta(l: number, m: number, theta: number, phase = 0): Rows {
  return call((): Rows => {
    const r = engine().f64.assocLegendrePWithDtheta(l, m, theta, assoc(phase));
    return [[r.value, r.dtheta]];
  });
}
/**
 * Evaluate the Associated Legendre function for every degree and order up to lmax.
 * @customfunction ASSOC_LEGENDRE_P_ALL
 * @param lmax Dimensionless integer top degree, 0..MAX_ORDER.
 * @param x Dimensionless x = cos(theta), in [-1, 1].
 * @param phase Optional dimensionless code: 0 keeps the Condon-Shortley sign (default), 1 leaves it out.
 * @returns Dimensionless column of (lmax+1)(lmax+2)/2 values, at row l(l+1)/2+m for degree l and order m.
 */
export function assoc_legendre_p_all(lmax: number, x: number, phase = 0): Rows {
  return call((): Rows => column(engine().f64.assocLegendrePAll(lmax, x, assoc(phase))));
}
/**
 * Evaluate the orthonormal associated Legendre function at one point.
 * @customfunction ASSOC_LEGENDRE_P_ORTHONORMAL
 * @param l Dimensionless integer degree l, 0..MAX_ORDER.
 * @param m Dimensionless integer order m, 0..l.
 * @param x Dimensionless x = cos(theta), in [-1, 1].
 * @param phase Optional dimensionless code: 0 keeps the Condon-Shortley sign (default), 1 leaves it out.
 * @returns Dimensionless value.
 */
export function assoc_legendre_p_orthonormal(l: number, m: number, x: number, phase = 0): number {
  return call((): number => engine().f64.assocLegendrePOrthonormal(l, m, x, assoc(phase)));
}
/**
 * Evaluate the orthonormal associated Legendre function and its derivative with respect to theta.
 * @customfunction ASSOC_LEGENDRE_P_ORTHONORMAL_WITH_DTHETA
 * @param l Dimensionless integer degree l, 0..MAX_ORDER.
 * @param m Dimensionless integer order m, 0..l.
 * @param theta Colatitude theta in radians, in [0, pi].
 * @param phase Optional dimensionless code: 0 keeps the Condon-Shortley sign (default), 1 leaves it out.
 * @returns One dimensionless row in field order: value, derivative with respect to theta.
 */
export function assoc_legendre_p_orthonormal_with_dtheta(
  l: number,
  m: number,
  theta: number,
  phase = 0,
): Rows {
  return call((): Rows => {
    const r = engine().f64.assocLegendrePOrthonormalWithDtheta(l, m, theta, assoc(phase));
    return [[r.value, r.dtheta]];
  });
}
/**
 * Evaluate the orthonormal associated Legendre function for every degree and order up to lmax.
 * @customfunction ASSOC_LEGENDRE_P_ORTHONORMAL_ALL
 * @param lmax Dimensionless integer top degree, 0..MAX_ORDER.
 * @param x Dimensionless x = cos(theta), in [-1, 1].
 * @param phase Optional dimensionless code: 0 keeps the Condon-Shortley sign (default), 1 leaves it out.
 * @returns Dimensionless column of (lmax+1)(lmax+2)/2 values, at row l(l+1)/2+m for degree l and order m.
 */
export function assoc_legendre_p_orthonormal_all(lmax: number, x: number, phase = 0): Rows {
  return call((): Rows => column(engine().f64.assocLegendrePOrthonormalAll(lmax, x, assoc(phase))));
}
/**
 * Evaluate the Schmidt semi-normalised associated Legendre function at one point.
 * @customfunction ASSOC_LEGENDRE_P_SCHMIDT
 * @param l Dimensionless integer degree l, 0..MAX_ORDER.
 * @param m Dimensionless integer order m, 0..l.
 * @param x Dimensionless x = cos(theta), in [-1, 1].
 * @param phase Optional dimensionless code: 0 keeps the Condon-Shortley sign (default), 1 leaves it out.
 * @returns Dimensionless value.
 */
export function assoc_legendre_p_schmidt(l: number, m: number, x: number, phase = 0): number {
  return call((): number => engine().f64.assocLegendrePSchmidt(l, m, x, assoc(phase)));
}
/**
 * Evaluate the Schmidt semi-normalised associated Legendre function and its derivative with respect to theta.
 * @customfunction ASSOC_LEGENDRE_P_SCHMIDT_WITH_DTHETA
 * @param l Dimensionless integer degree l, 0..MAX_ORDER.
 * @param m Dimensionless integer order m, 0..l.
 * @param theta Colatitude theta in radians, in [0, pi].
 * @param phase Optional dimensionless code: 0 keeps the Condon-Shortley sign (default), 1 leaves it out.
 * @returns One dimensionless row in field order: value, derivative with respect to theta.
 */
export function assoc_legendre_p_schmidt_with_dtheta(
  l: number,
  m: number,
  theta: number,
  phase = 0,
): Rows {
  return call((): Rows => {
    const r = engine().f64.assocLegendrePSchmidtWithDtheta(l, m, theta, assoc(phase));
    return [[r.value, r.dtheta]];
  });
}
/**
 * Evaluate the Schmidt semi-normalised associated Legendre function for every degree and order up to lmax.
 * @customfunction ASSOC_LEGENDRE_P_SCHMIDT_ALL
 * @param lmax Dimensionless integer top degree, 0..MAX_ORDER.
 * @param x Dimensionless x = cos(theta), in [-1, 1].
 * @param phase Optional dimensionless code: 0 keeps the Condon-Shortley sign (default), 1 leaves it out.
 * @returns Dimensionless column of (lmax+1)(lmax+2)/2 values, at row l(l+1)/2+m for degree l and order m.
 */
export function assoc_legendre_p_schmidt_all(lmax: number, x: number, phase = 0): Rows {
  return call((): Rows => column(engine().f64.assocLegendrePSchmidtAll(lmax, x, assoc(phase))));
}
/**
 * Evaluate the complex spherical harmonic at colatitude theta and azimuth phi.
 * @customfunction COMPLEX_SPHERICAL_HARMONIC
 * @param l Dimensionless integer degree l, 0..MAX_ORDER.
 * @param m Dimensionless integer order m, -l..l.
 * @param theta Colatitude theta in radians, in [0, pi].
 * @param phi Azimuth phi in radians.
 * @param phase Optional dimensionless code: 0 keeps the Condon-Shortley sign (default), 1 leaves it out.
 * @returns One dimensionless row in field order: real part, imaginary part.
 */
export function complex_spherical_harmonic(
  l: number,
  m: number,
  theta: number,
  phi: number,
  phase = 0,
): Rows {
  return call((): Rows => {
    const r = engine().f64.complexSphericalHarmonic(l, m, theta, phi, assoc(phase));
    return [[r.re, r.im]];
  });
}
/**
 * Evaluate the real spherical harmonic at colatitude theta and azimuth phi.
 * @customfunction REAL_SPHERICAL_HARMONIC
 * @param l Dimensionless integer degree l, 0..MAX_ORDER.
 * @param m Dimensionless integer order m, -l..l.
 * @param theta Colatitude theta in radians, in [0, pi].
 * @param phi Azimuth phi in radians.
 * @param phase Optional dimensionless code: 0 keeps the Condon-Shortley sign (default), 1 leaves it out.
 * @returns Dimensionless value.
 */
export function real_spherical_harmonic(
  l: number,
  m: number,
  theta: number,
  phi: number,
  phase = 0,
): number {
  return call((): number => engine().f64.realSphericalHarmonic(l, m, theta, phi, assoc(phase)));
}
/**
 * Evaluate the Zernike radial polynomial.
 * @customfunction ZERNIKE_RADIAL
 * @param n Dimensionless integer radial order n, 0..MAX_ORDER.
 * @param m Dimensionless integer azimuthal order m with |m| <= n and n - |m| even.
 * @param rho Dimensionless radius rho, in [0, 1].
 * @returns Dimensionless value.
 */
export function zernike_radial(n: number, m: number, rho: number): number {
  return call((): number => engine().f64.zernikeRadial(n, m, rho));
}
/**
 * Evaluate the Zernike radial polynomial and its derivative with respect to rho.
 * @customfunction ZERNIKE_RADIAL_WITH_DERIVATIVE
 * @param n Dimensionless integer radial order n, 0..MAX_ORDER.
 * @param m Dimensionless integer azimuthal order m with |m| <= n and n - |m| even.
 * @param rho Dimensionless radius rho, in [0, 1].
 * @returns One dimensionless row in field order: value, derivative.
 */
export function zernike_radial_with_derivative(n: number, m: number, rho: number): Rows {
  return call((): Rows => {
    const r = engine().f64.zernikeRadialWithDerivative(n, m, rho);
    return [[r.value, r.derivative]];
  });
}
/**
 * Evaluate one Zernike polynomial in polar coordinates.
 * @customfunction ZERNIKE
 * @param n Dimensionless integer radial order n, 0..MAX_ORDER.
 * @param m Dimensionless integer azimuthal order m with |m| <= n and n - |m| even.
 * @param rho Dimensionless radius rho, in [0, 1].
 * @param theta Angle theta in radians.
 * @param norm Optional dimensionless code: 0 unit term, 1 orthonormal term (default).
 * @returns Dimensionless value.
 */
export function zernike(n: number, m: number, rho: number, theta: number, norm = 1): number {
  return call((): number => engine().f64.zernike(n, m, rho, theta, zopt(norm)));
}
/**
 * Evaluate one Zernike polynomial and its gradient at a point of the unit disc.
 * @customfunction ZERNIKE_WITH_GRADIENT
 * @param n Dimensionless integer radial order n, 0..MAX_ORDER.
 * @param m Dimensionless integer azimuthal order m with |m| <= n and n - |m| even.
 * @param x Dimensionless coordinate x, with x^2 + y^2 <= 1.
 * @param y Dimensionless coordinate y, with x^2 + y^2 <= 1.
 * @param norm Optional dimensionless code: 0 unit term, 1 orthonormal term (default).
 * @returns One dimensionless row in field order: value, d/dx, d/dy.
 */
export function zernike_with_gradient(n: number, m: number, x: number, y: number, norm = 1): Rows {
  return call((): Rows => {
    const r = engine().f64.zernikeWithGradient(n, m, x, y, zopt(norm));
    return [[r.value, r.dx, r.dy]];
  });
}
/**
 * Sum a Zernike wavefront in polar coordinates.
 * @customfunction ZERNIKE_WAVEFRONT
 * @param coeffs Range of Zernike coefficients, counted row by row, at least one cell.
 * @param rho Dimensionless radius rho, in [0, 1].
 * @param theta Angle theta in radians.
 * @param order Optional dimensionless code: 0 OSA/ANSI order (default), 1 Noll order.
 * @param norm Optional dimensionless code: 0 unit term, 1 orthonormal term (default).
 * @returns Wavefront value in the unit of the coefficients.
 */
export function zernike_wavefront(
  coeffs: Rows,
  rho: number,
  theta: number,
  order = 0,
  norm = 1,
): number {
  return call((): number =>
    engine().f64.zernikeWavefront(coeffs.flat(), rho, theta, wopt(order, norm)),
  );
}
/**
 * Sum a Zernike wavefront and its gradient at a point of the unit disc.
 * @customfunction ZERNIKE_WAVEFRONT_WITH_GRADIENT
 * @param coeffs Range of Zernike coefficients, counted row by row, at least one cell.
 * @param x Dimensionless coordinate x, with x^2 + y^2 <= 1.
 * @param y Dimensionless coordinate y, with x^2 + y^2 <= 1.
 * @param order Optional dimensionless code: 0 OSA/ANSI order (default), 1 Noll order.
 * @param norm Optional dimensionless code: 0 unit term, 1 orthonormal term (default).
 * @returns One row in field order: value, d/dx, d/dy, in the unit of the coefficients.
 */
export function zernike_wavefront_with_gradient(
  coeffs: Rows,
  x: number,
  y: number,
  order = 0,
  norm = 1,
): Rows {
  return call((): Rows => {
    const r = engine().f64.zernikeWavefrontWithGradient(coeffs.flat(), x, y, wopt(order, norm));
    return [[r.value, r.dx, r.dy]];
  });
}
/**
 * Fit Zernike coefficients to wavefront samples by least squares.
 * @customfunction ZERNIKE_FIT
 * @param xs Dimensionless range of sample coordinates x, counted row by row.
 * @param ys Dimensionless range of sample coordinates y; same cell count as xs.
 * @param values Range of sampled wavefront values; same cell count as xs.
 * @param ncoeffs Dimensionless integer number of coefficients to fit, at least 1.
 * @param order Optional dimensionless code: 0 OSA/ANSI order (default), 1 Noll order.
 * @param norm Optional dimensionless code: 0 unit term, 1 orthonormal term (default).
 * @returns Column of ncoeffs fitted coefficients in the unit of the values.
 */
export function zernike_fit(
  xs: Rows,
  ys: Rows,
  values: Rows,
  ncoeffs: number,
  order = 0,
  norm = 1,
): Rows {
  return call((): Rows =>
    column(
      engine().f64.zernikeFit(xs.flat(), ys.flat(), values.flat(), ncoeffs, wopt(order, norm)),
    ),
  );
}
/**
 * Give the root mean square of the wavefront without the piston term from the coefficients.
 * @customfunction ZERNIKE_RMS
 * @param coeffs Range of Zernike coefficients, counted row by row, at least one cell.
 * @param order Optional dimensionless code: 0 OSA/ANSI order (default), 1 Noll order.
 * @param norm Optional dimensionless code: 0 unit term, 1 orthonormal term (default).
 * @returns Root mean square in the unit of the coefficients.
 */
export function zernike_rms(coeffs: Rows, order = 0, norm = 1): number {
  return call((): number => engine().f64.zernikeRms(coeffs.flat(), wopt(order, norm)));
}
/**
 * Give the root mean square of the whole wavefront from the coefficients.
 * @customfunction ZERNIKE_RMS_TOTAL
 * @param coeffs Range of Zernike coefficients, counted row by row, at least one cell.
 * @param order Optional dimensionless code: 0 OSA/ANSI order (default), 1 Noll order.
 * @param norm Optional dimensionless code: 0 unit term, 1 orthonormal term (default).
 * @returns Root mean square in the unit of the coefficients.
 */
export function zernike_rms_total(coeffs: Rows, order = 0, norm = 1): number {
  return call((): number => engine().f64.zernikeRmsTotal(coeffs.flat(), wopt(order, norm)));
}
/**
 * Convert an OSA/ANSI index to the radial and azimuthal orders.
 * @customfunction ZERNIKE_OSA_TO_NM
 * @param j Dimensionless integer index j, 0 or more.
 * @returns One dimensionless row in field order: n, m.
 */
export function zernike_osa_to_nm(j: number): Rows {
  return call((): Rows => {
    const r = engine().f64.zernikeOsaToNm(j);
    return [[r.n, r.m]];
  });
}
/**
 * Convert a Noll index to the radial and azimuthal orders.
 * @customfunction ZERNIKE_NOLL_TO_NM
 * @param j Dimensionless integer Noll index j, 1 or more.
 * @returns One dimensionless row in field order: n, m.
 */
export function zernike_noll_to_nm(j: number): Rows {
  return call((): Rows => {
    const r = engine().f64.zernikeNollToNm(j);
    return [[r.n, r.m]];
  });
}
/**
 * Convert the orders n and m to the OSA/ANSI index.
 * @customfunction ZERNIKE_NM_TO_OSA
 * @param n Dimensionless integer radial order n, 0..MAX_ORDER.
 * @param m Dimensionless integer azimuthal order m with |m| <= n and n - |m| even.
 * @returns Dimensionless integer index.
 */
export function zernike_nm_to_osa(n: number, m: number): number {
  return call((): number => engine().f64.zernikeNmToOsa(n, m));
}
/**
 * Convert the orders n and m to the Noll index.
 * @customfunction ZERNIKE_NM_TO_NOLL
 * @param n Dimensionless integer radial order n, 0..MAX_ORDER.
 * @param m Dimensionless integer azimuthal order m with |m| <= n and n - |m| even.
 * @returns Dimensionless integer index.
 */
export function zernike_nm_to_noll(n: number, m: number): number {
  return call((): number => engine().f64.zernikeNmToNoll(n, m));
}
