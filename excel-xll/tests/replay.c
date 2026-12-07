/* Replay of the exact-bit results file through the registered UDFs. Included by harness.c, after its rows table. */
#include <stdlib.h>
#define MAXR 5
#define MAXC 4096
typedef union {
    FARPROC raw;
    XLOPER12 *(WINAPI *bb)(double, double);
    XLOPER12 *(WINAPI *bq)(double, XLOPER12 *);
    XLOPER12 *(WINAPI *bbb)(double, double, double);
    XLOPER12 *(WINAPI *bbq)(double, double, XLOPER12 *);
    XLOPER12 *(WINAPI *bbbb)(double, double, double, double);
    XLOPER12 *(WINAPI *bbbq)(double, double, double, XLOPER12 *);
    XLOPER12 *(WINAPI *qq)(XLOPER12 *, XLOPER12 *);
    XLOPER12 *(WINAPI *qqq)(XLOPER12 *, XLOPER12 *, XLOPER12 *);
    XLOPER12 *(WINAPI *bqqq)(double, XLOPER12 *, XLOPER12 *, XLOPER12 *);
    XLOPER12 *(WINAPI *bbqqq)(double, double, XLOPER12 *, XLOPER12 *, XLOPER12 *);
    XLOPER12 *(WINAPI *qqqqq)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *);
    XLOPER12 *(WINAPI *qb)(XLOPER12 *, double);
    XLOPER12 *(WINAPI *bqq)(double, XLOPER12 *, XLOPER12 *);
} udf_entry;
static const char *const sigs[] = {"BB", "BQ", "BBB", "BBQ", "BBBB", "BBBQ", "QQ", "QQQ", "BQQQ", "BBQQQ", "QQQQQ", "QB", "BQQ"};
/* Call a UDF by its parameter letters; d[i] is a B argument and q[i] a Q argument. */
static XLOPER12 *call_udf(FARPROC raw, const char *sig, const double *d, XLOPER12 **q) {
    udf_entry e; e.raw = raw;
    size_t i = 0;
    while (i < sizeof sigs / sizeof sigs[0] && strcmp(sig, sigs[i]) != 0) { ++i; }
    switch (i) {
    case 0: return e.bb(d[0], d[1]);
    case 1: return e.bq(d[0], q[1]);
    case 2: return e.bbb(d[0], d[1], d[2]);
    case 3: return e.bbq(d[0], d[1], q[2]);
    case 4: return e.bbbb(d[0], d[1], d[2], d[3]);
    case 5: return e.bbbq(d[0], d[1], d[2], q[3]);
    case 6: return e.qq(q[0], q[1]);
    case 7: return e.qqq(q[0], q[1], q[2]);
    case 8: return e.bqqq(d[0], q[1], q[2], q[3]);
    case 9: return e.bbqqq(d[0], d[1], q[2], q[3], q[4]);
    case 10: return e.qqqqq(q[0], q[1], q[2], q[3], q[4]);
    case 11: return e.qb(q[0], d[1]);
    case 12: return e.bqq(d[0], q[1], q[2]);
    default: return NULL;
    }
}
static XLOPER12 rcell[MAXR][MAXC], rop[MAXR];
/* Make range number i: one row of n numbers (zeros when v is NULL). */
static XLOPER12 *make_range(size_t i, const double *v, size_t n) {
    for (size_t j = 0; j < n; ++j) { rcell[i][j].xltype = xltypeNum; rcell[i][j].val.num = v == NULL ? 0 : v[j]; }
    rop[i].xltype = xltypeMulti; rop[i].val.array.lparray = rcell[i];
    rop[i].val.array.rows = 1; rop[i].val.array.columns = (int32_t)n;
    return &rop[i];
}
static double decode_bits(const char *hex) {
    if (strcmp(hex, "nan") == 0) { return (double)NAN; }
    uint64_t b = strtoull(hex, NULL, 16); double v; memcpy(&v, &b, sizeof v); return v;
}
static char *next_field(char **p, char sep) {
    char *s = *p; if (s == NULL) { return NULL; }
    char *e = strchr(s, sep);
    if (e != NULL) { *e = 0; *p = e + 1; } else { *p = NULL; }
    return s;
}
/* Parse "h,h,h" into v; returns the count or MAXC + 1 when too long. */
static size_t parse_list(char *text, double *v) {
    size_t n = 0; char *p = text;
    while (p != NULL && *p != 0) { const char *t = next_field(&p, ','); if (n >= MAXC) { return MAXC + 1; } v[n++] = decode_bits(t); }
    return n;
}
static double rvals[MAXC], want[2 * MAXC + 2];
static const char *const families[] = {"legendre", "chebyshev_t", "chebyshev_u", "hermite_h", "hermite_he", "laguerre", "gegenbauer", "jacobi"};
static char replay_text[1 << 20], replay_why[160];
/* Replay one CALL line: 1 equal, 0 different (replay_why set), -1 not registered or not expressible. */
static int replay_call( // NOLINT(readability-function-cognitive-complexity,readability-function-size)
char *line, HMODULE dll) {
    char *p = line; const char *tag = next_field(&p, '\t'); const char *type = next_field(&p, '\t'); const char *routine = next_field(&p, '\t');
    const char *args = next_field(&p, '\t'); const char *status = next_field(&p, '\t'); const char *output = next_field(&p, '\t');
    if (tag == NULL || type == NULL || routine == NULL || args == NULL || status == NULL || output == NULL) { (void)strcpy(replay_why, "malformed CALL"); return 0; }
    if (strcmp(type, "f64") != 0) { return -2; }
    char proc[96]; (void)snprintf(proc, sizeof proc, "xll_%s", routine);
    const char *types = NULL;
    for (size_t r = 0; r < sizeof rows / sizeof rows[0]; ++r) { if (strcmp(rows[r].proc, proc) == 0) { types = rows[r].types + 1; } }
    FARPROC fn = GetProcAddress(dll, proc);
    if (types == NULL || fn == NULL) { return -1; }
    char sig[8] = {0}; (void)memcpy(sig, types, strlen(types) - 1);
    double d[MAXR] = {0}; XLOPER12 *q[MAXR] = {0}; size_t last = 0; int ranges = 0; char *ap = args;
    for (size_t i = 0; sig[i] != 0; ++i) {
        char *tok = next_field(&ap, ' ');
        if (sig[i] == 'B') {
            if (tok == NULL || *tok == 0) { return -1; }
            if (tok[0] == 'i') { d[i] = strtod(tok + 1, NULL); }
            else if (tok[0] == 'x') { d[i] = decode_bits(tok + 1); }
            else if (tok[0] == 'F' && strchr(tok, ':') == NULL) {
                size_t f = 0; while (f < 8 && strcmp(tok + 1, families[f]) != 0) { ++f; }
                if (f == 8) { return -1; }
                d[i] = (double)f;
            } else { return -1; }
        } else {
            size_t n = last;
            if (tok != NULL && tok[0] == 'a') { n = parse_list(tok + 1, rvals); }
            else if (tok != NULL && tok[0] == 'i') { n = (size_t)strtoul(tok + 1, NULL, 10); }
            else if (tok != NULL) { return -1; }
            if (n > MAXC) { return -1; }
            last = n; q[i] = make_range((size_t)ranges, tok != NULL && tok[0] == 'a' ? rvals : NULL, n);
            if (n == 0) { q[i]->val.array.columns = 0; }
            ++ranges;
        }
    }
    if (ap != NULL && *ap != 0) { return -1; }
    XLOPER12 *res = call_udf(fn, sig, d, q);
    int code = (int)strtol(status, NULL, 10);
    if (res == NULL) { (void)strcpy(replay_why, "no result"); return 0; }
    if (code != 0) {
        int32_t err = code == 1 || code == 2 || code == 5 ? xlerrNum : xlerrValue;
        if (res->xltype == xltypeErr && res->val.err == err) { return 1; }
        (void)snprintf(replay_why, sizeof replay_why, "status %d: type %u err %d, want err %d", code, (unsigned)res->xltype, (int)res->val.err, (int)err);
        return 0;
    }
    size_t count = 0; char *op = output;
    while (op != NULL && *op != 0) {
        char *t = next_field(&op, ' ');
        if (t[0] == 'x' && count < (size_t)8192) { want[count++] = decode_bits(t + 1); }
        else if (t[0] == 'a') { size_t m = parse_list(t + 1, want + count); if (m > MAXC) { return -1; } count += m; }
    }
    size_t got = res->xltype == xltypeNum ? 1 : 0; const XLOPER12 *cells = res;
    if (res->xltype == xltypeMulti) { got = (size_t)res->val.array.rows * (size_t)res->val.array.columns; cells = res->val.array.lparray; }
    if (got != count) { (void)snprintf(replay_why, sizeof replay_why, "type %u: %u cells, want %u", (unsigned)res->xltype, (unsigned)got, (unsigned)count); return 0; }
    for (size_t i = 0; i < got; ++i) {
        double v = res->xltype == xltypeNum ? res->val.num : cells[i].val.num;
        if ((isnan(v) && isnan(want[i])) || same_bits(v, want[i])) { continue; }
        (void)snprintf(replay_why, sizeof replay_why, "cell %u differs", (unsigned)i); return 0;
    }
    return 1;
}
/* Replay the results file; returns the number of differences (a missing file counts as one). */
static unsigned run_replay(HMODULE dll, const char *path) {
    FILE *file = fopen(path, "r");
    if (file == NULL) { (void)fprintf(stderr, "results file missing: %s\n", path); return 1; }
    unsigned lines = 0; unsigned equal = 0; unsigned open_rows = 0; unsigned single = 0; unsigned diffs = 0; unsigned claimed = 0; int ended = 0;
    while (fgets(replay_text, sizeof replay_text, file) != NULL) {
        size_t len = strlen(replay_text);
        int whole = len > 0 && replay_text[len - 1] == '\n';
        if (whole) { replay_text[len - 1] = 0; }
        if (strncmp(replay_text, "END\t", 4) == 0) { ended = 1; claimed = (unsigned)strtoul(replay_text + 4, NULL, 10); continue; }
        ++lines; (void)strcpy(replay_why, "line too long");
        int r = whole ? replay_call(replay_text, dll) : 0;
        if (r == 1) { ++equal; } else if (r == -1) { ++open_rows; } else if (r == -2) { ++single; }
        else if (r == 0) { if (++diffs <= 10) { (void)fprintf(stderr, "replay line %u: %s\n", lines, replay_why); } }
    }
    (void)fclose(file);
    if (!ended || claimed != lines) { ++diffs; (void)fprintf(stderr, "replay: END line missing or count %u differs from %u lines\n", claimed, lines); }
    (void)printf("XLL replay: %u lines, %u equal, %u not registered or not expressible, %u single precision, %u differences\n", lines, equal, open_rows, single, diffs);
    return diffs;
}
