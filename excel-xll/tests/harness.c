#include <stddef.h>
#include <stdint.h>
#include <wchar.h>
#include <windows.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include <errhandlingapi.h>
#include <stringapiset.h>
#include <winnls.h>
#include "xll_abi.h"
#include "ricemath_orthopoly.h"
#include "ricemath_orthopoly_uncertain.h"
#include <math.h>
#include <stdio.h>
#include <string.h>

#define UDF(name, id, shape, help) {"xll_" #name, "ORTHOPOLY." #id, TYPES_##shape, help},
#define UDFU(name, id, shape, help) {"xll_" #name "_u", "ORTHOPOLY." #id "_U", TYPES_##shape, help},
#define TYPES_u1 "QBBQ$"
#define TYPES_u2 "QBBBQQ$"
#define TYPES_u3 "QBBBBQQQ$"
#define TYPES_p1 "QBBQ$"
#define TYPES_p2 "QBBBQQ$"
#define TYPES_p3 "QBBBBQQQ$"
#define TYPES_rc "QBBBBQQ$"
#include "gap_types.h"
#define TYPES_value "QBB$"
#define TYPES_pair "QBB$"
#define TYPES_all "QBQ$"
#define TYPES_value1 "QBBB$"
#define TYPES_pair1 "QBBB$"
#define TYPES_all1 "QBBQ$"
#define TYPES_value2 "QBBBB$"
#define TYPES_pair2 "QBBBB$"
#define TYPES_all2 "QBBBQ$"
#define TYPES_rule0 "QQQ$"
#define TYPES_rule0w "QQQQ$"
#define TYPES_rule1w "QBQQQ$"
#define TYPES_rule2w "QBBQQQ$"
#define TYPES_fromrec "QQQQQQ$"
#define TYPES_disc "QQQQQQ$"
#define TYPES_series "QQB$"
#define TYPES_reccoef "QBB$"
#define TYPES_rectable "QBQQ$"
static const struct { const char *proc, *name, *types, *help; } rows[] = {
#include "udf_list.h"
#include "udf_u_list.h"
};
#undef UDF
#undef UDFU
static unsigned seen[sizeof rows / sizeof rows[0]], failures, frees;
static int reject_registration, reject_coercion;
static void check(int ok) { if (!ok) { ++failures; (void)fprintf(stderr, "check failed\n"); } }
static int text_is(const XLOPER12 *op, const char *text) {
    size_t len = strlen(text);
    if (op == NULL || op->xltype != xltypeStr || op->val.str == NULL || op->val.str[0] != len) { return 0; }
    for (size_t i = 0; i < len; ++i) { if (op->val.str[i + 1] != (unsigned char)text[i]) { return 0; } }
    return 1;
}
__declspec(dllexport) int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result);
int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result) {
    if (fn == xlGetName) {
        static XCHAR name[] = {4, 't', 'e', 's', 't'};
        result->xltype = xltypeStr; result->val.str = name; return xlretSuccess;
    }
    if (fn == xlFree) { ++frees; return xlretSuccess; }
    if (fn == xlCoerce) {
        if (reject_coercion || count != 2 || args[0] == NULL) { return 1; }
        *result = *args[0]; return xlretSuccess;
    }
    if (fn != xlfRegister || count != 10) { return 1; }
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        if (!text_is(args[1], rows[i].proc)) { continue; }
        ++seen[i]; check(text_is(args[2], rows[i].types)); check(text_is(args[3], rows[i].name));
        check(text_is(args[6], "ricemath orthopoly")); check(text_is(args[9], rows[i].help));
        result->xltype = reject_registration ? xltypeErr : xltypeNum; result->val.num = 1;
        return xlretSuccess;
    }
    return 1;
}
static int same_bits(double a, double b) {
    uint64_t left = 0; uint64_t right = 0;
    memcpy(&left, &a, sizeof left); memcpy(&right, &b, sizeof right); return left == right;
}
static void check_result(const XLOPER12 *result, const double *expected, size_t len, int column) {
    check(result != NULL); if (result == NULL) { return; }
    if (len == 1 && !column) { check(result->xltype == xltypeNum); check(same_bits(result->val.num, expected[0])); return; }
    check(result->xltype == xltypeMulti);
    if (result->xltype != xltypeMulti) { return; }
    check(result->val.array.rows == (column ? (int32_t)len : 1) && result->val.array.columns == (column ? 1 : (int32_t)len));
    if (result->val.array.lparray == NULL || result->val.array.rows != (column ? (int32_t)len : 1) || result->val.array.columns != (column ? 1 : (int32_t)len)) { check(0); return; }
    for (size_t i = 0; i < len; ++i) {
        check(result->val.array.lparray[i].xltype == xltypeNum);
        check(same_bits(result->val.array.lparray[i].val.num, expected[i]));
    }
}
static void check_error(const XLOPER12 *result, int error) { check(result != NULL && result->xltype == xltypeErr && result->val.err == error); }
#include <stdlib.h>
#define MAXR 6
#define MAXC 4096
typedef union {
    FARPROC raw;
    XLOPER12 *(WINAPI *zero)(void);
    XLOPER12 *(WINAPI *b)(double);
    XLOPER12 *(WINAPI *bbbbb)(double, double, double, double, double);
    XLOPER12 *(WINAPI *qbbbb)(XLOPER12 *, double, double, double, double);
    XLOPER12 *(WINAPI *qbb)(XLOPER12 *, double, double);
    XLOPER12 *(WINAPI *bbqqqb)(double, double, XLOPER12 *, XLOPER12 *, XLOPER12 *, double);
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
static const char *const sigs[] = {"BB", "BQ", "BBB", "BBQ", "BBBB", "BBBQ", "QQ", "QQQ", "BQQQ", "BBQQQ", "QQQQQ", "QB", "BQQ", "", "B", "BBBBB", "QBBBB", "QBB", "BBQQQB"};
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
    case 13: return e.zero();
    case 14: return e.b(d[0]);
    case 15: return e.bbbbb(d[0], d[1], d[2], d[3], d[4]);
    case 16: return e.qbbbb(q[0], d[1], d[2], d[3], d[4]);
    case 17: return e.qbb(q[0], d[1], d[2]);
    case 18: return e.bbqqqb(d[0], d[1], q[2], q[3], q[4], d[5]);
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
unsigned run_replay(HMODULE dll, const char *path);
#ifndef __clang__ /* the gate builds one translation unit, so the replay source is textually part of it */
#include "replay.c"
#include "gap_replay.c"
#endif
static XLOPER12 *none_q[5];
unsigned run_uncertain_reference(HMODULE dll, const char *path);
unsigned run_uncertain_edges(HMODULE dll);
#ifndef __clang__ /* the _U check is textually part of the same translation unit */
#include "uncertain.c"
#endif
unsigned run_docs(HMODULE dll, const char *path);
#ifndef __clang__ /* the document check is textually part of the same translation unit */
#include "docs.c"
#endif
#define TEST_value(name) \
    double expected[6] = {0}; \
    typedef XLOPER12 * (WINAPI *fn_type)(double, double); fn_type fn = NULL; \
    memcpy((void *)&fn, (const void *)&symbol, sizeof fn); if (fn == NULL) { return 1; } \
    check(rm_orthopoly_##name(5, 0.3, expected, NULL) == 0); check_result(fn(5, 0.3), expected, 1, 0); \
    check_error(fn(-1, 0.3), xlerrNum); check_error(fn(0.5, 0.3), xlerrNum); check_error(fn(NAN, 0.3), xlerrNum); check_error(fn(1048577, 0.3), xlerrNum); \
    check(rm_orthopoly_##name(0, 0.3, expected, NULL) == 0); check_result(fn(0, 0.3), expected, 1, 0)
#define TEST_pair(name) \
    double expected[6] = {0}; \
    typedef XLOPER12 * (WINAPI *fn_type)(double, double); fn_type fn = NULL; \
    memcpy((void *)&fn, (const void *)&symbol, sizeof fn); if (fn == NULL) { return 1; } \
    check(rm_orthopoly_##name(5, 0.3, expected, expected + 1, NULL) == 0); check_result(fn(5, 0.3), expected, 2, 0); \
    check_error(fn(-1, 0.3), xlerrNum); check_error(fn(5, INFINITY), xlerrNum)
#define TEST_all(name) \
    double expected[6] = {0}; \
    typedef XLOPER12 * (WINAPI *fn_type)(double, XLOPER12 *); fn_type fn = NULL; \
    memcpy((void *)&fn, (const void *)&symbol, sizeof fn); if (fn == NULL) { return 1; } \
    XLOPER12 cells[6] = {0}; XLOPER12 input = {.val.array = {cells, 2, 3}, .xltype = xltypeMulti}; \
    check(rm_orthopoly_##name(0.3, expected, 6, NULL) == 0); check_result(fn(0.3, &input), expected, 6, 1); \
    check_error(fn(INFINITY, &input), xlerrNum); input.val.array.rows = 0; check_error(fn(0.3, &input), xlerrValue); \
    input.val.array.rows = 2; reject_coercion = 1; check_error(fn(0.3, &input), xlerrValue); reject_coercion = 0; \
    input.val.array.rows = 1; input.val.array.columns = 1; check(rm_orthopoly_##name(0.3, expected, 1, NULL) == 0); check_result(fn(0.3, &input), expected, 1, 1); \
    input.val.array.rows = 1048577; input.val.array.columns = 2; check_error(fn(0.3, &input), xlerrValue); \
    input.xltype = xltypeNum; check_error(fn(0.3, &input), xlerrValue)
#define TEST_value1(name) { double e[16]; const double a[5] = {5, 0.7, 0.3}; const double b[5] = {-1, 0.7, 0.3}; \
    check(rm_orthopoly_##name(5, 0.7, 0.3, e, NULL) == 0); check_result(call_udf(symbol, "BBB", a, none_q), e, 1, 0); check_error(call_udf(symbol, "BBB", b, none_q), xlerrNum); }
#define TEST_pair1(name) { double e[16]; const double a[5] = {5, 0.7, 0.3}; const double b[5] = {-1, 0.7, 0.3}; \
    check(rm_orthopoly_##name(5, 0.7, 0.3, e, e + 1, NULL) == 0); check_result(call_udf(symbol, "BBB", a, none_q), e, 2, 0); check_error(call_udf(symbol, "BBB", b, none_q), xlerrNum); }
#define TEST_value2(name) { double e[16]; const double a[5] = {5, 0.5, 0.25, 0.3}; const double b[5] = {-1, 0.5, 0.25, 0.3}; \
    check(rm_orthopoly_##name(5, 0.5, 0.25, 0.3, e, NULL) == 0); check_result(call_udf(symbol, "BBBB", a, none_q), e, 1, 0); check_error(call_udf(symbol, "BBBB", b, none_q), xlerrNum); }
#define TEST_pair2(name) { double e[16]; const double a[5] = {5, 0.5, 0.25, 0.3}; const double b[5] = {-1, 0.5, 0.25, 0.3}; \
    check(rm_orthopoly_##name(5, 0.5, 0.25, 0.3, e, e + 1, NULL) == 0); check_result(call_udf(symbol, "BBBB", a, none_q), e, 2, 0); check_error(call_udf(symbol, "BBBB", b, none_q), xlerrNum); }
#define TEST_all1(name) { double e[16]; const double a[5] = {0.7, 0.3}; const double b[5] = {0.7, INFINITY}; XLOPER12 *q[5] = {0}; q[2] = make_range(0, NULL, 6); \
    check(rm_orthopoly_##name(0.7, 0.3, e, 6, NULL) == 0); check_result(call_udf(symbol, "BBQ", a, q), e, 6, 1); check_error(call_udf(symbol, "BBQ", b, q), xlerrNum); \
    q[2] = make_range(0, NULL, 0); check_error(call_udf(symbol, "BBQ", a, q), xlerrValue); }
#define TEST_all2(name) { double e[16]; const double a[5] = {0.5, 0.25, 0.3}; const double b[5] = {0.5, 0.25, INFINITY}; XLOPER12 *q[5] = {0}; q[3] = make_range(0, NULL, 6); \
    check(rm_orthopoly_##name(0.5, 0.25, 0.3, e, 6, NULL) == 0); check_result(call_udf(symbol, "BBBQ", a, q), e, 6, 1); check_error(call_udf(symbol, "BBBQ", b, q), xlerrNum); \
    q[3] = make_range(0, NULL, 0); check_error(call_udf(symbol, "BBBQ", a, q), xlerrValue); }
#define TEST_rule0(name) { double e[16]; const double d[5] = {0}; XLOPER12 *q[5] = {make_range(0, NULL, 4), make_range(1, NULL, 4), NULL, NULL, NULL}; \
    check(rm_orthopoly_##name(e, e + 4, 4, NULL) == 0); check_result(call_udf(symbol, "QQ", d, q), e, 8, 0); \
    q[1] = make_range(1, NULL, 3); check_error(call_udf(symbol, "QQ", d, q), xlerrValue); }
#define TEST_rule0w(name) { double e[16]; double w[16]; const double d[5] = {0}; XLOPER12 *q[5] = {make_range(0, NULL, 4), make_range(1, NULL, 4), make_range(2, NULL, 4), NULL, NULL}; \
    check(rm_orthopoly_##name(e, e + 4, w, 4, NULL) == 0); check_result(call_udf(symbol, "QQQ", d, q), e, 8, 0); \
    q[2] = make_range(2, NULL, 3); check_error(call_udf(symbol, "QQQ", d, q), xlerrValue); }
#define TEST_rule1w(name) { double e[16]; double w[16]; const double d[5] = {0.5}; XLOPER12 *q[5] = {NULL, make_range(1, NULL, 4), make_range(2, NULL, 4), make_range(3, NULL, 4), NULL}; \
    check(rm_orthopoly_##name(0.5, e, e + 4, w, 4, NULL) == 0); check_result(call_udf(symbol, "BQQQ", d, q), e, 8, 0); \
    q[3] = make_range(3, NULL, 3); check_error(call_udf(symbol, "BQQQ", d, q), xlerrValue); }
#define TEST_rule2w(name) { double e[16]; double w[16]; const double d[5] = {0.5, 0.25}; XLOPER12 *q[5] = {NULL, NULL, make_range(2, NULL, 4), make_range(3, NULL, 4), make_range(4, NULL, 4)}; \
    check(rm_orthopoly_##name(0.5, 0.25, e, e + 4, w, 4, NULL) == 0); check_result(call_udf(symbol, "BBQQQ", d, q), e, 8, 0); \
    q[4] = make_range(4, NULL, 3); check_error(call_udf(symbol, "BBQQQ", d, q), xlerrValue); }
#define TEST_fromrec(name) { double e[16]; double w[16]; double al[4]; double be[4]; const double d[5] = {0}; \
    check(rm_orthopoly_recurrence_table(RM_ORTHOPOLY_FAMILY_LEGENDRE, 0, 0, al, be, 4, NULL) == 0); check(rm_orthopoly_##name(al, be, e, e + 4, w, 4, NULL) == 0); \
    XLOPER12 *q[5] = {make_range(0, al, 4), make_range(1, be, 4), make_range(2, NULL, 4), make_range(3, NULL, 4), make_range(4, NULL, 4)}; \
    check_result(call_udf(symbol, "QQQQQ", d, q), e, 8, 0); q[1] = make_range(1, be, 3); check_error(call_udf(symbol, "QQQQQ", d, q), xlerrValue); }
#define TEST_disc(name) { double e[16]; double w[16]; double nd[4]; double wt[4]; const double d[5] = {0}; \
    check(rm_orthopoly_gauss_legendre(nd, wt, 4, NULL) == 0); check(rm_orthopoly_##name(nd, wt, 4, e, e + 4, 4, w, NULL) == 0); \
    XLOPER12 *q[5] = {make_range(0, nd, 4), make_range(1, wt, 4), make_range(2, NULL, 4), make_range(3, NULL, 4), make_range(4, NULL, 8)}; \
    check_result(call_udf(symbol, "QQQQQ", d, q), e, 8, 0); q[1] = make_range(1, wt, 3); check_error(call_udf(symbol, "QQQQQ", d, q), xlerrValue); }
#define TEST_series(name) { double e[16]; const double c[3] = {1, 2, 3}; const double d[5] = {0, 0.3}; XLOPER12 *q[5] = {make_range(0, c, 3), NULL, NULL, NULL, NULL}; \
    check(rm_orthopoly_##name(c, 3, 0.3, e, NULL) == 0); check_result(call_udf(symbol, "QB", d, q), e, 1, 0); \
    q[0] = make_range(0, c, 0); check_error(call_udf(symbol, "QB", d, q), xlerrValue); }
#define TEST_reccoef(name) { double e[16]; const double a[5] = {1, 3}; const double b[5] = {1.5, 3}; \
    check(rm_orthopoly_##name(1, 0, 0, 3, e, e + 1, NULL) == 0); check_result(call_udf(symbol, "BB", a, none_q), e, 2, 0); check_error(call_udf(symbol, "BB", b, none_q), xlerrNum); }
#define TEST_rectable(name) { double e[16]; const double d[5] = {0}; XLOPER12 *q[5] = {NULL, make_range(1, NULL, 5), make_range(2, NULL, 5), NULL, NULL}; \
    check(rm_orthopoly_##name(0, 0, 0, e, e + 5, 5, NULL) == 0); check_result(call_udf(symbol, "BQQ", d, q), e, 10, 0); \
    q[2] = make_range(2, NULL, 4); check_error(call_udf(symbol, "BQQ", d, q), xlerrValue); }
#include "gaps.h"
#define UDF(name, id, shape, help) static int test_##name(HMODULE dll) { FARPROC symbol = GetProcAddress(dll, "xll_" #name); if (symbol == NULL) { return 1; } TEST_##shape(name); return 0; }
#include "udf_list.h"
#undef UDF
#define UDF(name, id, shape, help) test_##name,
static int (*const udf_tests[])(HMODULE) = {
#include "udf_list.h"
};
#undef UDF
static void check_exports(void) {
    static const char *const exports[] = {"legendre_p", "legendre_p_with_derivative", "legendre_p_all", "chebyshev_t", "chebyshev_t_with_derivative", "chebyshev_t_all",
        "chebyshev_u", "chebyshev_u_with_derivative", "chebyshev_u_all", "hermite_h", "hermite_h_with_derivative", "hermite_h_all", "hermite_he", "hermite_he_with_derivative", "hermite_he_all",
        "laguerre_l", "laguerre_l_with_derivative", "laguerre_l_all", "gen_laguerre_l", "gen_laguerre_l_with_derivative", "gen_laguerre_l_all", "gegenbauer_c", "gegenbauer_c_with_derivative", "gegenbauer_c_all",
        "jacobi_p", "jacobi_p_with_derivative", "jacobi_p_all", "recurrence_coefficients", "recurrence_table", "chebyshev_series", "legendre_series", "gauss_legendre", "gauss_chebyshev_t", "gauss_chebyshev_u",
        "gauss_lobatto_legendre", "gauss_radau_legendre", "gauss_hermite", "gauss_hermite_e", "gauss_laguerre", "gauss_gen_laguerre", "gauss_gegenbauer", "gauss_jacobi", "gauss_from_recurrence", "stieltjes", "lanczos"};
    for (size_t i = 0; i < sizeof exports / sizeof exports[0]; ++i) {
        int found = 0; char proc[96]; (void)snprintf(proc, sizeof proc, "xll_%s", exports[i]);
        for (size_t j = 0; j < sizeof rows / sizeof rows[0]; ++j) { if (strcmp(rows[j].proc, proc) == 0) { found = 1; } }
        if (!found) { (void)fprintf(stderr, "no UDF row for C export %s\n", exports[i]); check(0); }
    }
}
int main(
int argc, char **argv) {
    if (argc < 2) { return 2; }
    wchar_t path[1024];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 1024) == 0) { return 2; }
    HMODULE dll = LoadLibraryW(path);
    if (dll == NULL) { (void)fprintf(stderr, "LoadLibrary failed: %lu\n", GetLastError()); return 1; }
    typedef int (WINAPI *lifecycle)(void);
    lifecycle open_fn = NULL; lifecycle close_fn = NULL;
    FARPROC symbol = GetProcAddress(dll, "xlAutoOpen"); memcpy((void *)&open_fn, (const void *)&symbol, sizeof open_fn);
    symbol = GetProcAddress(dll, "xlAutoClose"); memcpy((void *)&close_fn, (const void *)&symbol, sizeof close_fn);
    if (open_fn == NULL || close_fn == NULL) { return 1; }
    check(open_fn() == 1); check(frees == 1);
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) { check(seen[i] == 1); }
    typedef XLOPER12 * (WINAPI *manager_type)(const XLOPER12 *);
    manager_type manager = NULL; symbol = GetProcAddress(dll, "xlAddInManagerInfo12");
    memcpy((void *)&manager, (const void *)&symbol, sizeof manager);
    if (manager == NULL) { return 1; }
    XLOPER12 action = {.val.num = 1, .xltype = xltypeNum};
    check(text_is(manager(&action), "ricemath orthopoly")); check_error(manager(NULL), xlerrValue);
    for (size_t i = 0; i < sizeof udf_tests / sizeof udf_tests[0]; ++i) { if (udf_tests[i](dll) != 0) { return 1; } }
    check_exports();
#ifndef __clang__
    gap_support_pins(dll);
    gap_fixture(dll, "tests/fixtures/assoc_legendre.tsv", 1);
    gap_fixture(dll, "tests/fixtures/zernike.tsv", 0);
#endif
    if (argc > 2) { failures += run_replay(dll, argv[2]); } else { check(0); }
    failures += run_uncertain_reference(dll, "tests/data/uncertain_reference.tsv"); failures += run_uncertain_edges(dll);
    failures += run_docs(dll, "docs/excel-xll.md");
    reject_registration = 1; check(open_fn() == 0); check(close_fn() == 1);
    check(FreeLibrary(dll) != 0);
    (void)printf("XLL harness: %u failures, %u UDFs checked\n", failures, (unsigned)(sizeof rows / sizeof rows[0]));
    return failures == 0 ? 0 : 1;
}
