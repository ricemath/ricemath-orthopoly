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
/* The XLL DLL lacks the six recurrence alpha/beta functions; the Rust tests replay them. */
static int xll_skipped_recurrence(const char *name) {
    static const char *const names[] = {"recurrence_gegenbauer_alpha", "recurrence_gegenbauer_beta",
        "recurrence_jacobi_alpha", "recurrence_jacobi_beta", "recurrence_laguerre_alpha", "recurrence_laguerre_beta"};
    for (size_t i = 0; i < sizeof names / sizeof names[0]; i++) { if (strcmp(name, names[i]) == 0) { return 1; } }
    return 0;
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
        if (xll_skipped_recurrence(f[0])) { continue; }
        if (strcmp(f[1], "value") == 0) { (void)snprintf(pname, sizeof pname, "%s", f[0]); (void)snprintf(pn, sizeof pn, "%s", f[2]); (void)snprintf(pin, sizeof pin, "%s", f[3]); (void)u_split(f[4], pgv); continue; }
        if (strcmp(f[0], pname) != 0 || strcmp(f[2], pn) != 0 || strcmp(f[3], pin) != 0) { check(0); continue; }
        double v[4] = {strtod(pn, NULL), 0, 0, 0}; double gd[4] = {0}; char in2[128];
        (void)snprintf(in2, sizeof in2, "%s", pin);
        int k = u_split(in2, v + 1); (void)u_split(f[4], gd);
        if (k >= 1 && k <= 3) { u_case(dll, pname, k, v, pgv, gd, &checked); }
    }
    (void)fclose(file);
    (void)printf("XLL uncertain reference: %u cases checked\n", checked);
    check(checked > 100);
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
    return failures - before;
}
