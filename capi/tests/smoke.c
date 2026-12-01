/* C99 integration checks for every exported C API function. */
#include "ricemath_orthopoly.h"
#include <math.h>
#include <stdio.h>
#include <string.h>

static unsigned checks;
static int failed;
static const char *context;
static void check(int ok, const char *expression) {
    ++checks;
    if (!ok) {
        printf("FAIL %s: %s\n", context, expression);
        failed = 1;
    }
}
#define CHECK(c) check((c), #c)
#define CLOSE(a, b) CHECK(fabs((double)(a) - (double)(b)) <= tol * fmax(1, fabs((double)(b))))
#define CAT_(a, b) a##b
#define CAT(a, b) CAT_(a, b)
#define FN(f, s) CAT(rm_orthopoly_, CAT(f, s))
#define NONE
#define ZERO 0,
#define ONE 1,
#define TWO_ZERO 0, 0,
<<<<<<< HEAD
#define EVAL(T, S, F, P, EXPECTED) static T CAT(CAT(eval_, F), S)(double tol) { \
=======
#define EVAL(T, S, F, P, EXPECTED) do { \
>>>>>>> origin/dev-002
    T value = 0; \
    T v = 0; \
    T d = 0; \
    T eval_out[4] = {0}; \
<<<<<<< HEAD
    rm_orthopoly_error detail = {0}; \
=======
>>>>>>> origin/dev-002
    context = #F #S; \
    CHECK(FN(F, S)(3, P (T)0.5, &value, &detail) == 0); \
    CLOSE(value, EXPECTED); \
    CHECK(FN(CAT(F, _with_derivative), S)(3, P (T)0.5, &v, &d, &detail) == 0); \
    CLOSE(v, value); \
    if (strcmp(#F, "legendre_p") == 0) { CLOSE(d, 0.375); } \
    if (strcmp(#F, "hermite_he") == 0) { CLOSE(d, -2.25); } \
    CHECK(FN(CAT(F, _all), S)(P (T)0.5, eval_out, 4, &detail) == 0); \
<<<<<<< HEAD
    CHECK(eval_out[0] == 1); CLOSE(eval_out[3], value); \
    return value; \
}
#define RULE(T, S, F, CALL, FAMILY, A, B) do { \
=======
    CHECK(eval_out[0] == 1); CLOSE(eval_out[3], value); eval_values[eval_index++] = value; \
} while (0)
#define RULE(T, S, F, P, W_ARGS, FAMILY, A, B) do { \
>>>>>>> origin/dev-002
    T sum = 0; \
    T mass = 0; \
    T alpha = 0; \
    context = #F #S; \
<<<<<<< HEAD
    CHECK((CALL) == 0); \
    sum = CAT(check_rule_nodes, S)(nodes, weights); \
    CHECK(FN(recurrence_coefficients, S)(FAMILY, A, B, 0, &alpha, &mass, &detail) == 0); \
    CHECK(fabs((double)sum - (double)mass) <= 8 * tol * fmax(1, fabs((double)mass))); \
} while (0)
=======
    CHECK(FN(F, S)(P nodes, weights, W_ARGS(5), &detail) == 0); \
    for (i = 0; i < 5; ++i) { \
        if (i) { CHECK(nodes[i] > nodes[i - 1]); } \
        CHECK(weights[i] > 0); sum += weights[i]; \
    } \
    CHECK(FN(recurrence_coefficients, S)((FAMILY), (A), (B), 0, &alpha, &mass, &detail) == 0); \
    CHECK(fabs((double)sum - (double)mass) <= 8 * tol * fmax(1, fabs((double)mass))); \
} while (0)
#define WITH_WORK(n) work, (n)
#define WITHOUT_WORK(n) (n)
#define HALF 0.5,
#define LAMBDA 0.75,
#define JACOBI 0.5, -0.25,
>>>>>>> origin/dev-002
#define DISCRETE(T, S, F) do { \
    context = #F #S; \
    CHECK(FN(F, S)(dn, dw, 2, a, b, 2, discrete_work, &detail) == 0); \
    CLOSE(a[0], 0); CLOSE(a[1], 0); CLOSE(b[0], 2); CLOSE(b[1], 1); \
} while (0)
#define RUN(T, S, TOL) \
<<<<<<< HEAD
    EVAL(T, S, legendre_p, NONE, -0.4375) \
    EVAL(T, S, chebyshev_t, NONE, -1) \
    EVAL(T, S, chebyshev_u, NONE, -1) \
    EVAL(T, S, hermite_h, NONE, -5) \
    EVAL(T, S, hermite_he, NONE, -1.375) \
    EVAL(T, S, laguerre_l, NONE, -0.875 / 6) \
    EVAL(T, S, gen_laguerre_l, ZERO, -0.875 / 6) \
    EVAL(T, S, gegenbauer_c, ONE, -1) \
    EVAL(T, S, jacobi_p, TWO_ZERO, -0.4375) \
