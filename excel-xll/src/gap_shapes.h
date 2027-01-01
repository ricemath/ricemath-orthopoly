/* Cell adapters for the associated Legendre, spherical and Zernike C APIs. */
static int signed_degree_ok(double m) { return degree_ok(fabs(m)); }
static int flag_ok(double f) { return f == 0 || f == 1; }
#define SHAPE_assoc(name) DECL(name, double l, double m, double x, double phase) { \
    if (!degree_ok(l) || !degree_ok(m) || !flag_ok(phase)) { return error_result(xlerrNum); } \
    return finish(rm_orthopoly_##name((size_t)l, (size_t)m, x, (int32_t)phase, values, NULL), 1, 0); }
#define SHAPE_assoc_pair(name) DECL(name, double l, double m, double theta, double phase) { \
    if (!degree_ok(l) || !degree_ok(m) || !flag_ok(phase)) { return error_result(xlerrNum); } \
    return finish(rm_orthopoly_##name((size_t)l, (size_t)m, theta, (int32_t)phase, values, values + 1, NULL), 2, 0); }
#define SHAPE_assoc_all(name) DECL(name, double l, double x, double phase) { \
    if (!degree_ok(l) || !flag_ok(phase)) { return error_result(xlerrNum); } \
    size_t count = ((size_t)l + 1) * ((size_t)l + 2) / 2; \
    if (count > CAP) { return error_result(xlerrNum); } \
    return finish(rm_orthopoly_##name((size_t)l, x, (int32_t)phase, values, count, NULL), count, 1); }
#define SHAPE_sphere(name) DECL(name, double l, double m, double theta, double phi, double phase) { \
    if (!degree_ok(l) || !signed_degree_ok(m) || !flag_ok(phase)) { return error_result(xlerrNum); } \
    return finish(rm_orthopoly_##name((size_t)l, (ptrdiff_t)m, theta, phi, (int32_t)phase, values, NULL), 1, 0); }
#define SHAPE_complex(name) DECL(name, double l, double m, double theta, double phi, double phase) { \
    if (!degree_ok(l) || !signed_degree_ok(m) || !flag_ok(phase)) { return error_result(xlerrNum); } \
    return finish(rm_orthopoly_##name((size_t)l, (ptrdiff_t)m, theta, phi, (int32_t)phase, values, values + 1, NULL), 2, 0); }
#define SHAPE_radial(name) DECL(name, double n, double m, double rho) { \
    if (!degree_ok(n) || !signed_degree_ok(m)) { return error_result(xlerrNum); } \
    return finish(rm_orthopoly_##name((size_t)n, (ptrdiff_t)m, rho, values, NULL), 1, 0); }
#define SHAPE_radial_pair(name) DECL(name, double n, double m, double rho) { \
    if (!degree_ok(n) || !signed_degree_ok(m)) { return error_result(xlerrNum); } \
    return finish(rm_orthopoly_##name((size_t)n, (ptrdiff_t)m, rho, values, values + 1, NULL), 2, 0); }
#define SHAPE_zernike(name) DECL(name, double n, double m, double rho, double theta, double norm) { \
    if (!degree_ok(n) || !signed_degree_ok(m) || !flag_ok(norm)) { return error_result(xlerrNum); } \
    return finish(rm_orthopoly_##name((size_t)n, (ptrdiff_t)m, rho, theta, (int32_t)norm, values, NULL), 1, 0); }
#define SHAPE_zgradient(name) DECL(name, double n, double m, double x, double y, double norm) { \
    if (!degree_ok(n) || !signed_degree_ok(m) || !flag_ok(norm)) { return error_result(xlerrNum); } \
    return finish(rm_orthopoly_##name((size_t)n, (ptrdiff_t)m, x, y, (int32_t)norm, values, values + 1, values + 2, NULL), 3, 0); }
#define SHAPE_wave(name) DECL(name, XLOPER12 *coeffs, double order, double norm, double rho, double theta) { \
    size_t n = range_read(coeffs, bufc); \
    if (!flag_ok(order) || !flag_ok(norm)) { return error_result(xlerrNum); } \
    return n == 0 ? error_result(xlerrValue) : finish(rm_orthopoly_##name(bufc, n, (int32_t)order, (int32_t)norm, rho, theta, values, NULL), 1, 0); }
#define SHAPE_wave_gradient(name) DECL(name, XLOPER12 *coeffs, double order, double norm, double x, double y) { \
    size_t n = range_read(coeffs, bufc); \
    if (!flag_ok(order) || !flag_ok(norm)) { return error_result(xlerrNum); } \
    return n == 0 ? error_result(xlerrValue) : finish(rm_orthopoly_##name(bufc, n, (int32_t)order, (int32_t)norm, x, y, values, values + 1, values + 2, NULL), 3, 0); }
#define SHAPE_rms(name) DECL(name, XLOPER12 *coeffs, double order, double norm) { \
    size_t n = range_read(coeffs, bufc); \
    if (!flag_ok(order) || !flag_ok(norm)) { return error_result(xlerrNum); } \
    return n == 0 ? error_result(xlerrValue) : finish(rm_orthopoly_##name(bufc, n, (int32_t)order, (int32_t)norm, values, NULL), 1, 0); }
#define SHAPE_fit(name) DECL(name, double order, double norm, XLOPER12 *xs, XLOPER12 *ys, XLOPER12 *zs, double count) { \
    if (!flag_ok(order) || !flag_ok(norm) || !degree_ok(count) || count == 0 || count > CAP) { return error_result(xlerrNum); } \
    size_t n = range_read(xs, bufa); size_t work = rm_orthopoly_zernike_fit_work_len((size_t)count); \
    if (n == 0 || range_read(ys, bufb) != n || range_read(zs, bufc) != n) { return error_result(xlerrValue); } \
    if (work == 0 || work > (size_t)2 * CAP) { return error_result(xlerrNum); } \
    const double *sample_values = bufc; double *fit_coeffs = values; \
    return finish(rm_orthopoly_##name((int32_t)order, (int32_t)norm, bufa, bufb, sample_values, n, fit_coeffs, (size_t)count, bufw, work, NULL), (size_t)count, 1); }
#define SHAPE_worklen(name) DECL(name, double count) { \
    if (!degree_ok(count)) { return error_result(xlerrNum); } \
    values[0] = (double)rm_orthopoly_##name((size_t)count); return finish(0, 1, 0); }
#define SHAPE_to_nm(name) DECL(name, double j) { \
    if (!degree_ok(j)) { return error_result(xlerrNum); } \
    size_t n = 0; ptrdiff_t m = 0; int32_t status = rm_orthopoly_##name((size_t)j, &n, &m, NULL); \
    values[0] = (double)n; values[1] = (double)m; return finish(status, 2, 0); }
#define SHAPE_from_nm(name) DECL(name, double n, double m) { \
    if (!degree_ok(n) || !signed_degree_ok(m)) { return error_result(xlerrNum); } \
    size_t j = 0; int32_t status = rm_orthopoly_##name((size_t)n, (ptrdiff_t)m, &j, NULL); \
    values[0] = (double)j; return finish(status, 1, 0); }
#define SHAPE_family_check(name) DECL(name, double family, double a, double b) { \
    if (!family_ok(family)) { return error_result(xlerrNum); } \
    values[0] = 1; return finish(rm_orthopoly_##name((int32_t)family, a, b, NULL), 1, 0); }
#define SHAPE_family_symmetric(name) DECL(name, double family, double a, double b) { \
    if (!family_ok(family)) { return error_result(xlerrNum); } \
    int32_t symmetric = 0; int32_t status = rm_orthopoly_##name((int32_t)family, a, b, &symmetric); \
    values[0] = (double)symmetric; return finish(status, 1, 0); }
static void string_operand(XLOPER12 *op, XCHAR *buffer, const char *text);
#define SHAPE_support(name) DECL(name, double family, double a, double b) { \
    static _Thread_local XCHAR infinity[2][16]; \
    if (!family_ok(family)) { return error_result(xlerrNum); } \
    int32_t status = rm_orthopoly_##name((int32_t)family, a, b, values, values + 1); \
    XLOPER12 *out = finish(status, 2, 0); \
    if (status == 0) { for (size_t i = 0; i < 2; ++i) { if (values[i] == HUGE_VAL || values[i] == -HUGE_VAL) { string_operand(cells + i, infinity[i], values[i] < 0 ? "-Infinity" : "Infinity"); } } } \
    return out; }
#define SHAPE_maxorder(name) DECL(name, void) { values[0] = (double)rm_orthopoly_##name(); return finish(0, 1, 0); }
#define SHAPE_version(name) DECL(name, void) { \
    static _Thread_local XCHAR text[256]; string_operand(&result, text, rm_orthopoly_##name()); return &result; }
