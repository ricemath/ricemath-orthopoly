/* ricemath-orthopoly C API.
 * Status table (RM_ORTHOPOLY_ prefix):
 * OK=0 success; INVALID_INPUT=1 invalid input; ORDER_TOO_LARGE=2 order limit;
 * LENGTH_MISMATCH=3 slice lengths disagree; EMPTY_SLICE=4 empty slice;
 * NO_CONVERGENCE=5 iteration failed; NULL_POINTER=6 required pointer is null;
 * PANIC=7 caught Rust panic; UNKNOWN_ERROR=8 unrecognized core error;
 * UNKNOWN_FAMILY=9 unrecognized family code.
 * Family table (RM_ORTHOPOLY_FAMILY_ prefix), code / family / a / b:
 * 0 LEGENDRE / Legendre / ignored / ignored
 * 1 CHEBYSHEV_T / Chebyshev T / ignored / ignored
 * 2 CHEBYSHEV_U / Chebyshev U / ignored / ignored
 * 3 HERMITE_H / Hermite H / ignored / ignored
 * 4 HERMITE_HE / Hermite He / ignored / ignored
 * 5 LAGUERRE / generalized Laguerre / alpha / ignored
 * 6 GEGENBAUER / Gegenbauer / lambda / ignored
 * 7 JACOBI / Jacobi / alpha / beta
 * Arrays are pointers with lengths. Zero length reads no array pointer and
 * gives status 4 for empty input. A null array with positive length gives 6.
 * For discrete measures, m=0 with n>0 gives 3; 2*n overflow gives 2 first.
 * Required null scalar outputs give 6; unknown family gives 9 first.
 * Non-null pointers must be aligned and valid for the stated number of items;
 * writable regions must be exclusive and must not overlap other arguments.
 * Status 0 writes outputs. Other statuses write no scalar output and leave
 * output array contents undefined. Work arrays are scratch storage.
 * detail may be NULL. Otherwise it is filled once before return: value, limit,
 * name and reason start zero; status is the returned status. Status 1 copies
 * name and reason; 2 copies name, value and max into limit; 3 copies name,
 * found into value and expected into limit; 4 copies name; 5 copies reason.
 * Other statuses set only status. Text bytes are truncated to 19 (name) or
 * 63 (reason) bytes, followed by zero bytes.
 * No global state: calls on separate data may run at the same time.
 * Returned strings are static, zero-terminated, and must not be freed.
 * Status lists below use numeric codes; guarded calls can also return 7 or 8.
 */
