/* ricemath-orthopoly optional C uncertainty ABI.
 * Include after (or before) the plain header; the plain header is unchanged.
 * Inputs: value[N], std_dev[N] and an optional row-major corr[N*N] (NULL means identity), in the
 * order of the plain function (parameters, then x). Outputs: out_value[K], out_std_dev[K],
 * out_note[K] and an optional row-major out_grad[K*N] (NULL skips it). K is 1 for a value
 * function and 2 (value, derivative) for a _with_derivative function.
 * Note encoding: low 8 bits kind (0 none, 1 near_limit, 2 unavailable), bits 8 and up the
 * 1-based input index. rm_orthopoly_note_text returns static text.
 * Status: the plain status table plus 10 BAD_STD_DEV (detail name "std_dev"), 11 BAD_CORRELATION
 * and 12 UNAVAILABLE (no output has a valid standard deviation). Output memory is untouched on
 * any non-zero status. A partly unavailable result returns 0 with NaN value, std_dev and
 * gradient and a kind-2 note for that output only.
 */
#ifndef RICEMATH_ORTHOPOLY_UNCERTAIN_H
#define RICEMATH_ORTHOPOLY_UNCERTAIN_H
#include "ricemath_orthopoly.h"
#ifndef RICEMATH_MEASURED_F64_DEFINED
#define RICEMATH_MEASURED_F64_DEFINED
typedef struct rm_measured { double value; double std_dev; } rm_measured;
typedef struct rm_measured_out { double value; double std_dev; uint32_t note; uint32_t reserved; } rm_measured_out;
#endif
#ifndef RICEMATH_MEASURED_F32_DEFINED
#define RICEMATH_MEASURED_F32_DEFINED
typedef struct rm_measured_f32 { float value; float std_dev; } rm_measured_f32;
typedef struct rm_measured_out_f32 { float value; float std_dev; uint32_t note; uint32_t reserved; } rm_measured_out_f32;
#endif
#define RM_ORTHOPOLY_BAD_STD_DEV 10
#define RM_ORTHOPOLY_BAD_CORRELATION 11
#define RM_ORTHOPOLY_UNAVAILABLE 12
#define RM_ORTHOPOLY_NOTE_NONE 0
#define RM_ORTHOPOLY_NOTE_NEAR_LIMIT 1
#define RM_ORTHOPOLY_NOTE_UNAVAILABLE 2
#ifdef __cplusplus
extern "C" {
#endif
const char *rm_orthopoly_note_text(uint32_t note);
int32_t rm_orthopoly_chebyshev_t_propagate(size_t n, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, uint32_t *out_note, double *out_grad, rm_orthopoly_error *detail);
int32_t rm_orthopoly_chebyshev_t_propagate_f32(size_t n, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, uint32_t *out_note, float *out_grad, rm_orthopoly_error *detail);
int32_t rm_orthopoly_chebyshev_t_with_derivative_propagate(size_t n, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, uint32_t *out_note, double *out_grad, rm_orthopoly_error *detail);
int32_t rm_orthopoly_chebyshev_t_with_derivative_propagate_f32(size_t n, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, uint32_t *out_note, float *out_grad, rm_orthopoly_error *detail);
int32_t rm_orthopoly_chebyshev_u_propagate(size_t n, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, uint32_t *out_note, double *out_grad, rm_orthopoly_error *detail);
int32_t rm_orthopoly_chebyshev_u_propagate_f32(size_t n, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, uint32_t *out_note, float *out_grad, rm_orthopoly_error *detail);
int32_t rm_orthopoly_chebyshev_u_with_derivative_propagate(size_t n, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, uint32_t *out_note, double *out_grad, rm_orthopoly_error *detail);
int32_t rm_orthopoly_chebyshev_u_with_derivative_propagate_f32(size_t n, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, uint32_t *out_note, float *out_grad, rm_orthopoly_error *detail);
int32_t rm_orthopoly_legendre_p_propagate(size_t n, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, uint32_t *out_note, double *out_grad, rm_orthopoly_error *detail);
int32_t rm_orthopoly_legendre_p_propagate_f32(size_t n, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, uint32_t *out_note, float *out_grad, rm_orthopoly_error *detail);
int32_t rm_orthopoly_legendre_p_with_derivative_propagate(size_t n, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, uint32_t *out_note, double *out_grad, rm_orthopoly_error *detail);
int32_t rm_orthopoly_legendre_p_with_derivative_propagate_f32(size_t n, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, uint32_t *out_note, float *out_grad, rm_orthopoly_error *detail);
int32_t rm_orthopoly_hermite_h_propagate(size_t n, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, uint32_t *out_note, double *out_grad, rm_orthopoly_error *detail);
int32_t rm_orthopoly_hermite_h_propagate_f32(size_t n, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, uint32_t *out_note, float *out_grad, rm_orthopoly_error *detail);
int32_t rm_orthopoly_hermite_h_with_derivative_propagate(size_t n, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, uint32_t *out_note, double *out_grad, rm_orthopoly_error *detail);
int32_t rm_orthopoly_hermite_h_with_derivative_propagate_f32(size_t n, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, uint32_t *out_note, float *out_grad, rm_orthopoly_error *detail);
int32_t rm_orthopoly_hermite_he_propagate(size_t n, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, uint32_t *out_note, double *out_grad, rm_orthopoly_error *detail);
int32_t rm_orthopoly_hermite_he_propagate_f32(size_t n, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, uint32_t *out_note, float *out_grad, rm_orthopoly_error *detail);
int32_t rm_orthopoly_hermite_he_with_derivative_propagate(size_t n, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, uint32_t *out_note, double *out_grad, rm_orthopoly_error *detail);
int32_t rm_orthopoly_hermite_he_with_derivative_propagate_f32(size_t n, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, uint32_t *out_note, float *out_grad, rm_orthopoly_error *detail);
int32_t rm_orthopoly_laguerre_l_propagate(size_t n, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, uint32_t *out_note, double *out_grad, rm_orthopoly_error *detail);
int32_t rm_orthopoly_laguerre_l_propagate_f32(size_t n, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, uint32_t *out_note, float *out_grad, rm_orthopoly_error *detail);
int32_t rm_orthopoly_laguerre_l_with_derivative_propagate(size_t n, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, uint32_t *out_note, double *out_grad, rm_orthopoly_error *detail);
int32_t rm_orthopoly_laguerre_l_with_derivative_propagate_f32(size_t n, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, uint32_t *out_note, float *out_grad, rm_orthopoly_error *detail);
int32_t rm_orthopoly_gegenbauer_c_propagate(size_t n, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, uint32_t *out_note, double *out_grad, rm_orthopoly_error *detail);
int32_t rm_orthopoly_gegenbauer_c_propagate_f32(size_t n, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, uint32_t *out_note, float *out_grad, rm_orthopoly_error *detail);
int32_t rm_orthopoly_gegenbauer_c_with_derivative_propagate(size_t n, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, uint32_t *out_note, double *out_grad, rm_orthopoly_error *detail);
int32_t rm_orthopoly_gegenbauer_c_with_derivative_propagate_f32(size_t n, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, uint32_t *out_note, float *out_grad, rm_orthopoly_error *detail);
int32_t rm_orthopoly_gen_laguerre_l_propagate(size_t n, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, uint32_t *out_note, double *out_grad, rm_orthopoly_error *detail);
int32_t rm_orthopoly_gen_laguerre_l_propagate_f32(size_t n, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, uint32_t *out_note, float *out_grad, rm_orthopoly_error *detail);
int32_t rm_orthopoly_gen_laguerre_l_with_derivative_propagate(size_t n, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, uint32_t *out_note, double *out_grad, rm_orthopoly_error *detail);
int32_t rm_orthopoly_gen_laguerre_l_with_derivative_propagate_f32(size_t n, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, uint32_t *out_note, float *out_grad, rm_orthopoly_error *detail);
int32_t rm_orthopoly_jacobi_p_propagate(size_t n, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, uint32_t *out_note, double *out_grad, rm_orthopoly_error *detail);
int32_t rm_orthopoly_jacobi_p_propagate_f32(size_t n, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, uint32_t *out_note, float *out_grad, rm_orthopoly_error *detail);
int32_t rm_orthopoly_jacobi_p_with_derivative_propagate(size_t n, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, uint32_t *out_note, double *out_grad, rm_orthopoly_error *detail);
int32_t rm_orthopoly_jacobi_p_with_derivative_propagate_f32(size_t n, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, uint32_t *out_note, float *out_grad, rm_orthopoly_error *detail);
/* recurrence_coefficients: inputs are the two family parameters a, b (a parameter the family does not
 * use is exact); outputs are alpha_k then beta_k (K=2); out_grad is 2 x 2 row-major (alpha row, beta row).
 * Status 9 for an unknown family. */
int32_t rm_orthopoly_recurrence_coefficients_propagate(int32_t family, size_t k, const double *value, const double *std_dev, const double *corr, double *out_value, double *out_std_dev, uint32_t *out_note, double *out_grad, rm_orthopoly_error *detail);
int32_t rm_orthopoly_recurrence_coefficients_propagate_f32(int32_t family, size_t k, const float *value, const float *std_dev, const float *corr, float *out_value, float *out_std_dev, uint32_t *out_note, float *out_grad, rm_orthopoly_error *detail);
#ifdef __cplusplus
}
#endif
#endif
