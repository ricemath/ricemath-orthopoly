/* ricemath-orthopoly optional measured C calls.
 * Include after (or before) the plain header; the plain header is unchanged. This header holds the
 * rm_orthopoly_<name>_u (double) and rm_orthopoly_<name>_f32_u (float) calls, one per in-scope
 * plain function. The parameter order is the plain order, with each real input replaced by a
 * measured input passed by value; the order count n and the error detail (last) stay as they are.
 * Inputs are independent. A value function writes one rm_measured_out; a _with_derivative
 * function writes a pair struct (value, derivative). Frozen layouts: rm_measured is value then
 * std_dev; rm_measured_out is value, std_dev, uint32 note, uint32 reserved (zero); a pair holds
 * two rm_measured_out in that order. Note encoding: low 8 bits kind (0 none, 1 near_limit,
 * 2 unavailable) plus 256 times the one-based input position. Callers must inspect note even
 * when the status is zero: a valid near-limit warning returns status 0, and a partly unavailable
 * result returns status 0 with NaN value and std_dev for that output only. Status 10 (detail name
 * "std_dev"), 11 and 12 are as in the uncertainty header; on any non-zero status the output is
 * untouched. Include ricemath_orthopoly_uncertain.h for the status and note constants and for
 * rm_orthopoly_note_text. recurrence_coefficients has no measured call (exact k and family).
 */
#ifndef RICEMATH_ORTHOPOLY_MEASURED_H
#define RICEMATH_ORTHOPOLY_MEASURED_H
#include "ricemath_orthopoly_uncertain.h"
#ifndef RICEMATH_MEASURED_PAIR_DEFINED
#define RICEMATH_MEASURED_PAIR_DEFINED
typedef struct rm_measured_pair_out {
    rm_measured_out value;
    rm_measured_out derivative;
} rm_measured_pair_out;
typedef struct rm_measured_pair_out_f32 {
    rm_measured_out_f32 value;
    rm_measured_out_f32 derivative;
} rm_measured_pair_out_f32;
#endif
#ifdef __cplusplus
extern "C" {
#endif
int32_t rm_orthopoly_chebyshev_t_u(size_t n, rm_measured x, rm_measured_out *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_chebyshev_t_f32_u(size_t n, rm_measured_f32 x, rm_measured_out_f32 *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_chebyshev_t_with_derivative_u(size_t n, rm_measured x, rm_measured_pair_out *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_chebyshev_t_with_derivative_f32_u(size_t n, rm_measured_f32 x, rm_measured_pair_out_f32 *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_chebyshev_u_u(size_t n, rm_measured x, rm_measured_out *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_chebyshev_u_f32_u(size_t n, rm_measured_f32 x, rm_measured_out_f32 *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_chebyshev_u_with_derivative_u(size_t n, rm_measured x, rm_measured_pair_out *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_chebyshev_u_with_derivative_f32_u(size_t n, rm_measured_f32 x, rm_measured_pair_out_f32 *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_legendre_p_u(size_t n, rm_measured x, rm_measured_out *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_legendre_p_f32_u(size_t n, rm_measured_f32 x, rm_measured_out_f32 *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_legendre_p_with_derivative_u(size_t n, rm_measured x, rm_measured_pair_out *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_legendre_p_with_derivative_f32_u(size_t n, rm_measured_f32 x, rm_measured_pair_out_f32 *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_hermite_h_u(size_t n, rm_measured x, rm_measured_out *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_hermite_h_f32_u(size_t n, rm_measured_f32 x, rm_measured_out_f32 *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_hermite_h_with_derivative_u(size_t n, rm_measured x, rm_measured_pair_out *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_hermite_h_with_derivative_f32_u(size_t n, rm_measured_f32 x, rm_measured_pair_out_f32 *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_hermite_he_u(size_t n, rm_measured x, rm_measured_out *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_hermite_he_f32_u(size_t n, rm_measured_f32 x, rm_measured_out_f32 *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_hermite_he_with_derivative_u(size_t n, rm_measured x, rm_measured_pair_out *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_hermite_he_with_derivative_f32_u(size_t n, rm_measured_f32 x, rm_measured_pair_out_f32 *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_laguerre_l_u(size_t n, rm_measured x, rm_measured_out *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_laguerre_l_f32_u(size_t n, rm_measured_f32 x, rm_measured_out_f32 *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_laguerre_l_with_derivative_u(size_t n, rm_measured x, rm_measured_pair_out *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_laguerre_l_with_derivative_f32_u(size_t n, rm_measured_f32 x, rm_measured_pair_out_f32 *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_gegenbauer_c_u(size_t n, rm_measured lambda, rm_measured x, rm_measured_out *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_gegenbauer_c_f32_u(size_t n, rm_measured_f32 lambda, rm_measured_f32 x, rm_measured_out_f32 *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_gegenbauer_c_with_derivative_u(size_t n, rm_measured lambda, rm_measured x, rm_measured_pair_out *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_gegenbauer_c_with_derivative_f32_u(size_t n, rm_measured_f32 lambda, rm_measured_f32 x, rm_measured_pair_out_f32 *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_gen_laguerre_l_u(size_t n, rm_measured alpha, rm_measured x, rm_measured_out *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_gen_laguerre_l_f32_u(size_t n, rm_measured_f32 alpha, rm_measured_f32 x, rm_measured_out_f32 *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_gen_laguerre_l_with_derivative_u(size_t n, rm_measured alpha, rm_measured x, rm_measured_pair_out *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_gen_laguerre_l_with_derivative_f32_u(size_t n, rm_measured_f32 alpha, rm_measured_f32 x, rm_measured_pair_out_f32 *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_jacobi_p_u(size_t n, rm_measured alpha, rm_measured beta, rm_measured x, rm_measured_out *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_jacobi_p_f32_u(size_t n, rm_measured_f32 alpha, rm_measured_f32 beta, rm_measured_f32 x, rm_measured_out_f32 *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_jacobi_p_with_derivative_u(size_t n, rm_measured alpha, rm_measured beta, rm_measured x, rm_measured_pair_out *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_jacobi_p_with_derivative_f32_u(size_t n, rm_measured_f32 alpha, rm_measured_f32 beta, rm_measured_f32 x, rm_measured_pair_out_f32 *out, rm_orthopoly_error *detail);
/* recurrence_coefficients: out->value is alpha_k and out->derivative is beta_k; a and b are the family parameters. */
int32_t rm_orthopoly_recurrence_coefficients_u(int32_t family, size_t k, rm_measured a, rm_measured b, rm_measured_pair_out *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_recurrence_coefficients_f32_u(int32_t family, size_t k, rm_measured_f32 a, rm_measured_f32 b, rm_measured_pair_out_f32 *out, rm_orthopoly_error *detail);
#ifdef __cplusplus
}
#endif
#endif
