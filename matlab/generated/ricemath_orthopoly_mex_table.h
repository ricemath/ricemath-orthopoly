/* Generated; do not edit. */
static int32_t call_legendre_p(const double *in, double *results, rm_orthopoly_error *detail) {
    double  out = 0;
    int32_t status = rm_orthopoly_legendre_p((size_t)in[0], (double)in[1], &out, detail);
    results[0] = (double)out;
    return status;
}
static int32_t call_legendre_p_f32(const double *in, double *results, rm_orthopoly_error *detail) {
    float  out = 0;
    int32_t status = rm_orthopoly_legendre_p_f32((size_t)in[0], (float)in[1], &out, detail);
    results[0] = (double)out;
    return status;
}
static int32_t call_legendre_p_with_derivative(const double *in, double *results, rm_orthopoly_error *detail) {
    double  value = 0;
    double  derivative = 0;
    int32_t status = rm_orthopoly_legendre_p_with_derivative((size_t)in[0], (double)in[1], &value, &derivative, detail);
    results[0] = (double)value;
    results[1] = (double)derivative;
    return status;
}
static int32_t call_legendre_p_with_derivative_f32(const double *in, double *results, rm_orthopoly_error *detail) {
    float  value = 0;
    float  derivative = 0;
    int32_t status = rm_orthopoly_legendre_p_with_derivative_f32((size_t)in[0], (float)in[1], &value, &derivative, detail);
    results[0] = (double)value;
    results[1] = (double)derivative;
    return status;
}
static int32_t call_chebyshev_t(const double *in, double *results, rm_orthopoly_error *detail) {
    double  out = 0;
    int32_t status = rm_orthopoly_chebyshev_t((size_t)in[0], (double)in[1], &out, detail);
    results[0] = (double)out;
    return status;
}
static int32_t call_chebyshev_t_f32(const double *in, double *results, rm_orthopoly_error *detail) {
    float  out = 0;
    int32_t status = rm_orthopoly_chebyshev_t_f32((size_t)in[0], (float)in[1], &out, detail);
    results[0] = (double)out;
    return status;
}
static int32_t call_chebyshev_t_with_derivative(const double *in, double *results, rm_orthopoly_error *detail) {
    double  value = 0;
    double  derivative = 0;
    int32_t status = rm_orthopoly_chebyshev_t_with_derivative((size_t)in[0], (double)in[1], &value, &derivative, detail);
    results[0] = (double)value;
    results[1] = (double)derivative;
    return status;
}
static int32_t call_chebyshev_t_with_derivative_f32(const double *in, double *results, rm_orthopoly_error *detail) {
    float  value = 0;
    float  derivative = 0;
    int32_t status = rm_orthopoly_chebyshev_t_with_derivative_f32((size_t)in[0], (float)in[1], &value, &derivative, detail);
    results[0] = (double)value;
    results[1] = (double)derivative;
    return status;
}
static int32_t call_chebyshev_u(const double *in, double *results, rm_orthopoly_error *detail) {
    double  out = 0;
    int32_t status = rm_orthopoly_chebyshev_u((size_t)in[0], (double)in[1], &out, detail);
    results[0] = (double)out;
    return status;
}
static int32_t call_chebyshev_u_f32(const double *in, double *results, rm_orthopoly_error *detail) {
    float  out = 0;
    int32_t status = rm_orthopoly_chebyshev_u_f32((size_t)in[0], (float)in[1], &out, detail);
    results[0] = (double)out;
    return status;
}
static int32_t call_chebyshev_u_with_derivative(const double *in, double *results, rm_orthopoly_error *detail) {
    double  value = 0;
    double  derivative = 0;
    int32_t status = rm_orthopoly_chebyshev_u_with_derivative((size_t)in[0], (double)in[1], &value, &derivative, detail);
    results[0] = (double)value;
    results[1] = (double)derivative;
    return status;
}
static int32_t call_chebyshev_u_with_derivative_f32(const double *in, double *results, rm_orthopoly_error *detail) {
    float  value = 0;
    float  derivative = 0;
    int32_t status = rm_orthopoly_chebyshev_u_with_derivative_f32((size_t)in[0], (float)in[1], &value, &derivative, detail);
    results[0] = (double)value;
    results[1] = (double)derivative;
    return status;
}
static int32_t call_hermite_h(const double *in, double *results, rm_orthopoly_error *detail) {
    double  out = 0;
    int32_t status = rm_orthopoly_hermite_h((size_t)in[0], (double)in[1], &out, detail);
    results[0] = (double)out;
    return status;
}
static int32_t call_hermite_h_f32(const double *in, double *results, rm_orthopoly_error *detail) {
    float  out = 0;
    int32_t status = rm_orthopoly_hermite_h_f32((size_t)in[0], (float)in[1], &out, detail);
    results[0] = (double)out;
    return status;
}
static int32_t call_hermite_h_with_derivative(const double *in, double *results, rm_orthopoly_error *detail) {
    double  value = 0;
    double  derivative = 0;
    int32_t status = rm_orthopoly_hermite_h_with_derivative((size_t)in[0], (double)in[1], &value, &derivative, detail);
    results[0] = (double)value;
    results[1] = (double)derivative;
    return status;
}
static int32_t call_hermite_h_with_derivative_f32(const double *in, double *results, rm_orthopoly_error *detail) {
    float  value = 0;
    float  derivative = 0;
    int32_t status = rm_orthopoly_hermite_h_with_derivative_f32((size_t)in[0], (float)in[1], &value, &derivative, detail);
    results[0] = (double)value;
    results[1] = (double)derivative;
    return status;
}
static int32_t call_hermite_he(const double *in, double *results, rm_orthopoly_error *detail) {
    double  out = 0;
    int32_t status = rm_orthopoly_hermite_he((size_t)in[0], (double)in[1], &out, detail);
    results[0] = (double)out;
    return status;
}
static int32_t call_hermite_he_f32(const double *in, double *results, rm_orthopoly_error *detail) {
    float  out = 0;
    int32_t status = rm_orthopoly_hermite_he_f32((size_t)in[0], (float)in[1], &out, detail);
    results[0] = (double)out;
    return status;
}
static int32_t call_hermite_he_with_derivative(const double *in, double *results, rm_orthopoly_error *detail) {
    double  value = 0;
    double  derivative = 0;
    int32_t status = rm_orthopoly_hermite_he_with_derivative((size_t)in[0], (double)in[1], &value, &derivative, detail);
    results[0] = (double)value;
    results[1] = (double)derivative;
    return status;
}
static int32_t call_hermite_he_with_derivative_f32(const double *in, double *results, rm_orthopoly_error *detail) {
    float  value = 0;
    float  derivative = 0;
    int32_t status = rm_orthopoly_hermite_he_with_derivative_f32((size_t)in[0], (float)in[1], &value, &derivative, detail);
    results[0] = (double)value;
    results[1] = (double)derivative;
    return status;
}
static int32_t call_laguerre_l(const double *in, double *results, rm_orthopoly_error *detail) {
    double  out = 0;
    int32_t status = rm_orthopoly_laguerre_l((size_t)in[0], (double)in[1], &out, detail);
    results[0] = (double)out;
    return status;
}
static int32_t call_laguerre_l_f32(const double *in, double *results, rm_orthopoly_error *detail) {
    float  out = 0;
    int32_t status = rm_orthopoly_laguerre_l_f32((size_t)in[0], (float)in[1], &out, detail);
    results[0] = (double)out;
    return status;
}
static int32_t call_laguerre_l_with_derivative(const double *in, double *results, rm_orthopoly_error *detail) {
    double  value = 0;
    double  derivative = 0;
    int32_t status = rm_orthopoly_laguerre_l_with_derivative((size_t)in[0], (double)in[1], &value, &derivative, detail);
    results[0] = (double)value;
    results[1] = (double)derivative;
    return status;
}
static int32_t call_laguerre_l_with_derivative_f32(const double *in, double *results, rm_orthopoly_error *detail) {
    float  value = 0;
    float  derivative = 0;
    int32_t status = rm_orthopoly_laguerre_l_with_derivative_f32((size_t)in[0], (float)in[1], &value, &derivative, detail);
    results[0] = (double)value;
    results[1] = (double)derivative;
    return status;
}
static int32_t call_gen_laguerre_l(const double *in, double *results, rm_orthopoly_error *detail) {
    double  out = 0;
    int32_t status = rm_orthopoly_gen_laguerre_l((size_t)in[0], (double)in[1], (double)in[2], &out, detail);
    results[0] = (double)out;
    return status;
}
static int32_t call_gen_laguerre_l_f32(const double *in, double *results, rm_orthopoly_error *detail) {
    float  out = 0;
    int32_t status = rm_orthopoly_gen_laguerre_l_f32((size_t)in[0], (float)in[1], (float)in[2], &out, detail);
    results[0] = (double)out;
    return status;
}
static int32_t call_gen_laguerre_l_with_derivative(const double *in, double *results, rm_orthopoly_error *detail) {
    double  value = 0;
    double  derivative = 0;
    int32_t status = rm_orthopoly_gen_laguerre_l_with_derivative((size_t)in[0], (double)in[1], (double)in[2], &value, &derivative, detail);
    results[0] = (double)value;
    results[1] = (double)derivative;
    return status;
}
static int32_t call_gen_laguerre_l_with_derivative_f32(const double *in, double *results, rm_orthopoly_error *detail) {
    float  value = 0;
    float  derivative = 0;
    int32_t status = rm_orthopoly_gen_laguerre_l_with_derivative_f32((size_t)in[0], (float)in[1], (float)in[2], &value, &derivative, detail);
    results[0] = (double)value;
    results[1] = (double)derivative;
    return status;
}
static int32_t call_gegenbauer_c(const double *in, double *results, rm_orthopoly_error *detail) {
    double  out = 0;
    int32_t status = rm_orthopoly_gegenbauer_c((size_t)in[0], (double)in[1], (double)in[2], &out, detail);
    results[0] = (double)out;
    return status;
}
static int32_t call_gegenbauer_c_f32(const double *in, double *results, rm_orthopoly_error *detail) {
    float  out = 0;
    int32_t status = rm_orthopoly_gegenbauer_c_f32((size_t)in[0], (float)in[1], (float)in[2], &out, detail);
    results[0] = (double)out;
    return status;
}
static int32_t call_gegenbauer_c_with_derivative(const double *in, double *results, rm_orthopoly_error *detail) {
    double  value = 0;
    double  derivative = 0;
    int32_t status = rm_orthopoly_gegenbauer_c_with_derivative((size_t)in[0], (double)in[1], (double)in[2], &value, &derivative, detail);
    results[0] = (double)value;
    results[1] = (double)derivative;
    return status;
}
static int32_t call_gegenbauer_c_with_derivative_f32(const double *in, double *results, rm_orthopoly_error *detail) {
    float  value = 0;
    float  derivative = 0;
    int32_t status = rm_orthopoly_gegenbauer_c_with_derivative_f32((size_t)in[0], (float)in[1], (float)in[2], &value, &derivative, detail);
    results[0] = (double)value;
    results[1] = (double)derivative;
    return status;
}
static int32_t call_jacobi_p(const double *in, double *results, rm_orthopoly_error *detail) {
    double  out = 0;
    int32_t status = rm_orthopoly_jacobi_p((size_t)in[0], (double)in[1], (double)in[2], (double)in[3], &out, detail);
    results[0] = (double)out;
    return status;
}
static int32_t call_jacobi_p_f32(const double *in, double *results, rm_orthopoly_error *detail) {
    float  out = 0;
    int32_t status = rm_orthopoly_jacobi_p_f32((size_t)in[0], (float)in[1], (float)in[2], (float)in[3], &out, detail);
    results[0] = (double)out;
    return status;
}
static int32_t call_jacobi_p_with_derivative(const double *in, double *results, rm_orthopoly_error *detail) {
    double  value = 0;
    double  derivative = 0;
    int32_t status = rm_orthopoly_jacobi_p_with_derivative((size_t)in[0], (double)in[1], (double)in[2], (double)in[3], &value, &derivative, detail);
    results[0] = (double)value;
    results[1] = (double)derivative;
    return status;
}
static int32_t call_jacobi_p_with_derivative_f32(const double *in, double *results, rm_orthopoly_error *detail) {
    float  value = 0;
    float  derivative = 0;
    int32_t status = rm_orthopoly_jacobi_p_with_derivative_f32((size_t)in[0], (float)in[1], (float)in[2], (float)in[3], &value, &derivative, detail);
    results[0] = (double)value;
    results[1] = (double)derivative;
    return status;
}
static int32_t call_family_check(const double *in, double *results, rm_orthopoly_error *detail) {
    int32_t status = rm_orthopoly_family_check((int32_t)in[0], (double)in[1], (double)in[2], detail);
    results[0] = (double)status;
    return status;
}
static int32_t call_family_check_f32(const double *in, double *results, rm_orthopoly_error *detail) {
    int32_t status = rm_orthopoly_family_check_f32((int32_t)in[0], (float)in[1], (float)in[2], detail);
    results[0] = (double)status;
    return status;
}
static int32_t call_family_support(const double *in, double *results, rm_orthopoly_error *detail) {
    double  lo = 0;
    double  hi = 0;
    int32_t status = rm_orthopoly_family_support((int32_t)in[0], (double)in[1], (double)in[2], &lo, &hi);
    (void)detail;
    results[0] = (double)lo;
    results[1] = (double)hi;
    return status;
}
static int32_t call_family_support_f32(const double *in, double *results, rm_orthopoly_error *detail) {
    float  lo = 0;
    float  hi = 0;
    int32_t status = rm_orthopoly_family_support_f32((int32_t)in[0], (float)in[1], (float)in[2], &lo, &hi);
    (void)detail;
    results[0] = (double)lo;
    results[1] = (double)hi;
    return status;
}
static int32_t call_family_is_symmetric(const double *in, double *results, rm_orthopoly_error *detail) {
    int32_t  out = 0;
    int32_t status = rm_orthopoly_family_is_symmetric((int32_t)in[0], (double)in[1], (double)in[2], &out);
    (void)detail;
    results[0] = (double)out;
    return status;
}
static int32_t call_family_is_symmetric_f32(const double *in, double *results, rm_orthopoly_error *detail) {
    int32_t  out = 0;
    int32_t status = rm_orthopoly_family_is_symmetric_f32((int32_t)in[0], (float)in[1], (float)in[2], &out);
    (void)detail;
    results[0] = (double)out;
    return status;
}
static int32_t call_recurrence_coefficients(const double *in, double *results, rm_orthopoly_error *detail) {
    double  alpha = 0;
    double  beta = 0;
    int32_t status = rm_orthopoly_recurrence_coefficients((int32_t)in[0], (double)in[1], (double)in[2], (size_t)in[3], &alpha, &beta, detail);
    results[0] = (double)alpha;
    results[1] = (double)beta;
    return status;
}
static int32_t call_recurrence_coefficients_f32(const double *in, double *results, rm_orthopoly_error *detail) {
    float  alpha = 0;
    float  beta = 0;
    int32_t status = rm_orthopoly_recurrence_coefficients_f32((int32_t)in[0], (float)in[1], (float)in[2], (size_t)in[3], &alpha, &beta, detail);
    results[0] = (double)alpha;
    results[1] = (double)beta;
    return status;
}
static const binding bindings[] = {
    {"legendre_p", "nd", 1, {"out"}, call_legendre_p, call_legendre_p_f32},
    {"legendre_p_with_derivative", "nd", 2, {"value", "derivative"}, call_legendre_p_with_derivative, call_legendre_p_with_derivative_f32},
    {"chebyshev_t", "nd", 1, {"out"}, call_chebyshev_t, call_chebyshev_t_f32},
    {"chebyshev_t_with_derivative", "nd", 2, {"value", "derivative"}, call_chebyshev_t_with_derivative, call_chebyshev_t_with_derivative_f32},
    {"chebyshev_u", "nd", 1, {"out"}, call_chebyshev_u, call_chebyshev_u_f32},
    {"chebyshev_u_with_derivative", "nd", 2, {"value", "derivative"}, call_chebyshev_u_with_derivative, call_chebyshev_u_with_derivative_f32},
    {"hermite_h", "nd", 1, {"out"}, call_hermite_h, call_hermite_h_f32},
    {"hermite_h_with_derivative", "nd", 2, {"value", "derivative"}, call_hermite_h_with_derivative, call_hermite_h_with_derivative_f32},
    {"hermite_he", "nd", 1, {"out"}, call_hermite_he, call_hermite_he_f32},
    {"hermite_he_with_derivative", "nd", 2, {"value", "derivative"}, call_hermite_he_with_derivative, call_hermite_he_with_derivative_f32},
    {"laguerre_l", "nd", 1, {"out"}, call_laguerre_l, call_laguerre_l_f32},
    {"laguerre_l_with_derivative", "nd", 2, {"value", "derivative"}, call_laguerre_l_with_derivative, call_laguerre_l_with_derivative_f32},
    {"gen_laguerre_l", "ndd", 1, {"out"}, call_gen_laguerre_l, call_gen_laguerre_l_f32},
    {"gen_laguerre_l_with_derivative", "ndd", 2, {"value", "derivative"}, call_gen_laguerre_l_with_derivative, call_gen_laguerre_l_with_derivative_f32},
    {"gegenbauer_c", "ndd", 1, {"out"}, call_gegenbauer_c, call_gegenbauer_c_f32},
    {"gegenbauer_c_with_derivative", "ndd", 2, {"value", "derivative"}, call_gegenbauer_c_with_derivative, call_gegenbauer_c_with_derivative_f32},
    {"jacobi_p", "nddd", 1, {"out"}, call_jacobi_p, call_jacobi_p_f32},
    {"jacobi_p_with_derivative", "nddd", 2, {"value", "derivative"}, call_jacobi_p_with_derivative, call_jacobi_p_with_derivative_f32},
    {"family_check", "idd", 1, {"status"}, call_family_check, call_family_check_f32},
    {"family_support", "idd", 2, {"lo", "hi"}, call_family_support, call_family_support_f32},
    {"family_is_symmetric", "idd", 1, {"out"}, call_family_is_symmetric, call_family_is_symmetric_f32},
    {"recurrence_coefficients", "iddn", 2, {"alpha", "beta"}, call_recurrence_coefficients, call_recurrence_coefficients_f32}
};
static const char *const names[] = {"version", "max_order", "status_name", "legendre_p", "legendre_p_with_derivative", "chebyshev_t", "chebyshev_t_with_derivative", "chebyshev_u", "chebyshev_u_with_derivative", "hermite_h", "hermite_h_with_derivative", "hermite_he", "hermite_he_with_derivative", "laguerre_l", "laguerre_l_with_derivative", "gen_laguerre_l", "gen_laguerre_l_with_derivative", "gegenbauer_c", "gegenbauer_c_with_derivative", "jacobi_p", "jacobi_p_with_derivative", "family_check", "family_support", "family_is_symmetric", "recurrence_coefficients"};
