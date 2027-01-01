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
static int32_t measured_legendre_p(size_t n, const double *v, const double *s, double *ov, double *os, double *g, uint32_t *note, rm_orthopoly_error *detail) {
    return rm_orthopoly_legendre_p_propagate(n, v, s, NULL, ov, os, note, g, detail);
}
static int32_t measured_legendre_p_f32(size_t n, const double *v, const double *s, double *ov, double *os, double *g, uint32_t *note, rm_orthopoly_error *detail) {
    float fv[1], fs[1], fov[1], fos[1], fg[1];
    for (int i = 0; i < 1; ++i) { fv[i] = (float)v[i]; fs[i] = (float)s[i]; }
    const int32_t status = rm_orthopoly_legendre_p_propagate_f32(n, fv, fs, NULL, fov, fos, note, fg, detail);
    for (int i = 0; i < 1; ++i) { ov[i] = (double)fov[i]; os[i] = (double)fos[i]; }
    for (int i = 0; i < 1; ++i) { g[i] = (double)fg[i]; }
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
static int32_t measured_legendre_p_with_derivative(size_t n, const double *v, const double *s, double *ov, double *os, double *g, uint32_t *note, rm_orthopoly_error *detail) {
    return rm_orthopoly_legendre_p_with_derivative_propagate(n, v, s, NULL, ov, os, note, g, detail);
}
static int32_t measured_legendre_p_with_derivative_f32(size_t n, const double *v, const double *s, double *ov, double *os, double *g, uint32_t *note, rm_orthopoly_error *detail) {
    float fv[1], fs[1], fov[2], fos[2], fg[2];
    for (int i = 0; i < 1; ++i) { fv[i] = (float)v[i]; fs[i] = (float)s[i]; }
    const int32_t status = rm_orthopoly_legendre_p_with_derivative_propagate_f32(n, fv, fs, NULL, fov, fos, note, fg, detail);
    for (int i = 0; i < 2; ++i) { ov[i] = (double)fov[i]; os[i] = (double)fos[i]; }
    for (int i = 0; i < 2; ++i) { g[i] = (double)fg[i]; }
    return status;
}
static int32_t slice_legendre_p_all(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_legendre_p_all((double)s->scalars[0], (double *)s->outputs[0], (size_t)s->scalars[1], detail);
}
static int32_t slice_legendre_p_all_f32(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_legendre_p_all_f32((float)s->scalars[0], (float *)s->outputs[0], (size_t)s->scalars[1], detail);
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
static int32_t measured_chebyshev_t(size_t n, const double *v, const double *s, double *ov, double *os, double *g, uint32_t *note, rm_orthopoly_error *detail) {
    return rm_orthopoly_chebyshev_t_propagate(n, v, s, NULL, ov, os, note, g, detail);
}
static int32_t measured_chebyshev_t_f32(size_t n, const double *v, const double *s, double *ov, double *os, double *g, uint32_t *note, rm_orthopoly_error *detail) {
    float fv[1], fs[1], fov[1], fos[1], fg[1];
    for (int i = 0; i < 1; ++i) { fv[i] = (float)v[i]; fs[i] = (float)s[i]; }
    const int32_t status = rm_orthopoly_chebyshev_t_propagate_f32(n, fv, fs, NULL, fov, fos, note, fg, detail);
    for (int i = 0; i < 1; ++i) { ov[i] = (double)fov[i]; os[i] = (double)fos[i]; }
    for (int i = 0; i < 1; ++i) { g[i] = (double)fg[i]; }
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
static int32_t measured_chebyshev_t_with_derivative(size_t n, const double *v, const double *s, double *ov, double *os, double *g, uint32_t *note, rm_orthopoly_error *detail) {
    return rm_orthopoly_chebyshev_t_with_derivative_propagate(n, v, s, NULL, ov, os, note, g, detail);
}
static int32_t measured_chebyshev_t_with_derivative_f32(size_t n, const double *v, const double *s, double *ov, double *os, double *g, uint32_t *note, rm_orthopoly_error *detail) {
    float fv[1], fs[1], fov[2], fos[2], fg[2];
    for (int i = 0; i < 1; ++i) { fv[i] = (float)v[i]; fs[i] = (float)s[i]; }
    const int32_t status = rm_orthopoly_chebyshev_t_with_derivative_propagate_f32(n, fv, fs, NULL, fov, fos, note, fg, detail);
    for (int i = 0; i < 2; ++i) { ov[i] = (double)fov[i]; os[i] = (double)fos[i]; }
    for (int i = 0; i < 2; ++i) { g[i] = (double)fg[i]; }
    return status;
}
static int32_t slice_chebyshev_t_all(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_chebyshev_t_all((double)s->scalars[0], (double *)s->outputs[0], (size_t)s->scalars[1], detail);
}
static int32_t slice_chebyshev_t_all_f32(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_chebyshev_t_all_f32((float)s->scalars[0], (float *)s->outputs[0], (size_t)s->scalars[1], detail);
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
static int32_t measured_chebyshev_u(size_t n, const double *v, const double *s, double *ov, double *os, double *g, uint32_t *note, rm_orthopoly_error *detail) {
    return rm_orthopoly_chebyshev_u_propagate(n, v, s, NULL, ov, os, note, g, detail);
}
static int32_t measured_chebyshev_u_f32(size_t n, const double *v, const double *s, double *ov, double *os, double *g, uint32_t *note, rm_orthopoly_error *detail) {
    float fv[1], fs[1], fov[1], fos[1], fg[1];
    for (int i = 0; i < 1; ++i) { fv[i] = (float)v[i]; fs[i] = (float)s[i]; }
    const int32_t status = rm_orthopoly_chebyshev_u_propagate_f32(n, fv, fs, NULL, fov, fos, note, fg, detail);
    for (int i = 0; i < 1; ++i) { ov[i] = (double)fov[i]; os[i] = (double)fos[i]; }
    for (int i = 0; i < 1; ++i) { g[i] = (double)fg[i]; }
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
static int32_t measured_chebyshev_u_with_derivative(size_t n, const double *v, const double *s, double *ov, double *os, double *g, uint32_t *note, rm_orthopoly_error *detail) {
    return rm_orthopoly_chebyshev_u_with_derivative_propagate(n, v, s, NULL, ov, os, note, g, detail);
}
static int32_t measured_chebyshev_u_with_derivative_f32(size_t n, const double *v, const double *s, double *ov, double *os, double *g, uint32_t *note, rm_orthopoly_error *detail) {
    float fv[1], fs[1], fov[2], fos[2], fg[2];
    for (int i = 0; i < 1; ++i) { fv[i] = (float)v[i]; fs[i] = (float)s[i]; }
    const int32_t status = rm_orthopoly_chebyshev_u_with_derivative_propagate_f32(n, fv, fs, NULL, fov, fos, note, fg, detail);
    for (int i = 0; i < 2; ++i) { ov[i] = (double)fov[i]; os[i] = (double)fos[i]; }
    for (int i = 0; i < 2; ++i) { g[i] = (double)fg[i]; }
    return status;
}
static int32_t slice_chebyshev_u_all(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_chebyshev_u_all((double)s->scalars[0], (double *)s->outputs[0], (size_t)s->scalars[1], detail);
}
static int32_t slice_chebyshev_u_all_f32(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_chebyshev_u_all_f32((float)s->scalars[0], (float *)s->outputs[0], (size_t)s->scalars[1], detail);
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
static int32_t measured_hermite_h(size_t n, const double *v, const double *s, double *ov, double *os, double *g, uint32_t *note, rm_orthopoly_error *detail) {
    return rm_orthopoly_hermite_h_propagate(n, v, s, NULL, ov, os, note, g, detail);
}
static int32_t measured_hermite_h_f32(size_t n, const double *v, const double *s, double *ov, double *os, double *g, uint32_t *note, rm_orthopoly_error *detail) {
    float fv[1], fs[1], fov[1], fos[1], fg[1];
    for (int i = 0; i < 1; ++i) { fv[i] = (float)v[i]; fs[i] = (float)s[i]; }
    const int32_t status = rm_orthopoly_hermite_h_propagate_f32(n, fv, fs, NULL, fov, fos, note, fg, detail);
    for (int i = 0; i < 1; ++i) { ov[i] = (double)fov[i]; os[i] = (double)fos[i]; }
    for (int i = 0; i < 1; ++i) { g[i] = (double)fg[i]; }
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
static int32_t measured_hermite_h_with_derivative(size_t n, const double *v, const double *s, double *ov, double *os, double *g, uint32_t *note, rm_orthopoly_error *detail) {
    return rm_orthopoly_hermite_h_with_derivative_propagate(n, v, s, NULL, ov, os, note, g, detail);
}
static int32_t measured_hermite_h_with_derivative_f32(size_t n, const double *v, const double *s, double *ov, double *os, double *g, uint32_t *note, rm_orthopoly_error *detail) {
    float fv[1], fs[1], fov[2], fos[2], fg[2];
    for (int i = 0; i < 1; ++i) { fv[i] = (float)v[i]; fs[i] = (float)s[i]; }
    const int32_t status = rm_orthopoly_hermite_h_with_derivative_propagate_f32(n, fv, fs, NULL, fov, fos, note, fg, detail);
    for (int i = 0; i < 2; ++i) { ov[i] = (double)fov[i]; os[i] = (double)fos[i]; }
    for (int i = 0; i < 2; ++i) { g[i] = (double)fg[i]; }
    return status;
}
static int32_t slice_hermite_h_all(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_hermite_h_all((double)s->scalars[0], (double *)s->outputs[0], (size_t)s->scalars[1], detail);
}
static int32_t slice_hermite_h_all_f32(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_hermite_h_all_f32((float)s->scalars[0], (float *)s->outputs[0], (size_t)s->scalars[1], detail);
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
static int32_t measured_hermite_he(size_t n, const double *v, const double *s, double *ov, double *os, double *g, uint32_t *note, rm_orthopoly_error *detail) {
    return rm_orthopoly_hermite_he_propagate(n, v, s, NULL, ov, os, note, g, detail);
}
static int32_t measured_hermite_he_f32(size_t n, const double *v, const double *s, double *ov, double *os, double *g, uint32_t *note, rm_orthopoly_error *detail) {
    float fv[1], fs[1], fov[1], fos[1], fg[1];
    for (int i = 0; i < 1; ++i) { fv[i] = (float)v[i]; fs[i] = (float)s[i]; }
    const int32_t status = rm_orthopoly_hermite_he_propagate_f32(n, fv, fs, NULL, fov, fos, note, fg, detail);
    for (int i = 0; i < 1; ++i) { ov[i] = (double)fov[i]; os[i] = (double)fos[i]; }
    for (int i = 0; i < 1; ++i) { g[i] = (double)fg[i]; }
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
static int32_t measured_hermite_he_with_derivative(size_t n, const double *v, const double *s, double *ov, double *os, double *g, uint32_t *note, rm_orthopoly_error *detail) {
    return rm_orthopoly_hermite_he_with_derivative_propagate(n, v, s, NULL, ov, os, note, g, detail);
}
static int32_t measured_hermite_he_with_derivative_f32(size_t n, const double *v, const double *s, double *ov, double *os, double *g, uint32_t *note, rm_orthopoly_error *detail) {
    float fv[1], fs[1], fov[2], fos[2], fg[2];
    for (int i = 0; i < 1; ++i) { fv[i] = (float)v[i]; fs[i] = (float)s[i]; }
    const int32_t status = rm_orthopoly_hermite_he_with_derivative_propagate_f32(n, fv, fs, NULL, fov, fos, note, fg, detail);
    for (int i = 0; i < 2; ++i) { ov[i] = (double)fov[i]; os[i] = (double)fos[i]; }
    for (int i = 0; i < 2; ++i) { g[i] = (double)fg[i]; }
    return status;
}
static int32_t slice_hermite_he_all(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_hermite_he_all((double)s->scalars[0], (double *)s->outputs[0], (size_t)s->scalars[1], detail);
}
static int32_t slice_hermite_he_all_f32(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_hermite_he_all_f32((float)s->scalars[0], (float *)s->outputs[0], (size_t)s->scalars[1], detail);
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
static int32_t measured_laguerre_l(size_t n, const double *v, const double *s, double *ov, double *os, double *g, uint32_t *note, rm_orthopoly_error *detail) {
    return rm_orthopoly_laguerre_l_propagate(n, v, s, NULL, ov, os, note, g, detail);
}
static int32_t measured_laguerre_l_f32(size_t n, const double *v, const double *s, double *ov, double *os, double *g, uint32_t *note, rm_orthopoly_error *detail) {
    float fv[1], fs[1], fov[1], fos[1], fg[1];
    for (int i = 0; i < 1; ++i) { fv[i] = (float)v[i]; fs[i] = (float)s[i]; }
    const int32_t status = rm_orthopoly_laguerre_l_propagate_f32(n, fv, fs, NULL, fov, fos, note, fg, detail);
    for (int i = 0; i < 1; ++i) { ov[i] = (double)fov[i]; os[i] = (double)fos[i]; }
    for (int i = 0; i < 1; ++i) { g[i] = (double)fg[i]; }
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
static int32_t measured_laguerre_l_with_derivative(size_t n, const double *v, const double *s, double *ov, double *os, double *g, uint32_t *note, rm_orthopoly_error *detail) {
    return rm_orthopoly_laguerre_l_with_derivative_propagate(n, v, s, NULL, ov, os, note, g, detail);
}
static int32_t measured_laguerre_l_with_derivative_f32(size_t n, const double *v, const double *s, double *ov, double *os, double *g, uint32_t *note, rm_orthopoly_error *detail) {
    float fv[1], fs[1], fov[2], fos[2], fg[2];
    for (int i = 0; i < 1; ++i) { fv[i] = (float)v[i]; fs[i] = (float)s[i]; }
    const int32_t status = rm_orthopoly_laguerre_l_with_derivative_propagate_f32(n, fv, fs, NULL, fov, fos, note, fg, detail);
    for (int i = 0; i < 2; ++i) { ov[i] = (double)fov[i]; os[i] = (double)fos[i]; }
    for (int i = 0; i < 2; ++i) { g[i] = (double)fg[i]; }
    return status;
}
static int32_t slice_laguerre_l_all(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_laguerre_l_all((double)s->scalars[0], (double *)s->outputs[0], (size_t)s->scalars[1], detail);
}
static int32_t slice_laguerre_l_all_f32(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_laguerre_l_all_f32((float)s->scalars[0], (float *)s->outputs[0], (size_t)s->scalars[1], detail);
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
static int32_t measured_gen_laguerre_l(size_t n, const double *v, const double *s, double *ov, double *os, double *g, uint32_t *note, rm_orthopoly_error *detail) {
    return rm_orthopoly_gen_laguerre_l_propagate(n, v, s, NULL, ov, os, note, g, detail);
}
static int32_t measured_gen_laguerre_l_f32(size_t n, const double *v, const double *s, double *ov, double *os, double *g, uint32_t *note, rm_orthopoly_error *detail) {
    float fv[2], fs[2], fov[1], fos[1], fg[2];
    for (int i = 0; i < 2; ++i) { fv[i] = (float)v[i]; fs[i] = (float)s[i]; }
    const int32_t status = rm_orthopoly_gen_laguerre_l_propagate_f32(n, fv, fs, NULL, fov, fos, note, fg, detail);
    for (int i = 0; i < 1; ++i) { ov[i] = (double)fov[i]; os[i] = (double)fos[i]; }
    for (int i = 0; i < 2; ++i) { g[i] = (double)fg[i]; }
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
static int32_t measured_gen_laguerre_l_with_derivative(size_t n, const double *v, const double *s, double *ov, double *os, double *g, uint32_t *note, rm_orthopoly_error *detail) {
    return rm_orthopoly_gen_laguerre_l_with_derivative_propagate(n, v, s, NULL, ov, os, note, g, detail);
}
static int32_t measured_gen_laguerre_l_with_derivative_f32(size_t n, const double *v, const double *s, double *ov, double *os, double *g, uint32_t *note, rm_orthopoly_error *detail) {
    float fv[2], fs[2], fov[2], fos[2], fg[4];
    for (int i = 0; i < 2; ++i) { fv[i] = (float)v[i]; fs[i] = (float)s[i]; }
    const int32_t status = rm_orthopoly_gen_laguerre_l_with_derivative_propagate_f32(n, fv, fs, NULL, fov, fos, note, fg, detail);
    for (int i = 0; i < 2; ++i) { ov[i] = (double)fov[i]; os[i] = (double)fos[i]; }
    for (int i = 0; i < 4; ++i) { g[i] = (double)fg[i]; }
    return status;
}
static int32_t slice_gen_laguerre_l_all(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_gen_laguerre_l_all((double)s->scalars[0], (double)s->scalars[1], (double *)s->outputs[0], (size_t)s->scalars[2], detail);
}
static int32_t slice_gen_laguerre_l_all_f32(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_gen_laguerre_l_all_f32((float)s->scalars[0], (float)s->scalars[1], (float *)s->outputs[0], (size_t)s->scalars[2], detail);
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
static int32_t measured_gegenbauer_c(size_t n, const double *v, const double *s, double *ov, double *os, double *g, uint32_t *note, rm_orthopoly_error *detail) {
    return rm_orthopoly_gegenbauer_c_propagate(n, v, s, NULL, ov, os, note, g, detail);
}
static int32_t measured_gegenbauer_c_f32(size_t n, const double *v, const double *s, double *ov, double *os, double *g, uint32_t *note, rm_orthopoly_error *detail) {
    float fv[2], fs[2], fov[1], fos[1], fg[2];
    for (int i = 0; i < 2; ++i) { fv[i] = (float)v[i]; fs[i] = (float)s[i]; }
    const int32_t status = rm_orthopoly_gegenbauer_c_propagate_f32(n, fv, fs, NULL, fov, fos, note, fg, detail);
    for (int i = 0; i < 1; ++i) { ov[i] = (double)fov[i]; os[i] = (double)fos[i]; }
    for (int i = 0; i < 2; ++i) { g[i] = (double)fg[i]; }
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
static int32_t measured_gegenbauer_c_with_derivative(size_t n, const double *v, const double *s, double *ov, double *os, double *g, uint32_t *note, rm_orthopoly_error *detail) {
    return rm_orthopoly_gegenbauer_c_with_derivative_propagate(n, v, s, NULL, ov, os, note, g, detail);
}
static int32_t measured_gegenbauer_c_with_derivative_f32(size_t n, const double *v, const double *s, double *ov, double *os, double *g, uint32_t *note, rm_orthopoly_error *detail) {
    float fv[2], fs[2], fov[2], fos[2], fg[4];
    for (int i = 0; i < 2; ++i) { fv[i] = (float)v[i]; fs[i] = (float)s[i]; }
    const int32_t status = rm_orthopoly_gegenbauer_c_with_derivative_propagate_f32(n, fv, fs, NULL, fov, fos, note, fg, detail);
    for (int i = 0; i < 2; ++i) { ov[i] = (double)fov[i]; os[i] = (double)fos[i]; }
    for (int i = 0; i < 4; ++i) { g[i] = (double)fg[i]; }
    return status;
}
static int32_t slice_gegenbauer_c_all(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_gegenbauer_c_all((double)s->scalars[0], (double)s->scalars[1], (double *)s->outputs[0], (size_t)s->scalars[2], detail);
}
static int32_t slice_gegenbauer_c_all_f32(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_gegenbauer_c_all_f32((float)s->scalars[0], (float)s->scalars[1], (float *)s->outputs[0], (size_t)s->scalars[2], detail);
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
static int32_t measured_jacobi_p(size_t n, const double *v, const double *s, double *ov, double *os, double *g, uint32_t *note, rm_orthopoly_error *detail) {
    return rm_orthopoly_jacobi_p_propagate(n, v, s, NULL, ov, os, note, g, detail);
}
static int32_t measured_jacobi_p_f32(size_t n, const double *v, const double *s, double *ov, double *os, double *g, uint32_t *note, rm_orthopoly_error *detail) {
    float fv[3], fs[3], fov[1], fos[1], fg[3];
    for (int i = 0; i < 3; ++i) { fv[i] = (float)v[i]; fs[i] = (float)s[i]; }
    const int32_t status = rm_orthopoly_jacobi_p_propagate_f32(n, fv, fs, NULL, fov, fos, note, fg, detail);
    for (int i = 0; i < 1; ++i) { ov[i] = (double)fov[i]; os[i] = (double)fos[i]; }
    for (int i = 0; i < 3; ++i) { g[i] = (double)fg[i]; }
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
static int32_t measured_jacobi_p_with_derivative(size_t n, const double *v, const double *s, double *ov, double *os, double *g, uint32_t *note, rm_orthopoly_error *detail) {
    return rm_orthopoly_jacobi_p_with_derivative_propagate(n, v, s, NULL, ov, os, note, g, detail);
}
static int32_t measured_jacobi_p_with_derivative_f32(size_t n, const double *v, const double *s, double *ov, double *os, double *g, uint32_t *note, rm_orthopoly_error *detail) {
    float fv[3], fs[3], fov[2], fos[2], fg[6];
    for (int i = 0; i < 3; ++i) { fv[i] = (float)v[i]; fs[i] = (float)s[i]; }
    const int32_t status = rm_orthopoly_jacobi_p_with_derivative_propagate_f32(n, fv, fs, NULL, fov, fos, note, fg, detail);
    for (int i = 0; i < 2; ++i) { ov[i] = (double)fov[i]; os[i] = (double)fos[i]; }
    for (int i = 0; i < 6; ++i) { g[i] = (double)fg[i]; }
    return status;
}
static int32_t slice_jacobi_p_all(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_jacobi_p_all((double)s->scalars[0], (double)s->scalars[1], (double)s->scalars[2], (double *)s->outputs[0], (size_t)s->scalars[3], detail);
}
static int32_t slice_jacobi_p_all_f32(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_jacobi_p_all_f32((float)s->scalars[0], (float)s->scalars[1], (float)s->scalars[2], (float *)s->outputs[0], (size_t)s->scalars[3], detail);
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
static int32_t slice_recurrence_table(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_recurrence_table((int32_t)s->scalars[0], (double)s->scalars[1], (double)s->scalars[2], (double *)s->outputs[0], (double *)s->outputs[1], (size_t)s->scalars[3], detail);
}
static int32_t slice_recurrence_table_f32(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_recurrence_table_f32((int32_t)s->scalars[0], (float)s->scalars[1], (float)s->scalars[2], (float *)s->outputs[0], (float *)s->outputs[1], (size_t)s->scalars[3], detail);
}
static int32_t slice_chebyshev_series(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_chebyshev_series((const double *)s->vectors[0], s->count, (double)s->scalars[1], (double *)s->outputs[0], detail);
}
static int32_t slice_chebyshev_series_f32(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_chebyshev_series_f32((const float *)s->vectors[0], s->count, (float)s->scalars[1], (float *)s->outputs[0], detail);
}
static int32_t slice_legendre_series(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_legendre_series((const double *)s->vectors[0], s->count, (double)s->scalars[1], (double *)s->outputs[0], detail);
}
static int32_t slice_legendre_series_f32(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_legendre_series_f32((const float *)s->vectors[0], s->count, (float)s->scalars[1], (float *)s->outputs[0], detail);
}
static int32_t slice_gauss_legendre(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_gauss_legendre((double *)s->outputs[0], (double *)s->outputs[1], (size_t)s->scalars[0], detail);
}
static int32_t slice_gauss_legendre_f32(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_gauss_legendre_f32((float *)s->outputs[0], (float *)s->outputs[1], (size_t)s->scalars[0], detail);
}
static int32_t slice_gauss_chebyshev_t(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_gauss_chebyshev_t((double *)s->outputs[0], (double *)s->outputs[1], (size_t)s->scalars[0], detail);
}
static int32_t slice_gauss_chebyshev_t_f32(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_gauss_chebyshev_t_f32((float *)s->outputs[0], (float *)s->outputs[1], (size_t)s->scalars[0], detail);
}
static int32_t slice_gauss_chebyshev_u(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_gauss_chebyshev_u((double *)s->outputs[0], (double *)s->outputs[1], (size_t)s->scalars[0], detail);
}
static int32_t slice_gauss_chebyshev_u_f32(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_gauss_chebyshev_u_f32((float *)s->outputs[0], (float *)s->outputs[1], (size_t)s->scalars[0], detail);
}
static int32_t slice_gauss_lobatto_legendre(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_gauss_lobatto_legendre((double *)s->outputs[0], (double *)s->outputs[1], (size_t)s->scalars[0], detail);
}
static int32_t slice_gauss_lobatto_legendre_f32(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_gauss_lobatto_legendre_f32((float *)s->outputs[0], (float *)s->outputs[1], (size_t)s->scalars[0], detail);
}
static int32_t slice_gauss_radau_legendre(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_gauss_radau_legendre((double *)s->outputs[0], (double *)s->outputs[1], (size_t)s->scalars[0], detail);
}
static int32_t slice_gauss_radau_legendre_f32(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_gauss_radau_legendre_f32((float *)s->outputs[0], (float *)s->outputs[1], (size_t)s->scalars[0], detail);
}
static int32_t slice_gauss_hermite(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_gauss_hermite((double *)s->outputs[0], (double *)s->outputs[1], (double *)s->work, (size_t)s->scalars[0], detail);
}
static int32_t slice_gauss_hermite_f32(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_gauss_hermite_f32((float *)s->outputs[0], (float *)s->outputs[1], (float *)s->work, (size_t)s->scalars[0], detail);
}
static int32_t slice_gauss_hermite_e(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_gauss_hermite_e((double *)s->outputs[0], (double *)s->outputs[1], (double *)s->work, (size_t)s->scalars[0], detail);
}
static int32_t slice_gauss_hermite_e_f32(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_gauss_hermite_e_f32((float *)s->outputs[0], (float *)s->outputs[1], (float *)s->work, (size_t)s->scalars[0], detail);
}
static int32_t slice_gauss_laguerre(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_gauss_laguerre((double *)s->outputs[0], (double *)s->outputs[1], (double *)s->work, (size_t)s->scalars[0], detail);
}
static int32_t slice_gauss_laguerre_f32(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_gauss_laguerre_f32((float *)s->outputs[0], (float *)s->outputs[1], (float *)s->work, (size_t)s->scalars[0], detail);
}
static int32_t slice_gauss_gen_laguerre(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_gauss_gen_laguerre((double)s->scalars[0], (double *)s->outputs[0], (double *)s->outputs[1], (double *)s->work, (size_t)s->scalars[1], detail);
}
static int32_t slice_gauss_gen_laguerre_f32(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_gauss_gen_laguerre_f32((float)s->scalars[0], (float *)s->outputs[0], (float *)s->outputs[1], (float *)s->work, (size_t)s->scalars[1], detail);
}
static int32_t slice_gauss_gegenbauer(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_gauss_gegenbauer((double)s->scalars[0], (double *)s->outputs[0], (double *)s->outputs[1], (double *)s->work, (size_t)s->scalars[1], detail);
}
static int32_t slice_gauss_gegenbauer_f32(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_gauss_gegenbauer_f32((float)s->scalars[0], (float *)s->outputs[0], (float *)s->outputs[1], (float *)s->work, (size_t)s->scalars[1], detail);
}
static int32_t slice_gauss_jacobi(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_gauss_jacobi((double)s->scalars[0], (double)s->scalars[1], (double *)s->outputs[0], (double *)s->outputs[1], (double *)s->work, (size_t)s->scalars[2], detail);
}
static int32_t slice_gauss_jacobi_f32(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_gauss_jacobi_f32((float)s->scalars[0], (float)s->scalars[1], (float *)s->outputs[0], (float *)s->outputs[1], (float *)s->work, (size_t)s->scalars[2], detail);
}
static int32_t slice_gauss_from_recurrence(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_gauss_from_recurrence((const double *)s->vectors[0], (const double *)s->vectors[1], (double *)s->outputs[0], (double *)s->outputs[1], (double *)s->work, s->count, detail);
}
static int32_t slice_gauss_from_recurrence_f32(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_gauss_from_recurrence_f32((const float *)s->vectors[0], (const float *)s->vectors[1], (float *)s->outputs[0], (float *)s->outputs[1], (float *)s->work, s->count, detail);
}
static int32_t slice_stieltjes(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_stieltjes((const double *)s->vectors[0], (const double *)s->vectors[1], s->count, (double *)s->outputs[0], (double *)s->outputs[1], (size_t)s->scalars[2], (double *)s->work, detail);
}
static int32_t slice_stieltjes_f32(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_stieltjes_f32((const float *)s->vectors[0], (const float *)s->vectors[1], s->count, (float *)s->outputs[0], (float *)s->outputs[1], (size_t)s->scalars[2], (float *)s->work, detail);
}
static int32_t slice_lanczos(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_lanczos((const double *)s->vectors[0], (const double *)s->vectors[1], s->count, (double *)s->outputs[0], (double *)s->outputs[1], (size_t)s->scalars[2], (double *)s->work, detail);
}
static int32_t slice_lanczos_f32(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_lanczos_f32((const float *)s->vectors[0], (const float *)s->vectors[1], s->count, (float *)s->outputs[0], (float *)s->outputs[1], (size_t)s->scalars[2], (float *)s->work, detail);
}
static int32_t call_assoc_legendre_p(const double *in, double *results, rm_orthopoly_error *detail) {
    double  out = 0;
    int32_t status = rm_orthopoly_assoc_legendre_p((size_t)in[0], (size_t)in[1], (double)in[2], (int32_t)in[3], &out, detail);
    results[0] = (double)out;
    return status;
}
static int32_t call_assoc_legendre_p_f32(const double *in, double *results, rm_orthopoly_error *detail) {
    float  out = 0;
    int32_t status = rm_orthopoly_assoc_legendre_p_f32((size_t)in[0], (size_t)in[1], (float)in[2], (int32_t)in[3], &out, detail);
    results[0] = (double)out;
    return status;
}
static int32_t call_assoc_legendre_p_with_dtheta(const double *in, double *results, rm_orthopoly_error *detail) {
    double  value = 0;
    double  dtheta = 0;
    int32_t status = rm_orthopoly_assoc_legendre_p_with_dtheta((size_t)in[0], (size_t)in[1], (double)in[2], (int32_t)in[3], &value, &dtheta, detail);
    results[0] = (double)value;
    results[1] = (double)dtheta;
    return status;
}
static int32_t call_assoc_legendre_p_with_dtheta_f32(const double *in, double *results, rm_orthopoly_error *detail) {
    float  value = 0;
    float  dtheta = 0;
    int32_t status = rm_orthopoly_assoc_legendre_p_with_dtheta_f32((size_t)in[0], (size_t)in[1], (float)in[2], (int32_t)in[3], &value, &dtheta, detail);
    results[0] = (double)value;
    results[1] = (double)dtheta;
    return status;
}
static int32_t slice_assoc_legendre_p_all(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_assoc_legendre_p_all((size_t)s->scalars[0], (double)s->scalars[1], (int32_t)s->scalars[2], (double *)s->outputs[0], s->length, detail);
}
static int32_t slice_assoc_legendre_p_all_f32(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_assoc_legendre_p_all_f32((size_t)s->scalars[0], (float)s->scalars[1], (int32_t)s->scalars[2], (float *)s->outputs[0], s->length, detail);
}
static int32_t call_assoc_legendre_p_orthonormal(const double *in, double *results, rm_orthopoly_error *detail) {
    double  out = 0;
    int32_t status = rm_orthopoly_assoc_legendre_p_orthonormal((size_t)in[0], (size_t)in[1], (double)in[2], (int32_t)in[3], &out, detail);
    results[0] = (double)out;
    return status;
}
static int32_t call_assoc_legendre_p_orthonormal_f32(const double *in, double *results, rm_orthopoly_error *detail) {
    float  out = 0;
    int32_t status = rm_orthopoly_assoc_legendre_p_orthonormal_f32((size_t)in[0], (size_t)in[1], (float)in[2], (int32_t)in[3], &out, detail);
    results[0] = (double)out;
    return status;
}
static int32_t call_assoc_legendre_p_orthonormal_with_dtheta(const double *in, double *results, rm_orthopoly_error *detail) {
    double  value = 0;
    double  dtheta = 0;
    int32_t status = rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta((size_t)in[0], (size_t)in[1], (double)in[2], (int32_t)in[3], &value, &dtheta, detail);
    results[0] = (double)value;
    results[1] = (double)dtheta;
    return status;
}
static int32_t call_assoc_legendre_p_orthonormal_with_dtheta_f32(const double *in, double *results, rm_orthopoly_error *detail) {
    float  value = 0;
    float  dtheta = 0;
    int32_t status = rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta_f32((size_t)in[0], (size_t)in[1], (float)in[2], (int32_t)in[3], &value, &dtheta, detail);
    results[0] = (double)value;
    results[1] = (double)dtheta;
    return status;
}
static int32_t slice_assoc_legendre_p_orthonormal_all(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_assoc_legendre_p_orthonormal_all((size_t)s->scalars[0], (double)s->scalars[1], (int32_t)s->scalars[2], (double *)s->outputs[0], s->length, detail);
}
static int32_t slice_assoc_legendre_p_orthonormal_all_f32(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_assoc_legendre_p_orthonormal_all_f32((size_t)s->scalars[0], (float)s->scalars[1], (int32_t)s->scalars[2], (float *)s->outputs[0], s->length, detail);
}
static int32_t call_assoc_legendre_p_schmidt(const double *in, double *results, rm_orthopoly_error *detail) {
    double  out = 0;
    int32_t status = rm_orthopoly_assoc_legendre_p_schmidt((size_t)in[0], (size_t)in[1], (double)in[2], (int32_t)in[3], &out, detail);
    results[0] = (double)out;
    return status;
}
static int32_t call_assoc_legendre_p_schmidt_f32(const double *in, double *results, rm_orthopoly_error *detail) {
    float  out = 0;
    int32_t status = rm_orthopoly_assoc_legendre_p_schmidt_f32((size_t)in[0], (size_t)in[1], (float)in[2], (int32_t)in[3], &out, detail);
    results[0] = (double)out;
    return status;
}
static int32_t call_assoc_legendre_p_schmidt_with_dtheta(const double *in, double *results, rm_orthopoly_error *detail) {
    double  value = 0;
    double  dtheta = 0;
    int32_t status = rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta((size_t)in[0], (size_t)in[1], (double)in[2], (int32_t)in[3], &value, &dtheta, detail);
    results[0] = (double)value;
    results[1] = (double)dtheta;
    return status;
}
static int32_t call_assoc_legendre_p_schmidt_with_dtheta_f32(const double *in, double *results, rm_orthopoly_error *detail) {
    float  value = 0;
    float  dtheta = 0;
    int32_t status = rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta_f32((size_t)in[0], (size_t)in[1], (float)in[2], (int32_t)in[3], &value, &dtheta, detail);
    results[0] = (double)value;
    results[1] = (double)dtheta;
    return status;
}
static int32_t slice_assoc_legendre_p_schmidt_all(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_assoc_legendre_p_schmidt_all((size_t)s->scalars[0], (double)s->scalars[1], (int32_t)s->scalars[2], (double *)s->outputs[0], s->length, detail);
}
static int32_t slice_assoc_legendre_p_schmidt_all_f32(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_assoc_legendre_p_schmidt_all_f32((size_t)s->scalars[0], (float)s->scalars[1], (int32_t)s->scalars[2], (float *)s->outputs[0], s->length, detail);
}
static int32_t call_complex_spherical_harmonic(const double *in, double *results, rm_orthopoly_error *detail) {
    double  re = 0;
    double  im = 0;
    int32_t status = rm_orthopoly_complex_spherical_harmonic((size_t)in[0], (ptrdiff_t)in[1], (double)in[2], (double)in[3], (int32_t)in[4], &re, &im, detail);
    results[0] = (double)re;
    results[1] = (double)im;
    return status;
}
static int32_t call_complex_spherical_harmonic_f32(const double *in, double *results, rm_orthopoly_error *detail) {
    float  re = 0;
    float  im = 0;
    int32_t status = rm_orthopoly_complex_spherical_harmonic_f32((size_t)in[0], (ptrdiff_t)in[1], (float)in[2], (float)in[3], (int32_t)in[4], &re, &im, detail);
    results[0] = (double)re;
    results[1] = (double)im;
    return status;
}
static int32_t call_real_spherical_harmonic(const double *in, double *results, rm_orthopoly_error *detail) {
    double  out = 0;
    int32_t status = rm_orthopoly_real_spherical_harmonic((size_t)in[0], (ptrdiff_t)in[1], (double)in[2], (double)in[3], (int32_t)in[4], &out, detail);
    results[0] = (double)out;
    return status;
}
static int32_t call_real_spherical_harmonic_f32(const double *in, double *results, rm_orthopoly_error *detail) {
    float  out = 0;
    int32_t status = rm_orthopoly_real_spherical_harmonic_f32((size_t)in[0], (ptrdiff_t)in[1], (float)in[2], (float)in[3], (int32_t)in[4], &out, detail);
    results[0] = (double)out;
    return status;
}
static int32_t call_zernike_radial(const double *in, double *results, rm_orthopoly_error *detail) {
    double  out = 0;
    int32_t status = rm_orthopoly_zernike_radial((size_t)in[0], (ptrdiff_t)in[1], (double)in[2], &out, detail);
    results[0] = (double)out;
    return status;
}
static int32_t call_zernike_radial_f32(const double *in, double *results, rm_orthopoly_error *detail) {
    float  out = 0;
    int32_t status = rm_orthopoly_zernike_radial_f32((size_t)in[0], (ptrdiff_t)in[1], (float)in[2], &out, detail);
    results[0] = (double)out;
    return status;
}
static int32_t call_zernike_radial_with_derivative(const double *in, double *results, rm_orthopoly_error *detail) {
    double  value = 0;
    double  derivative = 0;
    int32_t status = rm_orthopoly_zernike_radial_with_derivative((size_t)in[0], (ptrdiff_t)in[1], (double)in[2], &value, &derivative, detail);
    results[0] = (double)value;
    results[1] = (double)derivative;
    return status;
}
static int32_t call_zernike_radial_with_derivative_f32(const double *in, double *results, rm_orthopoly_error *detail) {
    float  value = 0;
    float  derivative = 0;
    int32_t status = rm_orthopoly_zernike_radial_with_derivative_f32((size_t)in[0], (ptrdiff_t)in[1], (float)in[2], &value, &derivative, detail);
    results[0] = (double)value;
    results[1] = (double)derivative;
    return status;
}
static int32_t call_zernike(const double *in, double *results, rm_orthopoly_error *detail) {
    double  out = 0;
    int32_t status = rm_orthopoly_zernike((size_t)in[0], (ptrdiff_t)in[1], (double)in[2], (double)in[3], (int32_t)in[4], &out, detail);
    results[0] = (double)out;
    return status;
}
static int32_t call_zernike_f32(const double *in, double *results, rm_orthopoly_error *detail) {
    float  out = 0;
    int32_t status = rm_orthopoly_zernike_f32((size_t)in[0], (ptrdiff_t)in[1], (float)in[2], (float)in[3], (int32_t)in[4], &out, detail);
    results[0] = (double)out;
    return status;
}
static int32_t call_zernike_with_gradient(const double *in, double *results, rm_orthopoly_error *detail) {
    double  value = 0;
    double  dx = 0;
    double  dy = 0;
    int32_t status = rm_orthopoly_zernike_with_gradient((size_t)in[0], (ptrdiff_t)in[1], (double)in[2], (double)in[3], (int32_t)in[4], &value, &dx, &dy, detail);
    results[0] = (double)value;
    results[1] = (double)dx;
    results[2] = (double)dy;
    return status;
}
static int32_t call_zernike_with_gradient_f32(const double *in, double *results, rm_orthopoly_error *detail) {
    float  value = 0;
    float  dx = 0;
    float  dy = 0;
    int32_t status = rm_orthopoly_zernike_with_gradient_f32((size_t)in[0], (ptrdiff_t)in[1], (float)in[2], (float)in[3], (int32_t)in[4], &value, &dx, &dy, detail);
    results[0] = (double)value;
    results[1] = (double)dx;
    results[2] = (double)dy;
    return status;
}
static int32_t slice_zernike_wavefront(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_zernike_wavefront((const double *)s->vectors[0], s->count, (int32_t)s->scalars[1], (int32_t)s->scalars[2], (double)s->scalars[3], (double)s->scalars[4], (double *)s->outputs[0], detail);
}
static int32_t slice_zernike_wavefront_f32(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_zernike_wavefront_f32((const float *)s->vectors[0], s->count, (int32_t)s->scalars[1], (int32_t)s->scalars[2], (float)s->scalars[3], (float)s->scalars[4], (float *)s->outputs[0], detail);
}
static int32_t slice_zernike_wavefront_with_gradient(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_zernike_wavefront_with_gradient((const double *)s->vectors[0], s->count, (int32_t)s->scalars[1], (int32_t)s->scalars[2], (double)s->scalars[3], (double)s->scalars[4], (double *)s->outputs[0], (double *)s->outputs[1], (double *)s->outputs[2], detail);
}
static int32_t slice_zernike_wavefront_with_gradient_f32(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_zernike_wavefront_with_gradient_f32((const float *)s->vectors[0], s->count, (int32_t)s->scalars[1], (int32_t)s->scalars[2], (float)s->scalars[3], (float)s->scalars[4], (float *)s->outputs[0], (float *)s->outputs[1], (float *)s->outputs[2], detail);
}
static int32_t slice_zernike_fit(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_zernike_fit((int32_t)s->scalars[0], (int32_t)s->scalars[1], (const double *)s->vectors[0], (const double *)s->vectors[1], (const double *)s->vectors[2], s->count, (double *)s->outputs[0], (size_t)s->scalars[5], (double *)s->work, s->work_count, detail);
}
static int32_t slice_zernike_fit_f32(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_zernike_fit_f32((int32_t)s->scalars[0], (int32_t)s->scalars[1], (const float *)s->vectors[0], (const float *)s->vectors[1], (const float *)s->vectors[2], s->count, (float *)s->outputs[0], (size_t)s->scalars[5], (float *)s->work, s->work_count, detail);
}
static int32_t slice_zernike_rms(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_zernike_rms((const double *)s->vectors[0], s->count, (int32_t)s->scalars[1], (int32_t)s->scalars[2], (double *)s->outputs[0], detail);
}
static int32_t slice_zernike_rms_f32(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_zernike_rms_f32((const float *)s->vectors[0], s->count, (int32_t)s->scalars[1], (int32_t)s->scalars[2], (float *)s->outputs[0], detail);
}
static int32_t slice_zernike_rms_total(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_zernike_rms_total((const double *)s->vectors[0], s->count, (int32_t)s->scalars[1], (int32_t)s->scalars[2], (double *)s->outputs[0], detail);
}
static int32_t slice_zernike_rms_total_f32(const slice_data *s, rm_orthopoly_error *detail) {
    return rm_orthopoly_zernike_rms_total_f32((const float *)s->vectors[0], s->count, (int32_t)s->scalars[1], (int32_t)s->scalars[2], (float *)s->outputs[0], detail);
}
static int32_t call_zernike_osa_to_nm(const double *in, double *results, rm_orthopoly_error *detail) {
    size_t  n = 0;
    ptrdiff_t  m = 0;
    int32_t status = rm_orthopoly_zernike_osa_to_nm((size_t)in[0], &n, &m, detail);
    results[0] = (double)n;
    results[1] = (double)m;
    return status;
}
static int32_t call_zernike_osa_to_nm_f32(const double *in, double *results, rm_orthopoly_error *detail) {
    size_t  n = 0;
    ptrdiff_t  m = 0;
    int32_t status = rm_orthopoly_zernike_osa_to_nm((size_t)in[0], &n, &m, detail);
    results[0] = (double)n;
    results[1] = (double)m;
    return status;
}
static int32_t call_zernike_noll_to_nm(const double *in, double *results, rm_orthopoly_error *detail) {
    size_t  n = 0;
    ptrdiff_t  m = 0;
    int32_t status = rm_orthopoly_zernike_noll_to_nm((size_t)in[0], &n, &m, detail);
    results[0] = (double)n;
    results[1] = (double)m;
    return status;
}
static int32_t call_zernike_noll_to_nm_f32(const double *in, double *results, rm_orthopoly_error *detail) {
    size_t  n = 0;
    ptrdiff_t  m = 0;
    int32_t status = rm_orthopoly_zernike_noll_to_nm((size_t)in[0], &n, &m, detail);
    results[0] = (double)n;
    results[1] = (double)m;
    return status;
}
static int32_t call_zernike_nm_to_osa(const double *in, double *results, rm_orthopoly_error *detail) {
    size_t  j = 0;
    int32_t status = rm_orthopoly_zernike_nm_to_osa((size_t)in[0], (ptrdiff_t)in[1], &j, detail);
    results[0] = (double)j;
    return status;
}
static int32_t call_zernike_nm_to_osa_f32(const double *in, double *results, rm_orthopoly_error *detail) {
    size_t  j = 0;
    int32_t status = rm_orthopoly_zernike_nm_to_osa((size_t)in[0], (ptrdiff_t)in[1], &j, detail);
    results[0] = (double)j;
    return status;
}
static int32_t call_zernike_nm_to_noll(const double *in, double *results, rm_orthopoly_error *detail) {
    size_t  j = 0;
    int32_t status = rm_orthopoly_zernike_nm_to_noll((size_t)in[0], (ptrdiff_t)in[1], &j, detail);
    results[0] = (double)j;
    return status;
}
static int32_t call_zernike_nm_to_noll_f32(const double *in, double *results, rm_orthopoly_error *detail) {
    size_t  j = 0;
    int32_t status = rm_orthopoly_zernike_nm_to_noll((size_t)in[0], (ptrdiff_t)in[1], &j, detail);
    results[0] = (double)j;
    return status;
}
static int32_t call_zernike_fit_work_len(const double *in, double *results, rm_orthopoly_error *detail) {
    (void)detail;
    const size_t length = rm_orthopoly_zernike_fit_work_len((size_t)in[0]);
    if (length > 9007199254740991ULL) { return RM_ORTHOPOLY_ORDER_TOO_LARGE; }
    results[0] = (double)length;
    return 0;
}
static const slice_binding slice_bindings[] = {
    {"legendre_p_all", "dn", {"out"}, slice_legendre_p_all, slice_legendre_p_all_f32, 1, 1, 0, 0, 0},
    {"chebyshev_t_all", "dn", {"out"}, slice_chebyshev_t_all, slice_chebyshev_t_all_f32, 1, 1, 0, 0, 0},
    {"chebyshev_u_all", "dn", {"out"}, slice_chebyshev_u_all, slice_chebyshev_u_all_f32, 1, 1, 0, 0, 0},
    {"hermite_h_all", "dn", {"out"}, slice_hermite_h_all, slice_hermite_h_all_f32, 1, 1, 0, 0, 0},
    {"hermite_he_all", "dn", {"out"}, slice_hermite_he_all, slice_hermite_he_all_f32, 1, 1, 0, 0, 0},
    {"laguerre_l_all", "dn", {"out"}, slice_laguerre_l_all, slice_laguerre_l_all_f32, 1, 1, 0, 0, 0},
    {"gen_laguerre_l_all", "ddn", {"out"}, slice_gen_laguerre_l_all, slice_gen_laguerre_l_all_f32, 1, 2, 0, 0, 0},
    {"gegenbauer_c_all", "ddn", {"out"}, slice_gegenbauer_c_all, slice_gegenbauer_c_all_f32, 1, 2, 0, 0, 0},
    {"jacobi_p_all", "dddn", {"out"}, slice_jacobi_p_all, slice_jacobi_p_all_f32, 1, 3, 0, 0, 0},
    {"recurrence_table", "iddn", {"alpha", "beta"}, slice_recurrence_table, slice_recurrence_table_f32, 2, 3, 0, 0, 0},
    {"chebyshev_series", "vd", {"out"}, slice_chebyshev_series, slice_chebyshev_series_f32, 1, -1, 1, 0, 0},
    {"legendre_series", "vd", {"out"}, slice_legendre_series, slice_legendre_series_f32, 1, -1, 1, 0, 0},
    {"gauss_legendre", "n", {"nodes", "weights"}, slice_gauss_legendre, slice_gauss_legendre_f32, 2, 0, 0, 0, 0},
    {"gauss_chebyshev_t", "n", {"nodes", "weights"}, slice_gauss_chebyshev_t, slice_gauss_chebyshev_t_f32, 2, 0, 0, 0, 0},
    {"gauss_chebyshev_u", "n", {"nodes", "weights"}, slice_gauss_chebyshev_u, slice_gauss_chebyshev_u_f32, 2, 0, 0, 0, 0},
    {"gauss_lobatto_legendre", "n", {"nodes", "weights"}, slice_gauss_lobatto_legendre, slice_gauss_lobatto_legendre_f32, 2, 0, 0, 0, 0},
    {"gauss_radau_legendre", "n", {"nodes", "weights"}, slice_gauss_radau_legendre, slice_gauss_radau_legendre_f32, 2, 0, 0, 0, 0},
    {"gauss_hermite", "n", {"nodes", "weights"}, slice_gauss_hermite, slice_gauss_hermite_f32, 2, 0, 0, 1, 0},
    {"gauss_hermite_e", "n", {"nodes", "weights"}, slice_gauss_hermite_e, slice_gauss_hermite_e_f32, 2, 0, 0, 1, 0},
    {"gauss_laguerre", "n", {"nodes", "weights"}, slice_gauss_laguerre, slice_gauss_laguerre_f32, 2, 0, 0, 1, 0},
    {"gauss_gen_laguerre", "dn", {"nodes", "weights"}, slice_gauss_gen_laguerre, slice_gauss_gen_laguerre_f32, 2, 1, 0, 1, 0},
    {"gauss_gegenbauer", "dn", {"nodes", "weights"}, slice_gauss_gegenbauer, slice_gauss_gegenbauer_f32, 2, 1, 0, 1, 0},
    {"gauss_jacobi", "ddn", {"nodes", "weights"}, slice_gauss_jacobi, slice_gauss_jacobi_f32, 2, 2, 0, 1, 0},
    {"gauss_from_recurrence", "vv", {"nodes", "weights"}, slice_gauss_from_recurrence, slice_gauss_from_recurrence_f32, 2, -1, 0, 1, 0},
    {"stieltjes", "vvn", {"alpha", "beta"}, slice_stieltjes, slice_stieltjes_f32, 2, 2, 0, 2, 0},
    {"lanczos", "vvn", {"alpha", "beta"}, slice_lanczos, slice_lanczos_f32, 2, 2, 0, 2, 0},
    {"assoc_legendre_p_all", "ndi", {"out"}, slice_assoc_legendre_p_all, slice_assoc_legendre_p_all_f32, 1, 0, 0, 0, 1},
    {"assoc_legendre_p_orthonormal_all", "ndi", {"out"}, slice_assoc_legendre_p_orthonormal_all, slice_assoc_legendre_p_orthonormal_all_f32, 1, 0, 0, 0, 1},
    {"assoc_legendre_p_schmidt_all", "ndi", {"out"}, slice_assoc_legendre_p_schmidt_all, slice_assoc_legendre_p_schmidt_all_f32, 1, 0, 0, 0, 1},
    {"zernike_wavefront", "viidd", {"out"}, slice_zernike_wavefront, slice_zernike_wavefront_f32, 1, -1, 1, 0, 0},
    {"zernike_wavefront_with_gradient", "viidd", {"value", "dx", "dy"}, slice_zernike_wavefront_with_gradient, slice_zernike_wavefront_with_gradient_f32, 3, -1, 1, 0, 0},
    {"zernike_fit", "iivvvn", {"coeffs"}, slice_zernike_fit, slice_zernike_fit_f32, 1, 5, 0, 3, 0},
    {"zernike_rms", "vii", {"out"}, slice_zernike_rms, slice_zernike_rms_f32, 1, -1, 1, 0, 0},
    {"zernike_rms_total", "vii", {"out"}, slice_zernike_rms_total, slice_zernike_rms_total_f32, 1, -1, 1, 0, 0}
};
static const measured_binding measured_bindings[] = {
    {"legendre_p", 1, 1, "x", measured_legendre_p, measured_legendre_p_f32},
    {"legendre_p_with_derivative", 1, 2, "x", measured_legendre_p_with_derivative, measured_legendre_p_with_derivative_f32},
    {"chebyshev_t", 1, 1, "x", measured_chebyshev_t, measured_chebyshev_t_f32},
    {"chebyshev_t_with_derivative", 1, 2, "x", measured_chebyshev_t_with_derivative, measured_chebyshev_t_with_derivative_f32},
    {"chebyshev_u", 1, 1, "x", measured_chebyshev_u, measured_chebyshev_u_f32},
    {"chebyshev_u_with_derivative", 1, 2, "x", measured_chebyshev_u_with_derivative, measured_chebyshev_u_with_derivative_f32},
    {"hermite_h", 1, 1, "x", measured_hermite_h, measured_hermite_h_f32},
    {"hermite_h_with_derivative", 1, 2, "x", measured_hermite_h_with_derivative, measured_hermite_h_with_derivative_f32},
    {"hermite_he", 1, 1, "x", measured_hermite_he, measured_hermite_he_f32},
    {"hermite_he_with_derivative", 1, 2, "x", measured_hermite_he_with_derivative, measured_hermite_he_with_derivative_f32},
    {"laguerre_l", 1, 1, "x", measured_laguerre_l, measured_laguerre_l_f32},
    {"laguerre_l_with_derivative", 1, 2, "x", measured_laguerre_l_with_derivative, measured_laguerre_l_with_derivative_f32},
    {"gen_laguerre_l", 2, 1, "alpha,x", measured_gen_laguerre_l, measured_gen_laguerre_l_f32},
    {"gen_laguerre_l_with_derivative", 2, 2, "alpha,x", measured_gen_laguerre_l_with_derivative, measured_gen_laguerre_l_with_derivative_f32},
    {"gegenbauer_c", 2, 1, "lambda,x", measured_gegenbauer_c, measured_gegenbauer_c_f32},
    {"gegenbauer_c_with_derivative", 2, 2, "lambda,x", measured_gegenbauer_c_with_derivative, measured_gegenbauer_c_with_derivative_f32},
    {"jacobi_p", 3, 1, "alpha,beta,x", measured_jacobi_p, measured_jacobi_p_f32},
    {"jacobi_p_with_derivative", 3, 2, "alpha,beta,x", measured_jacobi_p_with_derivative, measured_jacobi_p_with_derivative_f32}
};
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
    {"recurrence_coefficients", "iddn", 2, {"alpha", "beta"}, call_recurrence_coefficients, call_recurrence_coefficients_f32},
    {"assoc_legendre_p", "nndi", 1, {"out"}, call_assoc_legendre_p, call_assoc_legendre_p_f32},
    {"assoc_legendre_p_with_dtheta", "nndi", 2, {"value", "dtheta"}, call_assoc_legendre_p_with_dtheta, call_assoc_legendre_p_with_dtheta_f32},
    {"assoc_legendre_p_orthonormal", "nndi", 1, {"out"}, call_assoc_legendre_p_orthonormal, call_assoc_legendre_p_orthonormal_f32},
    {"assoc_legendre_p_orthonormal_with_dtheta", "nndi", 2, {"value", "dtheta"}, call_assoc_legendre_p_orthonormal_with_dtheta, call_assoc_legendre_p_orthonormal_with_dtheta_f32},
    {"assoc_legendre_p_schmidt", "nndi", 1, {"out"}, call_assoc_legendre_p_schmidt, call_assoc_legendre_p_schmidt_f32},
    {"assoc_legendre_p_schmidt_with_dtheta", "nndi", 2, {"value", "dtheta"}, call_assoc_legendre_p_schmidt_with_dtheta, call_assoc_legendre_p_schmidt_with_dtheta_f32},
    {"complex_spherical_harmonic", "niddi", 2, {"re", "im"}, call_complex_spherical_harmonic, call_complex_spherical_harmonic_f32},
    {"real_spherical_harmonic", "niddi", 1, {"out"}, call_real_spherical_harmonic, call_real_spherical_harmonic_f32},
    {"zernike_radial", "nid", 1, {"out"}, call_zernike_radial, call_zernike_radial_f32},
    {"zernike_radial_with_derivative", "nid", 2, {"value", "derivative"}, call_zernike_radial_with_derivative, call_zernike_radial_with_derivative_f32},
    {"zernike", "niddi", 1, {"out"}, call_zernike, call_zernike_f32},
    {"zernike_with_gradient", "niddi", 3, {"value", "dx", "dy"}, call_zernike_with_gradient, call_zernike_with_gradient_f32},
    {"zernike_osa_to_nm", "n", 2, {"n", "m"}, call_zernike_osa_to_nm, call_zernike_osa_to_nm_f32},
    {"zernike_noll_to_nm", "n", 2, {"n", "m"}, call_zernike_noll_to_nm, call_zernike_noll_to_nm_f32},
    {"zernike_nm_to_osa", "ni", 1, {"j"}, call_zernike_nm_to_osa, call_zernike_nm_to_osa_f32},
    {"zernike_nm_to_noll", "ni", 1, {"j"}, call_zernike_nm_to_noll, call_zernike_nm_to_noll_f32},
    {"zernike_fit_work_len", "n", 1, {"out"}, call_zernike_fit_work_len, call_zernike_fit_work_len}
};
static const char *const names[] = {"version", "max_order", "status_name", "legendre_p", "legendre_p_with_derivative", "legendre_p_all", "chebyshev_t", "chebyshev_t_with_derivative", "chebyshev_t_all", "chebyshev_u", "chebyshev_u_with_derivative", "chebyshev_u_all", "hermite_h", "hermite_h_with_derivative", "hermite_h_all", "hermite_he", "hermite_he_with_derivative", "hermite_he_all", "laguerre_l", "laguerre_l_with_derivative", "laguerre_l_all", "gen_laguerre_l", "gen_laguerre_l_with_derivative", "gen_laguerre_l_all", "gegenbauer_c", "gegenbauer_c_with_derivative", "gegenbauer_c_all", "jacobi_p", "jacobi_p_with_derivative", "jacobi_p_all", "family_check", "family_support", "family_is_symmetric", "recurrence_coefficients", "recurrence_table", "chebyshev_series", "legendre_series", "gauss_legendre", "gauss_chebyshev_t", "gauss_chebyshev_u", "gauss_lobatto_legendre", "gauss_radau_legendre", "gauss_hermite", "gauss_hermite_e", "gauss_laguerre", "gauss_gen_laguerre", "gauss_gegenbauer", "gauss_jacobi", "gauss_from_recurrence", "stieltjes", "lanczos", "assoc_legendre_p", "assoc_legendre_p_with_dtheta", "assoc_legendre_p_all", "assoc_legendre_p_orthonormal", "assoc_legendre_p_orthonormal_with_dtheta", "assoc_legendre_p_orthonormal_all", "assoc_legendre_p_schmidt", "assoc_legendre_p_schmidt_with_dtheta", "assoc_legendre_p_schmidt_all", "complex_spherical_harmonic", "real_spherical_harmonic", "zernike_radial", "zernike_radial_with_derivative", "zernike", "zernike_with_gradient", "zernike_wavefront", "zernike_wavefront_with_gradient", "zernike_fit", "zernike_rms", "zernike_rms_total", "zernike_osa_to_nm", "zernike_noll_to_nm", "zernike_nm_to_osa", "zernike_nm_to_noll", "zernike_fit_work_len"};
