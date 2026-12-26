/* Check of the _U UDFs against tests/data/uncertain_reference.tsv. Included by harness.c after its
 * support code. Each case calls the plain UDF and the _U UDFs: the value has the bits of the plain
 * result and std_dev equals sqrt(sum (g_i u_i)^2) of the reference gradient (independent inputs). */
typedef XLOPER12 *(WINAPI *u_fn1)(double, double, XLOPER12 *);
typedef XLOPER12 *(WINAPI *u_fn2)(double, double, double, XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(WINAPI *u_fn3)(double, double, double, double, XLOPER12 *, XLOPER12 *, XLOPER12 *);
typedef union { FARPROC raw; u_fn1 f1; u_fn2 f2; u_fn3 f3; } u_entry;
static XLOPER12 u_sd[3];
/* Call a _U UDF with k inputs; the standard deviation cells are u_sd[0..k-1]. */
static XLOPER12 *u_call(FARPROC raw, int k, const double *v) {
    u_entry e; e.raw = raw;
    if (k == 1) { return e.f1(v[0], v[1], &u_sd[0]); }
    if (k == 2) { return e.f2(v[0], v[1], v[2], &u_sd[0], &u_sd[1]); }
    return e.f3(v[0], v[1], v[2], v[3], &u_sd[0], &u_sd[1], &u_sd[2]);
}
static int close_rel(double got, double expect) { return fabs(got - expect) <= 1e-9 * fmax(fabs(expect), 1.0); }
static int is_empty_text(const XLOPER12 *op) { return op->xltype == xltypeStr && op->val.str[0] == 0; }
/* Split "a,b,c" into numbers; returns the count. */
static int u_split(char *text, double *out) {
    int count = 0;
    for (const char *tok = strtok(text, ","); tok != NULL && count < 4; tok = strtok(NULL, ",")) { out[count++] = strtod(tok, NULL); }
    return count;
}
static void u_case(HMODULE dll, const char *name, int k, const double *v, const double *gv, const double *gd, unsigned *checked) {
    char proc[128]; double sd[3]; double wantv = 0; double wantd = 0;
    for (int i = 0; i < k; ++i) { sd[i] = 0.001 * (i + 1); u_sd[i].xltype = xltypeNum; u_sd[i].val.num = sd[i]; wantv += gv[i] * gv[i] * sd[i] * sd[i]; wantd += gd[i] * gd[i] * sd[i] * sd[i]; }
    wantv = sqrt(wantv); wantd = sqrt(wantd);
    (void)snprintf(proc, sizeof proc, "xll_%s_u", name); FARPROC fv = GetProcAddress(dll, proc);
    (void)snprintf(proc, sizeof proc, "xll_%s_with_derivative_u", name); FARPROC fp = GetProcAddress(dll, proc);
    (void)snprintf(proc, sizeof proc, "xll_%s", name); FARPROC plain = GetProcAddress(dll, proc);
    check(fv != NULL && fp != NULL && plain != NULL); if (fv == NULL || fp == NULL || plain == NULL) { return; }
    static const char *const sig[] = {"", "BB", "BBB", "BBBB"};
    const XLOPER12 *p = call_udf(plain, sig[k], v, none_q);
    if (p == NULL || p->xltype != xltypeNum) { check(0); return; }
    double plain_value = p->val.num;
    const XLOPER12 *r = u_call(fv, k, v);
    if (r == NULL || r->xltype != xltypeMulti || r->val.array.rows != 1 || r->val.array.columns != 3) { check(0); return; }
    if (!is_empty_text(&r->val.array.lparray[2])) { return; } /* a near_limit case: its std_dev has a corner term */
    check(same_bits(r->val.array.lparray[0].val.num, plain_value)); check(close_rel(r->val.array.lparray[1].val.num, wantv));
    r = u_call(fp, k, v);
    if (r == NULL || r->xltype != xltypeMulti || r->val.array.rows != 2 || r->val.array.columns != 3) { check(0); return; }
    check(same_bits(r->val.array.lparray[0].val.num, plain_value)); check(close_rel(r->val.array.lparray[1].val.num, wantv));
    if (is_empty_text(&r->val.array.lparray[5])) { check(close_rel(r->val.array.lparray[4].val.num, wantd)); }
    ++*checked;
}
typedef XLOPER12 *(WINAPI *u_rec_fn)(double, double, double, double, XLOPER12 *, XLOPER12 *);
typedef union { FARPROC raw; u_rec_fn f; } u_rec_entry;
/* Recurrence rows: family number of the row name (laguerre 5, gegenbauer 6, jacobi 7) and whether it is alpha. */
static int u_recurrence_family(const char *name, int *np, int *is_alpha) {
    *is_alpha = strlen(name) > 5 && strcmp(name + strlen(name) - 5, "alpha") == 0;
    if (strncmp(name, "recurrence_laguerre_", 20) == 0) { *np = 1; return 5; }
    if (strncmp(name, "recurrence_gegenbauer_", 22) == 0) { *np = 1; return 6; }
    if (strncmp(name, "recurrence_jacobi_", 18) == 0) { *np = 2; return 7; }
    return -1;
}
/* One recurrence case: the value and the std_dev of the _U UDF against the reference value and gradient, and
 * the std_dev of the C propagate call at the same inputs and correlation (identity). */
static void u_recurrence_case(HMODULE dll, const char *name, double k, const double *in, const double *want_value, const double *grad, unsigned *checked) {
    int np = 0; int is_alpha = 0; int family = u_recurrence_family(name, &np, &is_alpha);
    u_rec_entry e; e.raw = GetProcAddress(dll, "xll_recurrence_coefficients_u");
    check(family >= 0 && e.raw != NULL); if (family < 0 || e.raw == NULL) { return; }
    double sd[2] = {0.001, np == 2 ? 0.002 : 0.0}; double wantv = 0;
    for (int i = 0; i < np; ++i) { u_sd[i].xltype = xltypeNum; u_sd[i].val.num = sd[i]; wantv += grad[i] * grad[i] * sd[i] * sd[i]; }
    u_sd[1].xltype = xltypeNum; u_sd[1].val.num = sd[1]; wantv = sqrt(wantv);
    const XLOPER12 *r = e.f((double)family, k, in[0], np == 2 ? in[1] : 0.0, &u_sd[0], &u_sd[1]);
    if (r == NULL || r->xltype != xltypeMulti || r->val.array.rows != 2 || r->val.array.columns != 3) { check(0); return; }
    const XLOPER12 *row = r->val.array.lparray + (is_alpha ? 0 : 3);
    check(close_rel(row[0].val.num, want_value[0]));
    if (is_empty_text(&row[2])) { check(close_rel(row[1].val.num, wantv)); }
    /* the propagate call of the C library gives the same value and std_dev */
    const double vals[2] = {in[0], np == 2 ? in[1] : 0.0}; double ov[2]; double os[2]; uint32_t on[2]; double og[4];
    check(rm_orthopoly_recurrence_coefficients_propagate(family, (size_t)k, vals, sd, NULL, ov, os, on, og, NULL) == 0);
    check(same_bits(ov[is_alpha ? 0 : 1], row[0].val.num)); check(close_rel(os[is_alpha ? 0 : 1], row[1].val.num) || !is_empty_text(&row[2]));
    ++*checked;
}
unsigned run_uncertain_reference(HMODULE dll, const char *path) {
    FILE *file = fopen(path, "rb"); char line[512]; unsigned checked = 0; unsigned before = failures;
    char pname[64] = ""; char pn[32] = ""; char pin[128] = ""; double pgv[4] = {0};
    if (file == NULL) { (void)fprintf(stderr, "cannot open %s\n", path); return 1; }
    while (fgets(line, sizeof line, file) != NULL) {
        char *f[5]; size_t nf = 0;
        if (line[0] == '#') { continue; }
        for (char *tok = strtok(line, "\t\r\n"); tok != NULL && nf < 5; tok = strtok(NULL, "\t\r\n")) { f[nf++] = tok; }
        if (nf != 5) { continue; }
        if (strcmp(f[1], "value") == 0) { (void)snprintf(pname, sizeof pname, "%s", f[0]); (void)snprintf(pn, sizeof pn, "%s", f[2]); (void)snprintf(pin, sizeof pin, "%s", f[3]); (void)u_split(f[4], pgv); continue; }
        if (strcmp(f[0], pname) != 0 || strcmp(f[2], pn) != 0 || strcmp(f[3], pin) != 0) { check(0); continue; }
        if (strncmp(pname, "recurrence_", 11) == 0) {
            double rin[4] = {0}; double rgd[4] = {0}; char in3[128]; (void)snprintf(in3, sizeof in3, "%s", pin);
            (void)u_split(in3, rin); (void)u_split(f[4], rgd);
            u_recurrence_case(dll, pname, strtod(pn, NULL), rin, pgv, rgd, &checked); continue;
        }
        double v[4] = {strtod(pn, NULL), 0, 0, 0}; double gd[4] = {0}; char in2[128];
        (void)snprintf(in2, sizeof in2, "%s", pin);
        int k = u_split(in2, v + 1); (void)u_split(f[4], gd);
        if (k >= 1 && k <= 3) { u_case(dll, pname, k, v, pgv, gd, &checked); }
    }
    (void)fclose(file);
    (void)printf("XLL uncertain reference: %u cases checked\n", checked);
    check(checked > 100 + 99);
    return failures - before;
}
/* Edge cases of the _U shape: empty standard deviation, refused standard deviation, near_limit note. */
unsigned run_uncertain_edges(HMODULE dll) {
    unsigned before = failures; u_entry e;
    e.raw = GetProcAddress(dll, "xll_chebyshev_t_u"); check(e.raw != NULL); if (e.raw == NULL) { return 1; }
    XLOPER12 sd = {.val.num = 0.01, .xltype = xltypeNum}; XLOPER12 nil = {.xltype = xltypeNil}; XLOPER12 text = {.xltype = xltypeStr};
    const XLOPER12 *r = e.f1(5, 0.3, &nil);
    check(r != NULL && r->xltype == xltypeMulti && r->val.array.lparray[1].val.num == 0 && is_empty_text(&r->val.array.lparray[2]));
    sd.val.num = -0.01; check_error(e.f1(5, 0.3, &sd), xlerrNum);
    sd.val.num = NAN; check_error(e.f1(5, 0.3, &sd), xlerrNum);
    sd.val.num = INFINITY; check_error(e.f1(5, 0.3, &sd), xlerrNum);
    check_error(e.f1(5, 0.3, &text), xlerrValue); check_error(e.f1(-1, 0.3, &nil), xlerrNum);
    e.raw = GetProcAddress(dll, "xll_gegenbauer_c_u"); check(e.raw != NULL); if (e.raw == NULL) { return 1; }
    sd.val.num = 0.01; r = e.f2(3, -0.49, 0.3, &sd, &nil); /* lambda is within 2 standard deviations of its limit -0.5 */
    check(r != NULL && r->xltype == xltypeMulti && r->val.array.lparray[2].xltype == xltypeStr && r->val.array.lparray[2].val.str[0] > 8 && r->val.array.lparray[2].val.str[1] == 'n');
    /* recurrence_coefficients_u: one invalid input of each kind */
    u_rec_entry rec; rec.raw = GetProcAddress(dll, "xll_recurrence_coefficients_u"); check(rec.raw != NULL); if (rec.raw == NULL) { return 1; }
    sd.val.num = -0.01; check_error(rec.f(5, 2, 0.5, 0, &sd, &nil), xlerrNum);
    sd.val.num = 0.01; check_error(rec.f(5, -1, 0.5, 0, &sd, &nil), xlerrNum);
    check_error(rec.f(5, 2, 0.5, 0, &text, &nil), xlerrValue);
    check_error(rec.f(5, 2, -2.0, 0, &sd, &nil), xlerrNum);
    return failures - before;
}