#ifndef RICEMATH_ORTHOPOLY_H
#define RICEMATH_ORTHOPOLY_H
#include <stddef.h>
#include <stdint.h>
#define RM_ORTHOPOLY_OK 0
#define RM_ORTHOPOLY_INVALID_INPUT 1
#define RM_ORTHOPOLY_ORDER_TOO_LARGE 2
#define RM_ORTHOPOLY_LENGTH_MISMATCH 3
#define RM_ORTHOPOLY_EMPTY_SLICE 4
#define RM_ORTHOPOLY_NO_CONVERGENCE 5
#define RM_ORTHOPOLY_NULL_POINTER 6
#define RM_ORTHOPOLY_PANIC 7
#define RM_ORTHOPOLY_UNKNOWN_ERROR 8
#define RM_ORTHOPOLY_UNKNOWN_FAMILY 9
#define RM_ORTHOPOLY_FAMILY_LEGENDRE 0
#define RM_ORTHOPOLY_FAMILY_CHEBYSHEV_T 1
#define RM_ORTHOPOLY_FAMILY_CHEBYSHEV_U 2
#define RM_ORTHOPOLY_FAMILY_HERMITE_H 3
#define RM_ORTHOPOLY_FAMILY_HERMITE_HE 4
#define RM_ORTHOPOLY_FAMILY_LAGUERRE 5
#define RM_ORTHOPOLY_FAMILY_GEGENBAUER 6
#define RM_ORTHOPOLY_FAMILY_JACOBI 7
typedef struct rm_orthopoly_error {
    uint64_t value;
    uint64_t limit;
    int32_t status;
    char name[20];
    char reason[64];
} rm_orthopoly_error;
#ifdef __cplusplus
extern "C" {
#endif
/* Legendre P value of order n; statuses 0,1,2,6. */
int32_t rm_orthopoly_legendre_p(size_t n, double x, double *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_legendre_p_f32(size_t n, float x, float *out, rm_orthopoly_error *detail);
/* Legendre P value and first derivative of order n; statuses 0,1,2,6. */
int32_t rm_orthopoly_legendre_p_with_derivative(size_t n, double x, double *value, double *derivative, rm_orthopoly_error *detail);
int32_t rm_orthopoly_legendre_p_with_derivative_f32(size_t n, float x, float *value, float *derivative, rm_orthopoly_error *detail);
/* Legendre P orders 0..len-1 in out[len]; statuses 0,1,2,4,6. */
int32_t rm_orthopoly_legendre_p_all(double x, double *out, size_t len, rm_orthopoly_error *detail);
int32_t rm_orthopoly_legendre_p_all_f32(float x, float *out, size_t len, rm_orthopoly_error *detail);
/* Chebyshev T value of order n; statuses 0,1,2,6. */
int32_t rm_orthopoly_chebyshev_t(size_t n, double x, double *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_chebyshev_t_f32(size_t n, float x, float *out, rm_orthopoly_error *detail);
/* Chebyshev T value and first derivative of order n; statuses 0,1,2,6. */
int32_t rm_orthopoly_chebyshev_t_with_derivative(size_t n, double x, double *value, double *derivative, rm_orthopoly_error *detail);
int32_t rm_orthopoly_chebyshev_t_with_derivative_f32(size_t n, float x, float *value, float *derivative, rm_orthopoly_error *detail);
/* Chebyshev T orders 0..len-1 in out[len]; statuses 0,1,2,4,6. */
int32_t rm_orthopoly_chebyshev_t_all(double x, double *out, size_t len, rm_orthopoly_error *detail);
int32_t rm_orthopoly_chebyshev_t_all_f32(float x, float *out, size_t len, rm_orthopoly_error *detail);
/* Chebyshev U value of order n; statuses 0,1,2,6. */
int32_t rm_orthopoly_chebyshev_u(size_t n, double x, double *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_chebyshev_u_f32(size_t n, float x, float *out, rm_orthopoly_error *detail);
/* Chebyshev U value and first derivative of order n; statuses 0,1,2,6. */
int32_t rm_orthopoly_chebyshev_u_with_derivative(size_t n, double x, double *value, double *derivative, rm_orthopoly_error *detail);
int32_t rm_orthopoly_chebyshev_u_with_derivative_f32(size_t n, float x, float *value, float *derivative, rm_orthopoly_error *detail);
/* Chebyshev U orders 0..len-1 in out[len]; statuses 0,1,2,4,6. */
int32_t rm_orthopoly_chebyshev_u_all(double x, double *out, size_t len, rm_orthopoly_error *detail);
int32_t rm_orthopoly_chebyshev_u_all_f32(float x, float *out, size_t len, rm_orthopoly_error *detail);
/* Hermite H value of order n; statuses 0,1,2,6. */
int32_t rm_orthopoly_hermite_h(size_t n, double x, double *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_hermite_h_f32(size_t n, float x, float *out, rm_orthopoly_error *detail);
/* Hermite H value and first derivative of order n; statuses 0,1,2,6. */
int32_t rm_orthopoly_hermite_h_with_derivative(size_t n, double x, double *value, double *derivative, rm_orthopoly_error *detail);
int32_t rm_orthopoly_hermite_h_with_derivative_f32(size_t n, float x, float *value, float *derivative, rm_orthopoly_error *detail);
/* Hermite H orders 0..len-1 in out[len]; statuses 0,1,2,4,6. */
int32_t rm_orthopoly_hermite_h_all(double x, double *out, size_t len, rm_orthopoly_error *detail);
int32_t rm_orthopoly_hermite_h_all_f32(float x, float *out, size_t len, rm_orthopoly_error *detail);
/* Hermite He value of order n; statuses 0,1,2,6. */
int32_t rm_orthopoly_hermite_he(size_t n, double x, double *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_hermite_he_f32(size_t n, float x, float *out, rm_orthopoly_error *detail);
/* Hermite He value and first derivative of order n; statuses 0,1,2,6. */
int32_t rm_orthopoly_hermite_he_with_derivative(size_t n, double x, double *value, double *derivative, rm_orthopoly_error *detail);
int32_t rm_orthopoly_hermite_he_with_derivative_f32(size_t n, float x, float *value, float *derivative, rm_orthopoly_error *detail);
/* Hermite He orders 0..len-1 in out[len]; statuses 0,1,2,4,6. */
int32_t rm_orthopoly_hermite_he_all(double x, double *out, size_t len, rm_orthopoly_error *detail);
int32_t rm_orthopoly_hermite_he_all_f32(float x, float *out, size_t len, rm_orthopoly_error *detail);
/* Laguerre L value of order n; statuses 0,1,2,6. */
int32_t rm_orthopoly_laguerre_l(size_t n, double x, double *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_laguerre_l_f32(size_t n, float x, float *out, rm_orthopoly_error *detail);
/* Laguerre L value and first derivative of order n; statuses 0,1,2,6. */
int32_t rm_orthopoly_laguerre_l_with_derivative(size_t n, double x, double *value, double *derivative, rm_orthopoly_error *detail);
int32_t rm_orthopoly_laguerre_l_with_derivative_f32(size_t n, float x, float *value, float *derivative, rm_orthopoly_error *detail);
/* Laguerre L orders 0..len-1 in out[len]; statuses 0,1,2,4,6. */
int32_t rm_orthopoly_laguerre_l_all(double x, double *out, size_t len, rm_orthopoly_error *detail);
int32_t rm_orthopoly_laguerre_l_all_f32(float x, float *out, size_t len, rm_orthopoly_error *detail);
/* generalized Laguerre L value of order n; statuses 0,1,2,6. */
int32_t rm_orthopoly_gen_laguerre_l(size_t n, double alpha, double x, double *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_gen_laguerre_l_f32(size_t n, float alpha, float x, float *out, rm_orthopoly_error *detail);
/* generalized Laguerre L value and first derivative of order n; statuses 0,1,2,6. */
int32_t rm_orthopoly_gen_laguerre_l_with_derivative(size_t n, double alpha, double x, double *value, double *derivative, rm_orthopoly_error *detail);
int32_t rm_orthopoly_gen_laguerre_l_with_derivative_f32(size_t n, float alpha, float x, float *value, float *derivative, rm_orthopoly_error *detail);
/* generalized Laguerre L orders 0..len-1 in out[len]; statuses 0,1,2,4,6. */
int32_t rm_orthopoly_gen_laguerre_l_all(double alpha, double x, double *out, size_t len, rm_orthopoly_error *detail);
int32_t rm_orthopoly_gen_laguerre_l_all_f32(float alpha, float x, float *out, size_t len, rm_orthopoly_error *detail);
/* Gegenbauer C value of order n; statuses 0,1,2,6. */
int32_t rm_orthopoly_gegenbauer_c(size_t n, double lambda, double x, double *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_gegenbauer_c_f32(size_t n, float lambda, float x, float *out, rm_orthopoly_error *detail);
/* Gegenbauer C value and first derivative of order n; statuses 0,1,2,6. */
int32_t rm_orthopoly_gegenbauer_c_with_derivative(size_t n, double lambda, double x, double *value, double *derivative, rm_orthopoly_error *detail);
int32_t rm_orthopoly_gegenbauer_c_with_derivative_f32(size_t n, float lambda, float x, float *value, float *derivative, rm_orthopoly_error *detail);
/* Gegenbauer C orders 0..len-1 in out[len]; statuses 0,1,2,4,6. */
int32_t rm_orthopoly_gegenbauer_c_all(double lambda, double x, double *out, size_t len, rm_orthopoly_error *detail);
int32_t rm_orthopoly_gegenbauer_c_all_f32(float lambda, float x, float *out, size_t len, rm_orthopoly_error *detail);
/* Jacobi P value of order n; statuses 0,1,2,6. */
int32_t rm_orthopoly_jacobi_p(size_t n, double alpha, double beta, double x, double *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_jacobi_p_f32(size_t n, float alpha, float beta, float x, float *out, rm_orthopoly_error *detail);
/* Jacobi P value and first derivative of order n; statuses 0,1,2,6. */
int32_t rm_orthopoly_jacobi_p_with_derivative(size_t n, double alpha, double beta, double x, double *value, double *derivative, rm_orthopoly_error *detail);
int32_t rm_orthopoly_jacobi_p_with_derivative_f32(size_t n, float alpha, float beta, float x, float *value, float *derivative, rm_orthopoly_error *detail);
/* Jacobi P orders 0..len-1 in out[len]; statuses 0,1,2,4,6. */
int32_t rm_orthopoly_jacobi_p_all(double alpha, double beta, double x, double *out, size_t len, rm_orthopoly_error *detail);
int32_t rm_orthopoly_jacobi_p_all_f32(float alpha, float beta, float x, float *out, size_t len, rm_orthopoly_error *detail);
/* Check family parameters; statuses 0,1,9. */
int32_t rm_orthopoly_family_check(int32_t family, double a, double b, rm_orthopoly_error *detail);
int32_t rm_orthopoly_family_check_f32(int32_t family, float a, float b, rm_orthopoly_error *detail);
/* Support endpoints, without checking parameters; statuses 0,6,9. */
int32_t rm_orthopoly_family_support(int32_t family, double a, double b, double *lo, double *hi);
int32_t rm_orthopoly_family_support_f32(int32_t family, float a, float b, float *lo, float *hi);
/* Write 1 for symmetry, otherwise 0; statuses 0,6,9. */
int32_t rm_orthopoly_family_is_symmetric(int32_t family, double a, double b, int32_t *out);
int32_t rm_orthopoly_family_is_symmetric_f32(int32_t family, float a, float b, int32_t *out);
/* Monic recurrence pair at k; statuses 0,1,2,6,9. */
int32_t rm_orthopoly_recurrence_coefficients(int32_t family, double a, double b, size_t k, double *alpha, double *beta, rm_orthopoly_error *detail);
int32_t rm_orthopoly_recurrence_coefficients_f32(int32_t family, float a, float b, size_t k, float *alpha, float *beta, rm_orthopoly_error *detail);
/* Monic pairs in alpha[len], beta[len]; statuses 0,1,2,4,6,9. */
int32_t rm_orthopoly_recurrence_table(int32_t family, double a, double b, double *alpha, double *beta, size_t len, rm_orthopoly_error *detail);
int32_t rm_orthopoly_recurrence_table_f32(int32_t family, float a, float b, float *alpha, float *beta, size_t len, rm_orthopoly_error *detail);
/* Chebyshev T series sum from coeffs[len]; statuses 0,1,2,4,6. */
int32_t rm_orthopoly_chebyshev_series(const double *coeffs, size_t len, double x, double *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_chebyshev_series_f32(const float *coeffs, size_t len, float x, float *out, rm_orthopoly_error *detail);
/* Legendre P series sum from coeffs[len]; statuses 0,1,2,4,6. */
int32_t rm_orthopoly_legendre_series(const double *coeffs, size_t len, double x, double *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_legendre_series_f32(const float *coeffs, size_t len, float x, float *out, rm_orthopoly_error *detail);
/* Gauss-Legendre nodes[n], weights[n]; statuses 0,2,4,5,6. */
int32_t rm_orthopoly_gauss_legendre(double *nodes, double *weights, size_t n, rm_orthopoly_error *detail);
int32_t rm_orthopoly_gauss_legendre_f32(float *nodes, float *weights, size_t n, rm_orthopoly_error *detail);
/* Gauss-Chebyshev T nodes[n], weights[n]; statuses 0,2,4,6. */
int32_t rm_orthopoly_gauss_chebyshev_t(double *nodes, double *weights, size_t n, rm_orthopoly_error *detail);
int32_t rm_orthopoly_gauss_chebyshev_t_f32(float *nodes, float *weights, size_t n, rm_orthopoly_error *detail);
/* Gauss-Chebyshev U nodes[n], weights[n]; statuses 0,2,4,6. */
int32_t rm_orthopoly_gauss_chebyshev_u(double *nodes, double *weights, size_t n, rm_orthopoly_error *detail);
int32_t rm_orthopoly_gauss_chebyshev_u_f32(float *nodes, float *weights, size_t n, rm_orthopoly_error *detail);
/* Gauss-Lobatto-Legendre (n >= 2) nodes[n], weights[n]; statuses 0,1,2,4,5,6. */
int32_t rm_orthopoly_gauss_lobatto_legendre(double *nodes, double *weights, size_t n, rm_orthopoly_error *detail);
int32_t rm_orthopoly_gauss_lobatto_legendre_f32(float *nodes, float *weights, size_t n, rm_orthopoly_error *detail);
/* Left Gauss-Radau-Legendre nodes[n], weights[n]; statuses 0,2,4,5,6. */
int32_t rm_orthopoly_gauss_radau_legendre(double *nodes, double *weights, size_t n, rm_orthopoly_error *detail);
int32_t rm_orthopoly_gauss_radau_legendre_f32(float *nodes, float *weights, size_t n, rm_orthopoly_error *detail);
/* Gauss-Hermite nodes[n], weights[n], work[n]; statuses 0,1,2,4,5,6. */
int32_t rm_orthopoly_gauss_hermite(double *nodes, double *weights, double *work, size_t n, rm_orthopoly_error *detail);
int32_t rm_orthopoly_gauss_hermite_f32(float *nodes, float *weights, float *work, size_t n, rm_orthopoly_error *detail);
/* Gauss-Hermite-E nodes[n], weights[n], work[n]; statuses 0,1,2,4,5,6. */
int32_t rm_orthopoly_gauss_hermite_e(double *nodes, double *weights, double *work, size_t n, rm_orthopoly_error *detail);
int32_t rm_orthopoly_gauss_hermite_e_f32(float *nodes, float *weights, float *work, size_t n, rm_orthopoly_error *detail);
/* Gauss-Laguerre nodes[n], weights[n], work[n]; statuses 0,1,2,4,5,6. */
int32_t rm_orthopoly_gauss_laguerre(double *nodes, double *weights, double *work, size_t n, rm_orthopoly_error *detail);
int32_t rm_orthopoly_gauss_laguerre_f32(float *nodes, float *weights, float *work, size_t n, rm_orthopoly_error *detail);
/* Generalized Gauss-Laguerre nodes[n], weights[n], work[n]; statuses 0,1,2,4,5,6. */
int32_t rm_orthopoly_gauss_gen_laguerre(double alpha, double *nodes, double *weights, double *work, size_t n, rm_orthopoly_error *detail);
int32_t rm_orthopoly_gauss_gen_laguerre_f32(float alpha, float *nodes, float *weights, float *work, size_t n, rm_orthopoly_error *detail);
/* Gauss-Gegenbauer nodes[n], weights[n], work[n]; statuses 0,1,2,4,5,6. */
int32_t rm_orthopoly_gauss_gegenbauer(double lambda, double *nodes, double *weights, double *work, size_t n, rm_orthopoly_error *detail);
int32_t rm_orthopoly_gauss_gegenbauer_f32(float lambda, float *nodes, float *weights, float *work, size_t n, rm_orthopoly_error *detail);
/* Gauss-Jacobi nodes[n], weights[n], work[n]; statuses 0,1,2,4,5,6. */
int32_t rm_orthopoly_gauss_jacobi(double alpha, double beta, double *nodes, double *weights, double *work, size_t n, rm_orthopoly_error *detail);
int32_t rm_orthopoly_gauss_jacobi_f32(float alpha, float beta, float *nodes, float *weights, float *work, size_t n, rm_orthopoly_error *detail);
/* Gauss rule from alpha[n], beta[n] into nodes[n], weights[n], work[n]; statuses 0,1,2,4,5,6. */
int32_t rm_orthopoly_gauss_from_recurrence(const double *alpha, const double *beta, double *nodes, double *weights, double *work, size_t n, rm_orthopoly_error *detail);
int32_t rm_orthopoly_gauss_from_recurrence_f32(const float *alpha, const float *beta, float *nodes, float *weights, float *work, size_t n, rm_orthopoly_error *detail);
/* Stieltjes monic pairs: nodes[n], weights[n], alpha[m], beta[m], work[2*n];
 * requires 1 <= m <= n; statuses 0,1,2,3,4,5,6. */
int32_t rm_orthopoly_stieltjes(const double *nodes, const double *weights, size_t n, double *alpha, double *beta, size_t m, double *work, rm_orthopoly_error *detail);
int32_t rm_orthopoly_stieltjes_f32(const float *nodes, const float *weights, size_t n, float *alpha, float *beta, size_t m, float *work, rm_orthopoly_error *detail);
/* Lanczos monic pairs: nodes[n], weights[n], alpha[m], beta[m], work[2*n];
 * requires 1 <= m <= n; statuses 0,1,2,3,4,5,6. */
int32_t rm_orthopoly_lanczos(const double *nodes, const double *weights, size_t n, double *alpha, double *beta, size_t m, double *work, rm_orthopoly_error *detail);
int32_t rm_orthopoly_lanczos_f32(const float *nodes, const float *weights, size_t n, float *alpha, float *beta, size_t m, float *work, rm_orthopoly_error *detail);
/* assoc_legendre_p(l, m, x = cos(theta)); phase 0 = Condon-Shortley, 1 = omitted; statuses 0,1,2,6. */
int32_t rm_orthopoly_assoc_legendre_p(size_t l, size_t m, double x, int32_t phase, double *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_assoc_legendre_p_f32(size_t l, size_t m, float x, int32_t phase, float *out, rm_orthopoly_error *detail);
/* assoc_legendre_p value and derivative in theta; statuses 0,1,2,6. */
int32_t rm_orthopoly_assoc_legendre_p_with_dtheta(size_t l, size_t m, double theta, int32_t phase, double *value, double *dtheta, rm_orthopoly_error *detail);
int32_t rm_orthopoly_assoc_legendre_p_with_dtheta_f32(size_t l, size_t m, float theta, int32_t phase, float *value, float *dtheta, rm_orthopoly_error *detail);
/* assoc_legendre_p table out[l*(l+1)/2+m], len = (lmax+1)*(lmax+2)/2; statuses 0,1,2,3,6. */
int32_t rm_orthopoly_assoc_legendre_p_all(size_t lmax, double x, int32_t phase, double *out, size_t len, rm_orthopoly_error *detail);
int32_t rm_orthopoly_assoc_legendre_p_all_f32(size_t lmax, float x, int32_t phase, float *out, size_t len, rm_orthopoly_error *detail);
/* assoc_legendre_p_orthonormal(l, m, x = cos(theta)); phase 0 = Condon-Shortley, 1 = omitted; statuses 0,1,2,6. */
int32_t rm_orthopoly_assoc_legendre_p_orthonormal(size_t l, size_t m, double x, int32_t phase, double *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_assoc_legendre_p_orthonormal_f32(size_t l, size_t m, float x, int32_t phase, float *out, rm_orthopoly_error *detail);
/* assoc_legendre_p_orthonormal value and derivative in theta; statuses 0,1,2,6. */
int32_t rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta(size_t l, size_t m, double theta, int32_t phase, double *value, double *dtheta, rm_orthopoly_error *detail);
int32_t rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta_f32(size_t l, size_t m, float theta, int32_t phase, float *value, float *dtheta, rm_orthopoly_error *detail);
/* assoc_legendre_p_orthonormal table out[l*(l+1)/2+m], len = (lmax+1)*(lmax+2)/2; statuses 0,1,2,3,6. */
int32_t rm_orthopoly_assoc_legendre_p_orthonormal_all(size_t lmax, double x, int32_t phase, double *out, size_t len, rm_orthopoly_error *detail);
int32_t rm_orthopoly_assoc_legendre_p_orthonormal_all_f32(size_t lmax, float x, int32_t phase, float *out, size_t len, rm_orthopoly_error *detail);
/* assoc_legendre_p_schmidt(l, m, x = cos(theta)); phase 0 = Condon-Shortley, 1 = omitted; statuses 0,1,2,6. */
int32_t rm_orthopoly_assoc_legendre_p_schmidt(size_t l, size_t m, double x, int32_t phase, double *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_assoc_legendre_p_schmidt_f32(size_t l, size_t m, float x, int32_t phase, float *out, rm_orthopoly_error *detail);
/* assoc_legendre_p_schmidt value and derivative in theta; statuses 0,1,2,6. */
int32_t rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta(size_t l, size_t m, double theta, int32_t phase, double *value, double *dtheta, rm_orthopoly_error *detail);
int32_t rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta_f32(size_t l, size_t m, float theta, int32_t phase, float *value, float *dtheta, rm_orthopoly_error *detail);
/* assoc_legendre_p_schmidt table out[l*(l+1)/2+m], len = (lmax+1)*(lmax+2)/2; statuses 0,1,2,3,6. */
int32_t rm_orthopoly_assoc_legendre_p_schmidt_all(size_t lmax, double x, int32_t phase, double *out, size_t len, rm_orthopoly_error *detail);
int32_t rm_orthopoly_assoc_legendre_p_schmidt_all_f32(size_t lmax, float x, int32_t phase, float *out, size_t len, rm_orthopoly_error *detail);
/* Complex spherical harmonic (re, im); statuses 0,1,2,6. */
int32_t rm_orthopoly_complex_spherical_harmonic(size_t l, ptrdiff_t m, double theta, double phi, int32_t phase, double *re, double *im, rm_orthopoly_error *detail);
int32_t rm_orthopoly_complex_spherical_harmonic_f32(size_t l, ptrdiff_t m, float theta, float phi, int32_t phase, float *re, float *im, rm_orthopoly_error *detail);
/* Real spherical harmonic; statuses 0,1,2,6. */
int32_t rm_orthopoly_real_spherical_harmonic(size_t l, ptrdiff_t m, double theta, double phi, int32_t phase, double *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_real_spherical_harmonic_f32(size_t l, ptrdiff_t m, float theta, float phi, int32_t phase, float *out, rm_orthopoly_error *detail);
/* Radial Zernike polynomial, rho in [0, 1]; statuses 0,1,2,6. */
int32_t rm_orthopoly_zernike_radial(size_t n, ptrdiff_t m, double rho, double *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_zernike_radial_f32(size_t n, ptrdiff_t m, float rho, float *out, rm_orthopoly_error *detail);
/* Radial Zernike polynomial and derivative in rho; statuses 0,1,2,6. */
int32_t rm_orthopoly_zernike_radial_with_derivative(size_t n, ptrdiff_t m, double rho, double *value, double *derivative, rm_orthopoly_error *detail);
int32_t rm_orthopoly_zernike_radial_with_derivative_f32(size_t n, ptrdiff_t m, float rho, float *value, float *derivative, rm_orthopoly_error *detail);
/* Zernike polynomial at polar (rho, theta); norm 0 = unit, 1 = orthonormal; statuses 0,1,2,6. */
int32_t rm_orthopoly_zernike(size_t n, ptrdiff_t m, double rho, double theta, int32_t norm, double *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_zernike_f32(size_t n, ptrdiff_t m, float rho, float theta, int32_t norm, float *out, rm_orthopoly_error *detail);
/* Zernike value and Cartesian gradient; statuses 0,1,2,6. */
int32_t rm_orthopoly_zernike_with_gradient(size_t n, ptrdiff_t m, double x, double y, int32_t norm, double *value, double *dx, double *dy, rm_orthopoly_error *detail);
int32_t rm_orthopoly_zernike_with_gradient_f32(size_t n, ptrdiff_t m, float x, float y, int32_t norm, float *value, float *dx, float *dy, rm_orthopoly_error *detail);
/* Wavefront sum; order 0 = OSA, 1 = Noll; statuses 0,1,2,4,6. */
int32_t rm_orthopoly_zernike_wavefront(const double *coeffs, size_t ncoeffs, int32_t order, int32_t norm, double rho, double theta, double *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_zernike_wavefront_f32(const float *coeffs, size_t ncoeffs, int32_t order, int32_t norm, float rho, float theta, float *out, rm_orthopoly_error *detail);
/* Wavefront value and Cartesian gradient; statuses 0,1,2,4,6. */
int32_t rm_orthopoly_zernike_wavefront_with_gradient(const double *coeffs, size_t ncoeffs, int32_t order, int32_t norm, double x, double y, double *value, double *dx, double *dy, rm_orthopoly_error *detail);
int32_t rm_orthopoly_zernike_wavefront_with_gradient_f32(const float *coeffs, size_t ncoeffs, int32_t order, int32_t norm, float x, float y, float *value, float *dx, float *dy, rm_orthopoly_error *detail);
/* Least-squares fit; work has (ncoeffs+1)^2 items; statuses 0,1,2,3,4,6. */
int32_t rm_orthopoly_zernike_fit(int32_t order, int32_t norm, const double *xs, const double *ys, const double *values, size_t npoints, double *coeffs, size_t ncoeffs, double *work, size_t nwork, rm_orthopoly_error *detail);
int32_t rm_orthopoly_zernike_fit_f32(int32_t order, int32_t norm, const float *xs, const float *ys, const float *values, size_t npoints, float *coeffs, size_t ncoeffs, float *work, size_t nwork, rm_orthopoly_error *detail);
/* Rms wavefront error, piston left out; statuses 0,1,2,4,6. */
int32_t rm_orthopoly_zernike_rms(const double *coeffs, size_t ncoeffs, int32_t order, int32_t norm, double *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_zernike_rms_f32(const float *coeffs, size_t ncoeffs, int32_t order, int32_t norm, float *out, rm_orthopoly_error *detail);
/* Rms wavefront error, piston kept; statuses 0,1,2,4,6. */
int32_t rm_orthopoly_zernike_rms_total(const double *coeffs, size_t ncoeffs, int32_t order, int32_t norm, double *out, rm_orthopoly_error *detail);
int32_t rm_orthopoly_zernike_rms_total_f32(const float *coeffs, size_t ncoeffs, int32_t order, int32_t norm, float *out, rm_orthopoly_error *detail);
/* Work length for the zernike fit calls, (ncoeffs + 1)^2; no status return. */
size_t rm_orthopoly_zernike_fit_work_len(size_t ncoeffs);
/* Index j to (n, m); statuses 0,1,2,6. */
int32_t rm_orthopoly_zernike_osa_to_nm(size_t j, size_t *n, ptrdiff_t *m, rm_orthopoly_error *detail);
int32_t rm_orthopoly_zernike_noll_to_nm(size_t j, size_t *n, ptrdiff_t *m, rm_orthopoly_error *detail);
/* (n, m) to index j; statuses 0,1,2,6. */
int32_t rm_orthopoly_zernike_nm_to_osa(size_t n, ptrdiff_t m, size_t *j, rm_orthopoly_error *detail);
int32_t rm_orthopoly_zernike_nm_to_noll(size_t n, ptrdiff_t m, size_t *j, rm_orthopoly_error *detail);
/* Static status name ("unknown" for unrecognized codes); no status return. */
const char *rm_orthopoly_status_name(int32_t status);
/* Static core version string; no status return. */
const char *rm_orthopoly_version(void);
/* Largest supported polynomial order; no status return. */
size_t rm_orthopoly_max_order(void);
/* BEGIN GENERATED NUMBER FORMS */
typedef struct rm_ratio { int64_t num; int64_t den; } rm_ratio;
int32_t rm_orthopoly_assoc_legendre_p_ratio(size_t l, size_t m, rm_ratio x, int32_t phase, double * out, rm_orthopoly_error * detail);
int32_t rm_orthopoly_assoc_legendre_p_i64(size_t l, size_t m, int64_t x, int32_t phase, double * out, rm_orthopoly_error * detail);
int32_t rm_orthopoly_assoc_legendre_p_orthonormal_ratio(size_t l, size_t m, rm_ratio x, int32_t phase, double * out, rm_orthopoly_error * detail);
int32_t rm_orthopoly_assoc_legendre_p_orthonormal_i64(size_t l, size_t m, int64_t x, int32_t phase, double * out, rm_orthopoly_error * detail);
int32_t rm_orthopoly_assoc_legendre_p_schmidt_ratio(size_t l, size_t m, rm_ratio x, int32_t phase, double * out, rm_orthopoly_error * detail);
int32_t rm_orthopoly_assoc_legendre_p_schmidt_i64(size_t l, size_t m, int64_t x, int32_t phase, double * out, rm_orthopoly_error * detail);
int32_t rm_orthopoly_assoc_legendre_p_with_dtheta_ratio(size_t l, size_t m, rm_ratio theta, int32_t phase, double * value, double * dtheta, rm_orthopoly_error * detail);
int32_t rm_orthopoly_assoc_legendre_p_with_dtheta_i64(size_t l, size_t m, int64_t theta, int32_t phase, double * value, double * dtheta, rm_orthopoly_error * detail);
int32_t rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta_ratio(size_t l, size_t m, rm_ratio theta, int32_t phase, double * value, double * dtheta, rm_orthopoly_error * detail);
int32_t rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta_i64(size_t l, size_t m, int64_t theta, int32_t phase, double * value, double * dtheta, rm_orthopoly_error * detail);
int32_t rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta_ratio(size_t l, size_t m, rm_ratio theta, int32_t phase, double * value, double * dtheta, rm_orthopoly_error * detail);
int32_t rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta_i64(size_t l, size_t m, int64_t theta, int32_t phase, double * value, double * dtheta, rm_orthopoly_error * detail);
int32_t rm_orthopoly_complex_spherical_harmonic_ratio(size_t l, ptrdiff_t m, rm_ratio theta, rm_ratio phi, int32_t phase, double * re, double * im, rm_orthopoly_error * detail);
int32_t rm_orthopoly_complex_spherical_harmonic_i64(size_t l, ptrdiff_t m, int64_t theta, int64_t phi, int32_t phase, double * re, double * im, rm_orthopoly_error * detail);
int32_t rm_orthopoly_real_spherical_harmonic_ratio(size_t l, ptrdiff_t m, rm_ratio theta, rm_ratio phi, int32_t phase, double * out, rm_orthopoly_error * detail);
int32_t rm_orthopoly_real_spherical_harmonic_i64(size_t l, ptrdiff_t m, int64_t theta, int64_t phi, int32_t phase, double * out, rm_orthopoly_error * detail);
int32_t rm_orthopoly_chebyshev_t_ratio(size_t n, rm_ratio x, double * out, rm_orthopoly_error * detail);
int32_t rm_orthopoly_chebyshev_t_i64(size_t n, int64_t x, double * out, rm_orthopoly_error * detail);
int32_t rm_orthopoly_chebyshev_t_with_derivative_ratio(size_t n, rm_ratio x, double * value, double * derivative, rm_orthopoly_error * detail);
int32_t rm_orthopoly_chebyshev_t_with_derivative_i64(size_t n, int64_t x, double * value, double * derivative, rm_orthopoly_error * detail);
int32_t rm_orthopoly_chebyshev_u_ratio(size_t n, rm_ratio x, double * out, rm_orthopoly_error * detail);
int32_t rm_orthopoly_chebyshev_u_i64(size_t n, int64_t x, double * out, rm_orthopoly_error * detail);
int32_t rm_orthopoly_chebyshev_u_with_derivative_ratio(size_t n, rm_ratio x, double * value, double * derivative, rm_orthopoly_error * detail);
int32_t rm_orthopoly_chebyshev_u_with_derivative_i64(size_t n, int64_t x, double * value, double * derivative, rm_orthopoly_error * detail);
int32_t rm_orthopoly_gegenbauer_c_ratio(size_t n, rm_ratio lambda, rm_ratio x, double * out, rm_orthopoly_error * detail);
int32_t rm_orthopoly_gegenbauer_c_i64(size_t n, int64_t lambda, int64_t x, double * out, rm_orthopoly_error * detail);
int32_t rm_orthopoly_gegenbauer_c_with_derivative_ratio(size_t n, rm_ratio lambda, rm_ratio x, double * value, double * derivative, rm_orthopoly_error * detail);
int32_t rm_orthopoly_gegenbauer_c_with_derivative_i64(size_t n, int64_t lambda, int64_t x, double * value, double * derivative, rm_orthopoly_error * detail);
int32_t rm_orthopoly_hermite_h_ratio(size_t n, rm_ratio x, double * out, rm_orthopoly_error * detail);
int32_t rm_orthopoly_hermite_h_i64(size_t n, int64_t x, double * out, rm_orthopoly_error * detail);
int32_t rm_orthopoly_hermite_h_with_derivative_ratio(size_t n, rm_ratio x, double * value, double * derivative, rm_orthopoly_error * detail);
int32_t rm_orthopoly_hermite_h_with_derivative_i64(size_t n, int64_t x, double * value, double * derivative, rm_orthopoly_error * detail);
int32_t rm_orthopoly_hermite_he_ratio(size_t n, rm_ratio x, double * out, rm_orthopoly_error * detail);
int32_t rm_orthopoly_hermite_he_i64(size_t n, int64_t x, double * out, rm_orthopoly_error * detail);
int32_t rm_orthopoly_hermite_he_with_derivative_ratio(size_t n, rm_ratio x, double * value, double * derivative, rm_orthopoly_error * detail);
int32_t rm_orthopoly_hermite_he_with_derivative_i64(size_t n, int64_t x, double * value, double * derivative, rm_orthopoly_error * detail);
int32_t rm_orthopoly_jacobi_p_ratio(size_t n, rm_ratio alpha, rm_ratio beta, rm_ratio x, double * out, rm_orthopoly_error * detail);
int32_t rm_orthopoly_jacobi_p_i64(size_t n, int64_t alpha, int64_t beta, int64_t x, double * out, rm_orthopoly_error * detail);
int32_t rm_orthopoly_jacobi_p_with_derivative_ratio(size_t n, rm_ratio alpha, rm_ratio beta, rm_ratio x, double * value, double * derivative, rm_orthopoly_error * detail);
int32_t rm_orthopoly_jacobi_p_with_derivative_i64(size_t n, int64_t alpha, int64_t beta, int64_t x, double * value, double * derivative, rm_orthopoly_error * detail);
int32_t rm_orthopoly_laguerre_l_ratio(size_t n, rm_ratio x, double * out, rm_orthopoly_error * detail);
int32_t rm_orthopoly_laguerre_l_i64(size_t n, int64_t x, double * out, rm_orthopoly_error * detail);
int32_t rm_orthopoly_laguerre_l_with_derivative_ratio(size_t n, rm_ratio x, double * value, double * derivative, rm_orthopoly_error * detail);
int32_t rm_orthopoly_laguerre_l_with_derivative_i64(size_t n, int64_t x, double * value, double * derivative, rm_orthopoly_error * detail);
int32_t rm_orthopoly_gen_laguerre_l_ratio(size_t n, rm_ratio alpha, rm_ratio x, double * out, rm_orthopoly_error * detail);
int32_t rm_orthopoly_gen_laguerre_l_i64(size_t n, int64_t alpha, int64_t x, double * out, rm_orthopoly_error * detail);
int32_t rm_orthopoly_gen_laguerre_l_with_derivative_ratio(size_t n, rm_ratio alpha, rm_ratio x, double * value, double * derivative, rm_orthopoly_error * detail);
int32_t rm_orthopoly_gen_laguerre_l_with_derivative_i64(size_t n, int64_t alpha, int64_t x, double * value, double * derivative, rm_orthopoly_error * detail);
int32_t rm_orthopoly_legendre_p_ratio(size_t n, rm_ratio x, double * out, rm_orthopoly_error * detail);
int32_t rm_orthopoly_legendre_p_i64(size_t n, int64_t x, double * out, rm_orthopoly_error * detail);
int32_t rm_orthopoly_legendre_p_with_derivative_ratio(size_t n, rm_ratio x, double * value, double * derivative, rm_orthopoly_error * detail);
int32_t rm_orthopoly_legendre_p_with_derivative_i64(size_t n, int64_t x, double * value, double * derivative, rm_orthopoly_error * detail);
int32_t rm_orthopoly_zernike_radial_ratio(size_t n, ptrdiff_t m, rm_ratio rho, double * out, rm_orthopoly_error * detail);
int32_t rm_orthopoly_zernike_radial_i64(size_t n, ptrdiff_t m, int64_t rho, double * out, rm_orthopoly_error * detail);
int32_t rm_orthopoly_zernike_radial_with_derivative_ratio(size_t n, ptrdiff_t m, rm_ratio rho, double * value, double * derivative, rm_orthopoly_error * detail);
int32_t rm_orthopoly_zernike_radial_with_derivative_i64(size_t n, ptrdiff_t m, int64_t rho, double * value, double * derivative, rm_orthopoly_error * detail);
int32_t rm_orthopoly_zernike_ratio(size_t n, ptrdiff_t m, rm_ratio rho, rm_ratio theta, int32_t norm, double * out, rm_orthopoly_error * detail);
int32_t rm_orthopoly_zernike_i64(size_t n, ptrdiff_t m, int64_t rho, int64_t theta, int32_t norm, double * out, rm_orthopoly_error * detail);
int32_t rm_orthopoly_zernike_with_gradient_ratio(size_t n, ptrdiff_t m, rm_ratio x, rm_ratio y, int32_t norm, double * value, double * dx, double * dy, rm_orthopoly_error * detail);
int32_t rm_orthopoly_zernike_with_gradient_i64(size_t n, ptrdiff_t m, int64_t x, int64_t y, int32_t norm, double * value, double * dx, double * dy, rm_orthopoly_error * detail);
/* END GENERATED NUMBER FORMS */
#ifdef __cplusplus
}
#endif
#endif
