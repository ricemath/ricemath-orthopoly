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
#define EVAL(T, S, F, P, EXPECTED) { \
    T value = 0; \
    T v = 0; \
    T d = 0; \
    T eval_out[4] = {0}; \
    context = #F #S; \
    CHECK(FN(F, S)(3, P (T)0.5, &value, &detail) == 0); \
    CLOSE(value, EXPECTED); \
    CHECK(FN(CAT(F, _with_derivative), S)(3, P (T)0.5, &v, &d, &detail) == 0); \
    CLOSE(v, value); \
    CHECK(FN(CAT(F, _all), S)(P (T)0.5, eval_out, 4, &detail) == 0); \
    CHECK(eval_out[0] == 1); CLOSE(eval_out[3], value); \
    eval_values[eval_index] = value; eval_derivatives[eval_index++] = d; \
}
#define RULE(T, S, F, P, WORK, FAMILY, A, B) { \
    T alpha = 0; \
    T mass = 0; \
    context = #F #S; \
    CHECK(FN(F, S)(P nodes, weights, WORK count, &detail) == 0); \
    CHECK(FN(recurrence_coefficients, S)(FAMILY, A, B, 0, &alpha, &mass, &detail) == 0); \
    CHECK(fabs((double)CAT(rule_sum, S)(nodes, weights) - (double)mass) <= 8 * tol * fmax(1, fabs((double)mass))); \
}
#define WORK work,
#define HALF 0.5,
#define LAMBDA 0.75,
#define JACOBI 0.5, -0.25,
#define DISCRETE(T, S, F) { \
    context = #F #S; \
    CHECK(FN(F, S)(dn, dw, 2, a, b, 2, discrete_work, &detail) == 0); \
    CLOSE(a[0], 0); CLOSE(a[1], 0); CLOSE(b[0], 2); CLOSE(b[1], 1); \
}
/* Point values, derivatives and sequences of every family. */
#define RUN_EVAL(T, S, TOL) static void CAT(run_eval, S)(void) { \
    const double tol = TOL; \
    rm_orthopoly_error detail = {0}; \
    T out = 0; \
    T eval_values[9] = {0}; \
    T eval_derivatives[9] = {0}; \
    size_t i; \
    size_t eval_index = 0; \
    typedef T scalar; \
    int32_t (*typed_value)(size_t, scalar, scalar *, rm_orthopoly_error *) = FN(legendre_p, S); \
    EVAL(T, S, legendre_p, NONE, -0.4375) \
    EVAL(T, S, chebyshev_t, NONE, -1) \
    EVAL(T, S, chebyshev_u, NONE, -1) \
    EVAL(T, S, hermite_h, NONE, -5) \
    EVAL(T, S, hermite_he, NONE, -1.375) \
    EVAL(T, S, laguerre_l, NONE, -0.875 / 6) \
    EVAL(T, S, gen_laguerre_l, ZERO, -0.875 / 6) \
    EVAL(T, S, gegenbauer_c, ONE, -1) \
    EVAL(T, S, jacobi_p, TWO_ZERO, -0.4375) \
    context = "derivatives" #S; \
    CLOSE(eval_derivatives[0], 0.375); CLOSE(eval_derivatives[4], -2.25); \
    context = "family identities" #S; \
    CLOSE(eval_values[6], eval_values[5]); CLOSE(eval_values[7], eval_values[2]); \
    CLOSE(eval_values[8], eval_values[0]); \
    context = "typed function pointer" #S; \
    CHECK(typed_value(3, (T)0.5, &out, &detail) == 0); \
    for (i = 0; i < 8; ++i) { CHECK(FN(family_check, S)((int32_t)i, (T)0.5, (T)0.5, &detail) == 0); } \
}
/* Family metadata, recurrence coefficients and series. */
#define RUN_FAMILY(T, S, TOL) static void CAT(run_family, S)(void) { \
    const double tol = TOL; \
    rm_orthopoly_error detail = {0}; \
    T a[5] = {0}; \
    T b[5] = {0}; \
    T coeffs[3] = {1, 2, 3}; \
    T out = 0; \
    T lo = 0; \
    T hi = 0; \
    int32_t symmetric = -1; \
    context = "family/recurrence/series" #S; \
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
}
/* Increasing nodes and positive weights; returns the sum of the weights. */
#define RULE_SUM(T, S) static T CAT(rule_sum, S)(const T *nodes, const T *weights) { \
    T sum = 0; \
    size_t i; \
    for (i = 0; i < 5; ++i) { \
        CHECK(i == 0 || nodes[i] > nodes[i - 1]); \
        CHECK(weights[i] > 0); sum += weights[i]; \
    } \
    return sum; \
}
/* Every Gauss rule at five points. */
#define RUN_RULES(T, S, TOL) static void CAT(run_rules, S)(void) { \
    const double tol = TOL; \
    rm_orthopoly_error detail = {0}; \
    T nodes[5] = {0}; \
    T weights[5] = {0}; \
    T work[5] = {0}; \
    const size_t count = 5; \
    RULE(T, S, gauss_legendre,NONE, NONE, 0, 0, 0) \
    RULE(T, S, gauss_chebyshev_t, NONE, NONE, 1, 0, 0) \
    RULE(T, S, gauss_chebyshev_u, NONE, NONE, 2, 0, 0) \
    RULE(T, S, gauss_lobatto_legendre, NONE, NONE, 0, 0, 0) \
    RULE(T, S, gauss_radau_legendre, NONE, NONE, 0, 0, 0) \
    RULE(T, S, gauss_hermite, NONE, WORK, 3, 0, 0) \
    RULE(T, S, gauss_hermite_e, NONE, WORK, 4, 0, 0) \
    RULE(T, S, gauss_laguerre, NONE, WORK, 5, 0, 0) \
    RULE(T, S, gauss_gen_laguerre, HALF, WORK, 5, (T)0.5, 0) \
    RULE(T, S, gauss_gegenbauer, LAMBDA, WORK, 6, (T)0.75, 0) \
    RULE(T, S, gauss_jacobi, JACOBI, WORK, 7, (T)0.5, (T)-0.25) \
}
/* Small rules, a rule from a recurrence, and the discrete procedures. */
#define RUN_SMALL(T, S, TOL) static void CAT(run_small, S)(void) { \
    const double tol = TOL; \
    rm_orthopoly_error detail = {0}; \
    T nodes[5] = {0}; \
    T weights[5] = {0}; \
    T work[5] = {0}; \
    T a[5] = {0}; \
    T b[5] = {0}; \
    T rn[5] = {0}; \
    T rw[5] = {0}; \
    T dn[2] = {-1, 1}; \
    T dw[2] = {1, 1}; \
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
    DISCRETE(T, S, stieltjes) \
    DISCRETE(T, S, lanczos) \
}
/* Status codes and error details. */
#define RUN_ERRORS(T, S) static void CAT(run_errors, S)(void) { \
    rm_orthopoly_error detail = {0}; \
    T nodes[5] = {0}; \
    T weights[5] = {0}; \
    T a[5] = {0}; \
    T b[5] = {0}; \
    T dn[2] = {-1, 1}; \
    T dw[2] = {1, 1}; \
    T discrete_work[4] = {0}; \
    T out = 123; \
    context = "errors" #S; \
    CHECK(FN(legendre_p, S)(3, (T)0.5, NULL, &detail) == 6); \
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
}
#define RUN(T, S, TOL) \
    RUN_EVAL(T, S, TOL) \
    RUN_FAMILY(T, S, TOL) \
    RULE_SUM(T, S) \
    RUN_RULES(T, S, TOL) \
    RUN_SMALL(T, S, TOL) \
    RUN_ERRORS(T, S) \
    static void CAT(run, S)(void) { \
        CAT(run_eval, S)(); \
        CAT(run_family, S)(); \
        CAT(run_rules, S)(); \
        CAT(run_small, S)(); \
        CAT(run_errors, S)(); \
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
