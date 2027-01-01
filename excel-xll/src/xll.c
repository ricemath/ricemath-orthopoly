#include <stddef.h>
#include <stdint.h>
#include <wchar.h>
#include <windows.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include "xll_abi.h"
#include "ricemath_orthopoly.h"
#include "ricemath_orthopoly_measured.h"
#include <math.h>
#include <string.h>

static xll_callback callback;
static _Thread_local XLOPER12 result, cells[1048577];
static _Thread_local double values[1048577];
static int excel12v(int fn, XLOPER12 *out, int count, XLOPER12 **args) {
    return callback(fn, count, args, out);
}
static XLOPER12 *error_result(int error) {
    result.xltype = xltypeErr; result.val.err = error; return &result;
}
static XLOPER12 *finish(int32_t status, size_t count, int column) {
    if (status != RM_ORTHOPOLY_OK) {
        return error_result(status == RM_ORTHOPOLY_INVALID_INPUT || status == RM_ORTHOPOLY_ORDER_TOO_LARGE || status == RM_ORTHOPOLY_NO_CONVERGENCE ? xlerrNum : xlerrValue);
    }
    result.xltype = xltypeNum; result.val.num = values[0];
    if (count == 1 && !column) { return &result; }
    for (size_t i = 0; i < count; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
    result.xltype = xltypeMulti;
    result.val.array.lparray = cells; result.val.array.rows = column ? (int32_t)count : 1; result.val.array.columns = column ? 1 : (int32_t)count;
    return &result;
}
static int degree_ok(double n) { return n >= 0 && n <= 1048576 && n == floor(n); }
#define SHAPE_value(name) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double n, double x); \
    XLOPER12 *WINAPI xll_##name(double n, double x) { \
        if (!degree_ok(n)) { return error_result(xlerrNum); } \
        return finish(rm_orthopoly_##name((size_t)n, x, values, NULL), 1, 0); }
#define SHAPE_pair(name) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double n, double x); \
    XLOPER12 *WINAPI xll_##name(double n, double x) { \
        if (!degree_ok(n)) { return error_result(xlerrNum); } \
        return finish(rm_orthopoly_##name((size_t)n, x, values, values + 1, NULL), 2, 0); }
#define SHAPE_all(name) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double x, XLOPER12 *input); \
    XLOPER12 *WINAPI xll_##name(double x, XLOPER12 *input) { \
        XLOPER12 coerced = {0}; XLOPER12 kind = {.val.w = xltypeMulti, .xltype = xltypeInt}; \
        XLOPER12 *args[] = {input, &kind}; \
        if (callback == NULL || input == NULL || excel12v(xlCoerce, &coerced, 2, args) != xlretSuccess) { return error_result(xlerrValue); } \
        size_t count = 0; \
        if ((coerced.xltype & 0xFFFU) == xltypeMulti && coerced.val.array.rows > 0 && coerced.val.array.columns > 0 && coerced.val.array.rows <= 1048577 && coerced.val.array.columns <= 1048577) { \
            count = (size_t)coerced.val.array.rows * (size_t)coerced.val.array.columns; } \
        XLOPER12 *free_args[] = {&coerced}; (void)excel12v(xlFree, NULL, 1, free_args); \
        if (count == 0 || count > 1048577) { return error_result(xlerrValue); } \
        return finish(rm_orthopoly_##name(x, values, count, NULL), count, 1); }
#define CAP 65536U
static _Thread_local double bufa[CAP], bufb[CAP], bufc[CAP], bufd[CAP], bufw[2 * CAP];
/* Count the cells of a range; copy numbers into dst (NaN for other cells) when dst is set. 0 on failure. */
static size_t range_read(XLOPER12 *input, double *dst) {
    XLOPER12 coerced = {0}; XLOPER12 kind = {.val.w = xltypeMulti, .xltype = xltypeInt};
    XLOPER12 *args[] = {input, &kind}; size_t count = 0;
    if (callback == NULL || input == NULL || excel12v(xlCoerce, &coerced, 2, args) != xlretSuccess) { return 0; }
    if ((coerced.xltype & 0xFFFU) == xltypeMulti && coerced.val.array.rows > 0 && coerced.val.array.columns > 0 && coerced.val.array.lparray != NULL) {
        size_t total = (size_t)coerced.val.array.rows * (size_t)coerced.val.array.columns;
        if (total <= CAP) {
            count = total;
            for (size_t i = 0; dst != NULL && i < count; ++i) { dst[i] = coerced.val.array.lparray[i].xltype == xltypeNum ? coerced.val.array.lparray[i].val.num : (double)NAN; }
        }
    }
    XLOPER12 *free_args[] = {&coerced}; (void)excel12v(xlFree, NULL, 1, free_args);
    return count;
}
/* Common size of up to three ranges; 0 when they differ or fail. */
static size_t range_n(XLOPER12 *a, XLOPER12 *b, XLOPER12 *c) {
    size_t n = range_read(a, NULL);
    return n > 0 && range_read(b, NULL) == n && (c == NULL || range_read(c, NULL) == n) ? n : 0;
}
/* Result row: bufa then bufb, count cells each. */
static XLOPER12 *rule_result(int32_t status, size_t count) {
    if (status == RM_ORTHOPOLY_OK) { memcpy(values, bufa, count * sizeof values[0]); memcpy(values + count, bufb, count * sizeof values[0]); }
    return finish(status, 2 * count, 0);
}
#define DECL(name, ...) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(__VA_ARGS__); XLOPER12 *WINAPI xll_##name(__VA_ARGS__)
#define SHAPE_value1(name) DECL(name, double n, double a, double x) { \
    if (!degree_ok(n)) { return error_result(xlerrNum); } \
    return finish(rm_orthopoly_##name((size_t)n, a, x, values, NULL), 1, 0); }
#define SHAPE_pair1(name) DECL(name, double n, double a, double x) { \
    if (!degree_ok(n)) { return error_result(xlerrNum); } \
    return finish(rm_orthopoly_##name((size_t)n, a, x, values, values + 1, NULL), 2, 0); }
#define SHAPE_value2(name) DECL(name, double n, double a, double b, double x) { \
    if (!degree_ok(n)) { return error_result(xlerrNum); } \
    return finish(rm_orthopoly_##name((size_t)n, a, b, x, values, NULL), 1, 0); }
#define SHAPE_pair2(name) DECL(name, double n, double a, double b, double x) { \
    if (!degree_ok(n)) { return error_result(xlerrNum); } \
    return finish(rm_orthopoly_##name((size_t)n, a, b, x, values, values + 1, NULL), 2, 0); }
#define SHAPE_all1(name) DECL(name, double a, double x, XLOPER12 *input) { \
    size_t count = range_read(input, NULL); \
    return count == 0 ? error_result(xlerrValue) : finish(rm_orthopoly_##name(a, x, values, count, NULL), count, 1); }
#define SHAPE_all2(name) DECL(name, double a, double b, double x, XLOPER12 *input) { \
    size_t count = range_read(input, NULL); \
    return count == 0 ? error_result(xlerrValue) : finish(rm_orthopoly_##name(a, b, x, values, count, NULL), count, 1); }
#define SHAPE_rule0(name) DECL(name, XLOPER12 *nodes, XLOPER12 *weights) { \
    size_t n = range_n(nodes, weights, NULL); \
    return n == 0 ? error_result(xlerrValue) : rule_result(rm_orthopoly_##name(bufa, bufb, n, NULL), n); }
#define SHAPE_rule0w(name) DECL(name, XLOPER12 *nodes, XLOPER12 *weights, XLOPER12 *work) { \
    size_t n = range_n(nodes, weights, work); \
    return n == 0 ? error_result(xlerrValue) : rule_result(rm_orthopoly_##name(bufa, bufb, bufw, n, NULL), n); }
#define SHAPE_rule1w(name) DECL(name, double a, XLOPER12 *nodes, XLOPER12 *weights, XLOPER12 *work) { \
    size_t n = range_n(nodes, weights, work); \
    return n == 0 ? error_result(xlerrValue) : rule_result(rm_orthopoly_##name(a, bufa, bufb, bufw, n, NULL), n); }
#define SHAPE_rule2w(name) DECL(name, double a, double b, XLOPER12 *nodes, XLOPER12 *weights, XLOPER12 *work) { \
    size_t n = range_n(nodes, weights, work); \
    return n == 0 ? error_result(xlerrValue) : rule_result(rm_orthopoly_##name(a, b, bufa, bufb, bufw, n, NULL), n); }
#define SHAPE_fromrec(name) DECL(name, XLOPER12 *alpha, XLOPER12 *beta, XLOPER12 *nodes, XLOPER12 *weights, XLOPER12 *work) { \
    size_t n = range_read(alpha, bufc); \
    if (n == 0 || range_read(beta, bufd) != n || range_n(nodes, weights, work) != n) { return error_result(xlerrValue); } \
    return rule_result(rm_orthopoly_##name(bufc, bufd, bufa, bufb, bufw, n, NULL), n); }
#define SHAPE_disc(name) DECL(name, XLOPER12 *nodes, XLOPER12 *weights, XLOPER12 *alpha, XLOPER12 *beta, XLOPER12 *work) { \
    size_t n = range_read(nodes, bufc); size_t m = range_n(alpha, beta, NULL); \
    if (n == 0 || m == 0 || range_read(weights, bufd) != n || range_read(work, NULL) == 0) { return error_result(xlerrValue); } \
    return rule_result(rm_orthopoly_##name(bufc, bufd, n, bufa, bufb, m, bufw, NULL), m); }
#define SHAPE_series(name) DECL(name, XLOPER12 *coeffs, double x) { \
    size_t n = range_read(coeffs, bufc); \
    return n == 0 ? error_result(xlerrValue) : finish(rm_orthopoly_##name(bufc, n, x, values, NULL), 1, 0); }
static int family_ok(double f) { return f >= 0 && f <= 1000 && f == floor(f); }
#define SHAPE_reccoef(name) DECL(name, double family, double k) { \
    if (!family_ok(family) || !degree_ok(k)) { return error_result(xlerrNum); } \
    return finish(rm_orthopoly_##name((int32_t)family, 0, 0, (size_t)k, values, values + 1, NULL), 2, 0); }
#define SHAPE_rectable(name) DECL(name, double family, XLOPER12 *alpha, XLOPER12 *beta) { \
    size_t n = range_n(alpha, beta, NULL); \
    if (!family_ok(family)) { return error_result(xlerrNum); } \
    return n == 0 ? error_result(xlerrValue) : rule_result(rm_orthopoly_##name((int32_t)family, 0, 0, bufa, bufb, n, NULL), n); }
#include "gap_shapes.h"
#define UDF(name, id, shape, help) SHAPE_##shape(name)
#include "udf_list.h"
#undef UDF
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
#define TYPES_u1 "QBBQ$"
#define TYPES_u2 "QBBBQQ$"
#define TYPES_u3 "QBBBBQQQ$"
#define TYPES_p1 "QBBQ$"
#define TYPES_p2 "QBBBQQ$"
#define TYPES_p3 "QBBBBQQQ$"
#define TYPES_rc "QBBBBQQ$"
#define UDF(name, id, shape, help) {"xll_" #name, TYPES_##shape, "ORTHOPOLY." #id, help},
#define UDFU(name, id, shape, help) {"xll_" #name "_u", TYPES_##shape, "ORTHOPOLY." #id "_U", help},
static const struct { const char *proc, *types, *name, *help; } rows[] = {
#include "udf_list.h"
#include "udf_u_list.h"
};
#undef UDF
#undef UDFU
static void string_operand(XLOPER12 *op, XCHAR *buffer, const char *text) {
    size_t len = strlen(text);
    if (len > 255) { len = 255; }
    buffer[0] = (XCHAR)len;
    for (size_t i = 0; i < len; ++i) { buffer[i + 1] = (unsigned char)text[i]; }
    op->xltype = xltypeStr; op->val.str = buffer;
}
/* Measured calls: n, the inputs, then one standard deviation for each input. The result has one
 * row for each output: value, std_dev, note. An empty standard deviation cell is 0. */
static int sd_read(const XLOPER12 *op, double *out) {
    uint32_t type = op == NULL ? xltypeMissing : op->xltype & 0xFFFU;
    *out = 0;
    if (type == xltypeNum) { *out = op->val.num; return 1; }
    return type == xltypeNil || type == xltypeMissing;
}
static _Thread_local XCHAR note_text[2][256];
static void u_row(XLOPER12 *row, const rm_measured_out *out, XCHAR *text) {
    int gone = (out->note & 0xFFU) == RM_ORTHOPOLY_NOTE_UNAVAILABLE;
    for (size_t j = 0; j < 2; ++j) {
        row[j].xltype = gone ? xltypeErr : xltypeNum;
        row[j].val.err = gone ? xlerrNA : 0;
        if (!gone) { row[j].val.num = j == 0 ? out->value : out->std_dev; }
    }
    string_operand(&row[2], text, out->note == 0 ? "" : rm_orthopoly_note_text(out->note));
}
static int u_status_error(int32_t status) {
    if (status == RM_ORTHOPOLY_UNAVAILABLE) { return xlerrNA; }
    int bad = status == RM_ORTHOPOLY_INVALID_INPUT || status == RM_ORTHOPOLY_ORDER_TOO_LARGE;
    bad = bad || status == RM_ORTHOPOLY_BAD_STD_DEV || status == RM_ORTHOPOLY_BAD_CORRELATION;
    return bad ? xlerrNum : xlerrValue;
}
static XLOPER12 *u_result(int32_t status, const rm_measured_out *outs, size_t count) {
    if (status != RM_ORTHOPOLY_OK) { return error_result(u_status_error(status)); }
    for (size_t k = 0; k < count; ++k) { u_row(cells + 3 * k, &outs[k], note_text[k]); }
    result.xltype = xltypeMulti;
    result.val.array.lparray = cells; result.val.array.rows = (int32_t)count; result.val.array.columns = 3;
    return &result;
}
#define SHAPE_u1(name) DECL(name##_u, double n, double x, const XLOPER12 *sx) { \
    double s0 = 0; rm_measured_out o; \
    if (!degree_ok(n)) { return error_result(xlerrNum); } \
    if (!sd_read(sx, &s0)) { return error_result(xlerrValue); } \
    return u_result(rm_orthopoly_##name##_u((size_t)n, (rm_measured){x, s0}, &o, NULL), &o, 1); }
#define SHAPE_u2(name) DECL(name##_u, double n, double a, double x, const XLOPER12 *sa, const XLOPER12 *sx) { \
    double s0 = 0; double s1 = 0; rm_measured_out o; \
    if (!degree_ok(n)) { return error_result(xlerrNum); } \
    if (!sd_read(sa, &s0) || !sd_read(sx, &s1)) { return error_result(xlerrValue); } \
    return u_result(rm_orthopoly_##name##_u((size_t)n, (rm_measured){a, s0}, (rm_measured){x, s1}, &o, NULL), &o, 1); }
#define SHAPE_u3(name) DECL(name##_u, double n, double a, double b, double x, const XLOPER12 *sa, const XLOPER12 *sb, const XLOPER12 *sx) { \
    double s0 = 0; double s1 = 0; double s2 = 0; rm_measured_out o; \
    if (!degree_ok(n)) { return error_result(xlerrNum); } \
    if (!sd_read(sa, &s0) || !sd_read(sb, &s1) || !sd_read(sx, &s2)) { return error_result(xlerrValue); } \
    return u_result(rm_orthopoly_##name##_u((size_t)n, (rm_measured){a, s0}, (rm_measured){b, s1}, (rm_measured){x, s2}, &o, NULL), &o, 1); }
#define SHAPE_p1(name) DECL(name##_u, double n, double x, const XLOPER12 *sx) { \
    double s0 = 0; rm_measured_pair_out o; \
    if (!degree_ok(n)) { return error_result(xlerrNum); } \
    if (!sd_read(sx, &s0)) { return error_result(xlerrValue); } \
    int32_t status = rm_orthopoly_##name##_u((size_t)n, (rm_measured){x, s0}, &o, NULL); \
    return u_result(status, &o.value, 2); }
#define SHAPE_p2(name) DECL(name##_u, double n, double a, double x, const XLOPER12 *sa, const XLOPER12 *sx) { \
    double s0 = 0; double s1 = 0; rm_measured_pair_out o; \
    if (!degree_ok(n)) { return error_result(xlerrNum); } \
    if (!sd_read(sa, &s0) || !sd_read(sx, &s1)) { return error_result(xlerrValue); } \
    int32_t status = rm_orthopoly_##name##_u((size_t)n, (rm_measured){a, s0}, (rm_measured){x, s1}, &o, NULL); \
    return u_result(status, &o.value, 2); }
#define SHAPE_p3(name) DECL(name##_u, double n, double a, double b, double x, const XLOPER12 *sa, const XLOPER12 *sb, const XLOPER12 *sx) { \
    double s0 = 0; double s1 = 0; double s2 = 0; rm_measured_pair_out o; \
    if (!degree_ok(n)) { return error_result(xlerrNum); } \
    if (!sd_read(sa, &s0) || !sd_read(sb, &s1) || !sd_read(sx, &s2)) { return error_result(xlerrValue); } \
    int32_t status = rm_orthopoly_##name##_u((size_t)n, (rm_measured){a, s0}, (rm_measured){b, s1}, (rm_measured){x, s2}, &o, NULL); \
    return u_result(status, &o.value, 2); }
#define SHAPE_rc(name) DECL(name##_u, double family, double k, double a, double b, const XLOPER12 *sa, const XLOPER12 *sb) { \
    double s0 = 0; double s1 = 0; rm_measured_pair_out o; \
    if (!family_ok(family) || !degree_ok(k)) { return error_result(xlerrNum); } \
    if (!sd_read(sa, &s0) || !sd_read(sb, &s1)) { return error_result(xlerrValue); } \
    int32_t status = rm_orthopoly_##name##_u((int32_t)family, (size_t)k, (rm_measured){a, s0}, (rm_measured){b, s1}, &o, NULL); \
    return u_result(status, &o.value, 2); }
#define UDFU(name, id, shape, help) SHAPE_##shape(name)
#define UDF(name, id, shape, help)
#include "udf_u_list.h"
#undef UDF
#undef UDFU
__declspec(dllexport) int WINAPI xlAutoOpen(void);
int WINAPI xlAutoOpen(void) {
    FARPROC symbol = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    memcpy((void *)&callback, (const void *)&symbol, sizeof callback);
    if (callback == NULL) { return 0; }
    XLOPER12 module = {0};
    if (excel12v(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int ok = 1;
    for (size_t row = 0; row < sizeof rows / sizeof rows[0]; ++row) {
        const char *texts[] = {rows[row].proc, rows[row].types, rows[row].name, "", "1", "ricemath orthopoly", "", "", rows[row].help};
        XLOPER12 operands[9] = {0}; XLOPER12 registered = {0}; XCHAR buffers[9][256];
        XLOPER12 *args[10] = {&module};
        for (size_t i = 0; i < 9; ++i) { string_operand(&operands[i], buffers[i], texts[i]); args[i + 1] = &operands[i]; }
        if (excel12v(xlfRegister, &registered, 10, args) != xlretSuccess || registered.xltype != xltypeNum) { ok = 0; break; }
    }
    XLOPER12 *args[] = {&module}; (void)excel12v(xlFree, NULL, 1, args);
    return ok;
}
__declspec(dllexport) int WINAPI xlAutoClose(void);
int WINAPI xlAutoClose(void) { return 1; }
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR name[256];
    if (action == NULL || action->xltype != xltypeNum || action->val.num != 1) { return error_result(xlerrValue); }
    string_operand(&result, name, "ricemath orthopoly"); return &result;
}
