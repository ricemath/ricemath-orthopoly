import { load } from "../../wasm/js/orthopoly.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import type { ExcelErrorCode } from "./engine.ts";
import * as f from "./functions.ts";
import * as z from "./legendre_zernike.ts";
import * as u from "./uncertain.ts";

// Ambient declarations for the few Office.js names used here (no typings package).
declare const Office: { onReady(): Promise<unknown> };
declare const CustomFunctions: {
  associate(id: string, fn: (...args: never[]) => unknown): void;
  Error: new (code: string, message?: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};

/** Every custom function id and its implementation. */
const FUNCTIONS: Record<string, (...args: never[]) => unknown> = {
  CHEBYSHEV_T: f.chebyshev_t,
  CHEBYSHEV_T_WITH_DERIVATIVE: f.chebyshev_t_with_derivative,
  CHEBYSHEV_T_ALL: f.chebyshev_t_all,
  CHEBYSHEV_U: f.chebyshev_u,
  CHEBYSHEV_U_WITH_DERIVATIVE: f.chebyshev_u_with_derivative,
  CHEBYSHEV_U_ALL: f.chebyshev_u_all,
  GAUSS_CHEBYSHEV_T: f.gauss_chebyshev_t,
  GAUSS_CHEBYSHEV_U: f.gauss_chebyshev_u,
  STIELTJES: f.stieltjes,
  LANCZOS: f.lanczos,
  GEGENBAUER_C: f.gegenbauer_c,
  GEGENBAUER_C_WITH_DERIVATIVE: f.gegenbauer_c_with_derivative,
  GEGENBAUER_C_ALL: f.gegenbauer_c_all,
  GAUSS_FROM_RECURRENCE: f.gauss_from_recurrence,
  HERMITE_H: f.hermite_h,
  HERMITE_H_WITH_DERIVATIVE: f.hermite_h_with_derivative,
  HERMITE_H_ALL: f.hermite_h_all,
  HERMITE_HE: f.hermite_he,
  HERMITE_HE_WITH_DERIVATIVE: f.hermite_he_with_derivative,
  HERMITE_HE_ALL: f.hermite_he_all,
  JACOBI_P: f.jacobi_p,
  JACOBI_P_WITH_DERIVATIVE: f.jacobi_p_with_derivative,
  JACOBI_P_ALL: f.jacobi_p_all,
  LAGUERRE_L: f.laguerre_l,
  LAGUERRE_L_WITH_DERIVATIVE: f.laguerre_l_with_derivative,
  LAGUERRE_L_ALL: f.laguerre_l_all,
  GEN_LAGUERRE_L: f.gen_laguerre_l,
  GEN_LAGUERRE_L_WITH_DERIVATIVE: f.gen_laguerre_l_with_derivative,
  GEN_LAGUERRE_L_ALL: f.gen_laguerre_l_all,
  LEGENDRE_P: f.legendre_p,
  LEGENDRE_P_WITH_DERIVATIVE: f.legendre_p_with_derivative,
  LEGENDRE_P_ALL: f.legendre_p_all,
  GAUSS_LEGENDRE: f.gauss_legendre,
  GAUSS_LOBATTO_LEGENDRE: f.gauss_lobatto_legendre,
  GAUSS_RADAU_LEGENDRE: f.gauss_radau_legendre,
  FAMILY_CHECK: f.family_check,
  FAMILY_IS_SYMMETRIC: f.family_is_symmetric,
  RECURRENCE_COEFFICIENTS: f.recurrence_coefficients,
  RECURRENCE_TABLE: f.recurrence_table,
  GAUSS_HERMITE: f.gauss_hermite,
  GAUSS_HERMITE_E: f.gauss_hermite_e,
  GAUSS_LAGUERRE: f.gauss_laguerre,
  GAUSS_GEN_LAGUERRE: f.gauss_gen_laguerre,
  GAUSS_GEGENBAUER: f.gauss_gegenbauer,
  GAUSS_JACOBI: f.gauss_jacobi,
  CHEBYSHEV_SERIES: f.chebyshev_series,
  LEGENDRE_SERIES: f.legendre_series,
  ASSOC_LEGENDRE_P: z.assoc_legendre_p,
  ASSOC_LEGENDRE_P_WITH_DTHETA: z.assoc_legendre_p_with_dtheta,
  ASSOC_LEGENDRE_P_ALL: z.assoc_legendre_p_all,
  ASSOC_LEGENDRE_P_ORTHONORMAL: z.assoc_legendre_p_orthonormal,
  ASSOC_LEGENDRE_P_ORTHONORMAL_WITH_DTHETA: z.assoc_legendre_p_orthonormal_with_dtheta,
  ASSOC_LEGENDRE_P_ORTHONORMAL_ALL: z.assoc_legendre_p_orthonormal_all,
  ASSOC_LEGENDRE_P_SCHMIDT: z.assoc_legendre_p_schmidt,
  ASSOC_LEGENDRE_P_SCHMIDT_WITH_DTHETA: z.assoc_legendre_p_schmidt_with_dtheta,
  ASSOC_LEGENDRE_P_SCHMIDT_ALL: z.assoc_legendre_p_schmidt_all,
  COMPLEX_SPHERICAL_HARMONIC: z.complex_spherical_harmonic,
  REAL_SPHERICAL_HARMONIC: z.real_spherical_harmonic,
  ZERNIKE_RADIAL: z.zernike_radial,
  ZERNIKE_RADIAL_WITH_DERIVATIVE: z.zernike_radial_with_derivative,
  ZERNIKE: z.zernike,
  ZERNIKE_WITH_GRADIENT: z.zernike_with_gradient,
  ZERNIKE_WAVEFRONT: z.zernike_wavefront,
  ZERNIKE_WAVEFRONT_WITH_GRADIENT: z.zernike_wavefront_with_gradient,
  ZERNIKE_FIT: z.zernike_fit,
  ZERNIKE_RMS: z.zernike_rms,
  ZERNIKE_RMS_TOTAL: z.zernike_rms_total,
  ZERNIKE_OSA_TO_NM: z.zernike_osa_to_nm,
  ZERNIKE_NOLL_TO_NM: z.zernike_noll_to_nm,
  ZERNIKE_NM_TO_OSA: z.zernike_nm_to_osa,
  ZERNIKE_NM_TO_NOLL: z.zernike_nm_to_noll,
  // _U begin
  CHEBYSHEV_T_U: u.chebyshev_t_u,
  CHEBYSHEV_T_WITH_DERIVATIVE_U: u.chebyshev_t_with_derivative_u,
  CHEBYSHEV_U_U: u.chebyshev_u_u,
  CHEBYSHEV_U_WITH_DERIVATIVE_U: u.chebyshev_u_with_derivative_u,
  GEGENBAUER_C_U: u.gegenbauer_c_u,
  GEGENBAUER_C_WITH_DERIVATIVE_U: u.gegenbauer_c_with_derivative_u,
  HERMITE_H_U: u.hermite_h_u,
  HERMITE_H_WITH_DERIVATIVE_U: u.hermite_h_with_derivative_u,
  HERMITE_HE_U: u.hermite_he_u,
  HERMITE_HE_WITH_DERIVATIVE_U: u.hermite_he_with_derivative_u,
  JACOBI_P_U: u.jacobi_p_u,
  JACOBI_P_WITH_DERIVATIVE_U: u.jacobi_p_with_derivative_u,
  LAGUERRE_L_U: u.laguerre_l_u,
  LAGUERRE_L_WITH_DERIVATIVE_U: u.laguerre_l_with_derivative_u,
  GEN_LAGUERRE_L_U: u.gen_laguerre_l_u,
  GEN_LAGUERRE_L_WITH_DERIVATIVE_U: u.gen_laguerre_l_with_derivative_u,
  LEGENDRE_P_U: u.legendre_p_u,
  LEGENDRE_P_WITH_DERIVATIVE_U: u.legendre_p_with_derivative_u,
  // _U end
};

const MODULE_NAME = "ricemath_orthopoly_wasm.wasm";

await Office.onReady();
const response = await fetch(new URL(MODULE_NAME, location.href));
setEngine(await load(await response.arrayBuffer()));
const codes: Record<ExcelErrorCode, string> = {
  "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
  "#N/A": CustomFunctions.ErrorCode.notAvailable,
  "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
};
setErrorFactory((code, message): Error => new CustomFunctions.Error(codes[code], message));
for (const [id, fn] of Object.entries(FUNCTIONS)) CustomFunctions.associate(id, fn);