static T CAT(check_rule_nodes, S)(const T *nodes, const T *weights) { \
    T sum = 0; \
    size_t i; \
    for (i = 0; i < 5; ++i) { \
        if (i) { CHECK(nodes[i] > nodes[i - 1]); } \
        CHECK(weights[i] > 0); sum += weights[i]; \
    } \
    return sum; \
} \
static void CAT(run_evaluations, S)(void) { \
    const double tol = TOL; \
    T eval_values[9] = {0}; \
    eval_values[0] = CAT(eval_legendre_p, S)(tol); \
    eval_values[1] = CAT(eval_chebyshev_t, S)(tol); \
    eval_values[2] = CAT(eval_chebyshev_u, S)(tol); \
    eval_values[3] = CAT(eval_hermite_h, S)(tol); \
    eval_values[4] = CAT(eval_hermite_he, S)(tol); \
    eval_values[5] = CAT(eval_laguerre_l, S)(tol); \
    eval_values[6] = CAT(eval_gen_laguerre_l, S)(tol); \
    eval_values[7] = CAT(eval_gegenbauer_c, S)(tol); \
    eval_values[8] = CAT(eval_jacobi_p, S)(tol); \
    context = "family identities" #S; \
    CLOSE(eval_values[6], eval_values[5]); CLOSE(eval_values[7], eval_values[2]); \
    CLOSE(eval_values[8], eval_values[0]); \
} \
static void CAT(run_family, S)(void) { \
    typedef T value_type; \
    const double tol = TOL; \
    rm_orthopoly_error detail = {0}; \
    T a[5] = {0}; \
    T b[5] = {0}; \
    const T coeffs[3] = {1, 2, 3}; \
    T out = 0; \
    T lo = 0; \
    T hi = 0; \
    int32_t symmetric = -1; \
    size_t i; \
    int32_t (*typed_value)(size_t, value_type, value_type *, rm_orthopoly_error *) = FN(legendre_p, S); \
=======
typedef T CAT(scalar, S); \
static void CAT(test_legendre_p, S)(double tol, T eval_values[1]) { \
    rm_orthopoly_error detail = {0}; \
    size_t eval_index = 0; \
    EVAL(T, S, legendre_p, NONE, -0.4375); \
} \
static void CAT(test_chebyshev_t, S)(double tol, T eval_values[1]) { \
    rm_orthopoly_error detail = {0}; \
    size_t eval_index = 0; \
    EVAL(T, S, chebyshev_t, NONE, -1); \
} \
static void CAT(test_chebyshev_u, S)(double tol, T eval_values[1]) { \
    rm_orthopoly_error detail = {0}; \
    size_t eval_index = 0; \
    EVAL(T, S, chebyshev_u, NONE, -1); \
} \
static void CAT(test_hermite_h, S)(double tol, T eval_values[1]) { \
    rm_orthopoly_error detail = {0}; \
    size_t eval_index = 0; \
    EVAL(T, S, hermite_h, NONE, -5); \
} \
static void CAT(test_hermite_he, S)(double tol, T eval_values[1]) { \
    rm_orthopoly_error detail = {0}; \
    size_t eval_index = 0; \
    EVAL(T, S, hermite_he, NONE, -1.375); \
} \
static void CAT(test_laguerre_l, S)(double tol, T eval_values[1]) { \
    rm_orthopoly_error detail = {0}; \
    size_t eval_index = 0; \
    EVAL(T, S, laguerre_l, NONE, -0.875 / 6); \
} \
static void CAT(test_gen_laguerre_l, S)(double tol, T eval_values[1]) { \
    rm_orthopoly_error detail = {0}; \
    size_t eval_index = 0; \
    EVAL(T, S, gen_laguerre_l, ZERO, -0.875 / 6); \
} \
static void CAT(test_gegenbauer_c, S)(double tol, T eval_values[1]) { \
    rm_orthopoly_error detail = {0}; \
    size_t eval_index = 0; \
    EVAL(T, S, gegenbauer_c, ONE, -1); \
} \
static void CAT(test_jacobi_p, S)(double tol, T eval_values[1]) { \
    rm_orthopoly_error detail = {0}; \
    size_t eval_index = 0; \
    EVAL(T, S, jacobi_p, TWO_ZERO, -0.4375); \
} \
static void CAT(test_gauss_legendre, S)(double tol) { \
    rm_orthopoly_error detail = {0}; \
    T nodes[5] = {0}; \
    T weights[5] = {0}; \
    size_t i; \
    RULE(T, S, gauss_legendre, NONE, WITHOUT_WORK, 0, 0, 0); \
} \
static void CAT(test_gauss_chebyshev_t, S)(double tol) { \
    rm_orthopoly_error detail = {0}; \
    T nodes[5] = {0}; \
    T weights[5] = {0}; \
    size_t i; \
    RULE(T, S, gauss_chebyshev_t, NONE, WITHOUT_WORK, 1, 0, 0); \
} \
static void CAT(test_gauss_chebyshev_u, S)(double tol) { \
    rm_orthopoly_error detail = {0}; \
    T nodes[5] = {0}; \
    T weights[5] = {0}; \
    size_t i; \
    RULE(T, S, gauss_chebyshev_u, NONE, WITHOUT_WORK, 2, 0, 0); \
} \
static void CAT(test_gauss_lobatto_legendre, S)(double tol) { \
    rm_orthopoly_error detail = {0}; \
    T nodes[5] = {0}; \
    T weights[5] = {0}; \
    size_t i; \
    RULE(T, S, gauss_lobatto_legendre, NONE, WITHOUT_WORK, 0, 0, 0); \
} \
static void CAT(test_gauss_radau_legendre, S)(double tol) { \
    rm_orthopoly_error detail = {0}; \
    T nodes[5] = {0}; \
    T weights[5] = {0}; \
    size_t i; \
    RULE(T, S, gauss_radau_legendre, NONE, WITHOUT_WORK, 0, 0, 0); \
} \
static void CAT(test_gauss_hermite, S)(double tol) { \
    rm_orthopoly_error detail = {0}; \
    T nodes[5] = {0}; \
    T weights[5] = {0}; \
    T work[5] = {0}; \
    size_t i; \
    RULE(T, S, gauss_hermite, NONE, WITH_WORK, 3, 0, 0); \
} \
static void CAT(test_gauss_hermite_e, S)(double tol) { \
    rm_orthopoly_error detail = {0}; \
    T nodes[5] = {0}; \
    T weights[5] = {0}; \
    T work[5] = {0}; \
    size_t i; \
    RULE(T, S, gauss_hermite_e, NONE, WITH_WORK, 4, 0, 0); \
} \
static void CAT(test_gauss_laguerre, S)(double tol) { \
    rm_orthopoly_error detail = {0}; \
    T nodes[5] = {0}; \
    T weights[5] = {0}; \
    T work[5] = {0}; \
    size_t i; \
    RULE(T, S, gauss_laguerre, NONE, WITH_WORK, 5, 0, 0); \
} \
static void CAT(test_gauss_gen_laguerre, S)(double tol) { \
    rm_orthopoly_error detail = {0}; \
    T nodes[5] = {0}; \
    T weights[5] = {0}; \
    T work[5] = {0}; \
    size_t i; \
    RULE(T, S, gauss_gen_laguerre, HALF, WITH_WORK, 5, (T)0.5, 0); \
} \
static void CAT(test_gauss_gegenbauer, S)(double tol) { \
    rm_orthopoly_error detail = {0}; \
    T nodes[5] = {0}; \
    T weights[5] = {0}; \
    T work[5] = {0}; \
    size_t i; \
    RULE(T, S, gauss_gegenbauer, LAMBDA, WITH_WORK, 6, (T)0.75, 0); \
} \
static void CAT(test_gauss_jacobi, S)(double tol) { \
    rm_orthopoly_error detail = {0}; \
    T nodes[5] = {0}; \
    T weights[5] = {0}; \
    T work[5] = {0}; \
    size_t i; \
    RULE(T, S, gauss_jacobi, JACOBI, WITH_WORK, 7, (T)0.5, (T)-0.25); \
} \
static void CAT(test_family, S)(double tol) { \
    rm_orthopoly_error detail = {0}; \
    T a[5] = {0}; \
    T b[5] = {0}; \
    T out = 0; \
    T lo = 0; \
    T hi = 0; \
    T coeffs[3] = {1, 2, 3}; \
    int32_t symmetric = -1; \
    size_t i; \
    int32_t (*typed_value)(size_t, CAT(scalar, S), CAT(scalar, S) *, rm_orthopoly_error *) = FN(legendre_p, S); \
>>>>>>> origin/dev-002
    context = "family/recurrence/series" #S; \
    CHECK(typed_value(3, (T)0.5, &out, &detail) == 0); \
    for (i = 0; i < 8; ++i) { CHECK(FN(family_check, S)((int32_t)i, (T)0.5, (T)0.5, &detail) == 0); } \
    CHECK(FN(family_support, S)(5, (T)0.5, (T)0.5, &lo, &hi) == 0); \
    CHECK(lo == 0); CHECK(isinf(hi) && hi > 0); \
    CHECK(FN(family_is_symmetric, S)(0, 0, 0, &symmetric) == 0); CHECK(symmetric == 1); \
    CHECK(FN(family_is_symmetric, S)(5, 0, 0, &symmetric) == 0); CHECK(symmetric == 0); \
    CHECK(FN(recurrence_coefficients, S)(3, 0, 0, 2, a, b, &detail) == 0); \
    CHECK(a[0] == 0); CLOSE(b[0], 1); \
    CHECK(FN(recurrence_table, S)(0, 0, 0, a, b, 3, &detail) == 0); \
    CLOSE(b[0], 2); CLOSE(b[1], 1.0 / 3); \
    CHECK(FN(chebyshev_series, S)(coeffs, 3, (T)0.5, &out, &detail) == 0); CLOSE(out, 0.5); \
    CHECK(FN(legendre_series, S)(coeffs, 3, (T)0.5, &out, &detail) == 0); CLOSE(out, 1.625); \
} \
<<<<<<< HEAD
static void CAT(run_rules, S)(void) { \
    const double tol = TOL; \
    rm_orthopoly_error detail = {0}; \
    T nodes[5] = {0}; \
    T weights[5] = {0}; \
    T work[5] = {0}; \
    RULE(T, S, gauss_legendre, FN(gauss_legendre, S)(nodes, weights, 5, &detail), 0, 0, 0); \
    RULE(T, S, gauss_chebyshev_t, FN(gauss_chebyshev_t, S)(nodes, weights, 5, &detail), 1, 0, 0); \
    RULE(T, S, gauss_chebyshev_u, FN(gauss_chebyshev_u, S)(nodes, weights, 5, &detail), 2, 0, 0); \
    RULE(T, S, gauss_lobatto_legendre, FN(gauss_lobatto_legendre, S)(nodes, weights, 5, &detail), 0, 0, 0); \
    RULE(T, S, gauss_radau_legendre, FN(gauss_radau_legendre, S)(nodes, weights, 5, &detail), 0, 0, 0); \
    RULE(T, S, gauss_hermite, FN(gauss_hermite, S)(nodes, weights, work, 5, &detail), 3, 0, 0); \
    RULE(T, S, gauss_hermite_e, FN(gauss_hermite_e, S)(nodes, weights, work, 5, &detail), 4, 0, 0); \
    RULE(T, S, gauss_laguerre, FN(gauss_laguerre, S)(nodes, weights, work, 5, &detail), 5, 0, 0); \
    RULE(T, S, gauss_gen_laguerre, FN(gauss_gen_laguerre, S)((T)0.5, nodes, weights, work, 5, &detail), 5, (T)0.5, 0); \
    RULE(T, S, gauss_gegenbauer, FN(gauss_gegenbauer, S)((T)0.75, nodes, weights, work, 5, &detail), 6, (T)0.75, 0); \
    RULE(T, S, gauss_jacobi, FN(gauss_jacobi, S)((T)0.5, (T)-0.25, nodes, weights, work, 5, &detail), 7, (T)0.5, (T)-0.25); \
} \
static void CAT(run_small_discrete, S)(void) { \
    const double tol = TOL; \
=======
static void CAT(test_small_rules, S)(double tol) { \
>>>>>>> origin/dev-002
    rm_orthopoly_error detail = {0}; \
    T nodes[5] = {0}; \
    T weights[5] = {0}; \
    T work[5] = {0}; \
    T a[5] = {0}; \
    T b[5] = {0}; \
    T rn[5] = {0}; \
    T rw[5] = {0}; \
<<<<<<< HEAD
    const T dn[2] = {-1, 1}; \
    const T dw[2] = {1, 1}; \
=======
    T dn[2] = {-1, 1}; \
    T dw[2] = {1, 1}; \
>>>>>>> origin/dev-002
    T discrete_work[4] = {0}; \
    size_t i; \
    context = "small rules/from recurrence" #S; \
    CHECK(FN(gauss_legendre, S)(nodes, weights, 2, &detail) == 0); \
    CLOSE(nodes[0], -0.5773502691896257); CLOSE(nodes[1], 0.5773502691896257); \
    CLOSE(weights[0], 1); CLOSE(weights[1], 1); \
    CHECK(FN(gauss_lobatto_legendre, S)(nodes, weights, 3, &detail) == 0); \
    CLOSE(nodes[0], -1); CLOSE(nodes[1], 0); CLOSE(nodes[2], 1); \
    CLOSE(weights[0], 1.0 / 3); CLOSE(weights[1], 4.0 / 3); CLOSE(weights[2], 1.0 / 3); \
    CHECK(FN(recurrence_table, S)(0, 0, 0, a, b, 5, &detail) == 0); \
    CHECK(FN(gauss_from_recurrence, S)(a, b, rn, rw, work, 5, &detail) == 0); \
    CHECK(FN(gauss_legendre, S)(nodes, weights, 5, &detail) == 0); \
    for (i = 0; i < 5; ++i) { \
        CHECK(fabs((double)rn[i] - (double)nodes[i]) <= 8 * tol * fmax(1, fabs((double)nodes[i]))); \
        CHECK(fabs((double)rw[i] - (double)weights[i]) <= 8 * tol * fmax(1, fabs((double)weights[i]))); \
    } \
    DISCRETE(T, S, stieltjes); DISCRETE(T, S, lanczos); \
} \
<<<<<<< HEAD
static void CAT(run_errors, S)(void) { \
    rm_orthopoly_error detail = {0}; \
    T nodes[5] = {0}; \
    T weights[5] = {0}; \
    T a[5] = {0}; \
    T b[5] = {0}; \
    const T dn[2] = {-1, 1}; \
    const T dw[2] = {1, 1}; \
    T out = 0; \
    T discrete_work[4] = {0}; \
=======
static void CAT(test_errors, S)(double tol) { \
    rm_orthopoly_error detail = {0}; \
    T out = 0; \
    T a[5] = {0}; \
    T b[5] = {0}; \
    T nodes[5] = {0}; \
    T weights[5] = {0}; \
    T dn[2] = {-1, 1}; \
    T dw[2] = {1, 1}; \
    T discrete_work[4] = {0}; \
    (void)tol; \
>>>>>>> origin/dev-002
    context = "errors" #S; \
    CHECK(FN(legendre_p, S)(3, (T)0.5, NULL, &detail) == 6); \
    out = 123; \
    CHECK(FN(legendre_p, S)(3, (T)NAN, &out, &detail) == 1); \
    CHECK(strcmp(detail.name, "x") == 0); CHECK(out == 123); \
    CHECK(FN(legendre_p, S)(rm_orthopoly_max_order() + 1, (T)0.5, &out, &detail) == 2); \
    CHECK(detail.value == rm_orthopoly_max_order() + 1); CHECK(detail.limit == rm_orthopoly_max_order()); \
    CHECK(FN(legendre_p_all, S)((T)0.5, a, 0, &detail) == 4); \
    CHECK(FN(family_check, S)(99, 0, 0, &detail) == 9); \
    CHECK(FN(gauss_lobatto_legendre, S)(nodes, weights, 1, &detail) == 1); \
    CHECK(FN(stieltjes, S)(dn, dw, 2, a, b, 3, discrete_work, &detail) == 3); \
    CHECK(detail.value == 3); CHECK(detail.limit == 2); \
    CHECK(FN(legendre_p, S)(3, (T)NAN, &out, NULL) == 1); \
} \
static void CAT(run, S)(void) { \
<<<<<<< HEAD
    CAT(run_evaluations, S)(); \
    CAT(run_family, S)(); \
    CAT(run_rules, S)(); \
    CAT(run_small_discrete, S)(); \
    CAT(run_errors, S)(); \
=======
    const double tol = (TOL); \
    T eval_values[9] = {0}; \
    CAT(test_legendre_p, S)(tol, &eval_values[0]); \
    CAT(test_chebyshev_t, S)(tol, &eval_values[1]); \
    CAT(test_chebyshev_u, S)(tol, &eval_values[2]); \
    CAT(test_hermite_h, S)(tol, &eval_values[3]); \
    CAT(test_hermite_he, S)(tol, &eval_values[4]); \
    CAT(test_laguerre_l, S)(tol, &eval_values[5]); \
    CAT(test_gen_laguerre_l, S)(tol, &eval_values[6]); \
    CAT(test_gegenbauer_c, S)(tol, &eval_values[7]); \
    CAT(test_jacobi_p, S)(tol, &eval_values[8]); \
    context = "family identities" #S; \
    CLOSE(eval_values[6], eval_values[5]); CLOSE(eval_values[7], eval_values[2]); \
    CLOSE(eval_values[8], eval_values[0]); \
    CAT(test_family, S)(tol); CAT(test_small_rules, S)(tol); CAT(test_errors, S)(tol); \
    CAT(test_gauss_legendre, S)(tol); \
    CAT(test_gauss_chebyshev_t, S)(tol); \
    CAT(test_gauss_chebyshev_u, S)(tol); \
    CAT(test_gauss_lobatto_legendre, S)(tol); \
    CAT(test_gauss_radau_legendre, S)(tol); \
    CAT(test_gauss_hermite, S)(tol); \
    CAT(test_gauss_hermite_e, S)(tol); \
    CAT(test_gauss_laguerre, S)(tol); \
    CAT(test_gauss_gen_laguerre, S)(tol); \
    CAT(test_gauss_gegenbauer, S)(tol); \
    CAT(test_gauss_jacobi, S)(tol); \
>>>>>>> origin/dev-002
}
RUN(double, , 1e-12)
RUN(float, _f32, 1e-5)

int main(void) {
    static const char *const names[] = {
        "ok", "invalid_input", "order_too_large", "length_mismatch", "empty_slice",
        "no_convergence", "null_pointer", "panic", "unknown_error", "unknown_family"
    };
    size_t i;
    run(); run_f32();
    context = "metadata/layout";
    for (i = 0; i < 10; ++i) { CHECK(strcmp(rm_orthopoly_status_name((int32_t)i), names[i]) == 0); }
    CHECK(strcmp(rm_orthopoly_status_name(99), "unknown") == 0);
    CHECK(rm_orthopoly_version()[0] != '\0'); CHECK(rm_orthopoly_max_order() == 1048576);
    CHECK(sizeof(rm_orthopoly_error) == 104);
    CHECK(offsetof(rm_orthopoly_error, value) == 0); CHECK(offsetof(rm_orthopoly_error, limit) == 8);
    CHECK(offsetof(rm_orthopoly_error, status) == 16); CHECK(offsetof(rm_orthopoly_error, name) == 20);
    CHECK(offsetof(rm_orthopoly_error, reason) == 40);
    printf("C99 smoke: %u checks\n", checks);
    return failed;
}
