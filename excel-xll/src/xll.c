#include <stddef.h>
#include <stdint.h>
#include <wchar.h>
#include <windows.h> // NOLINT(misc-include-cleaner): Prerequisite for the Windows component headers.
#include <minwindef.h>
#include <libloaderapi.h>
#include <errhandlingapi.h>
#include <stringapiset.h>
#include <winnls.h>
#include "xll_abi.h"
#include "ricemath_orthopoly.h"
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
static int degree_ok(double n) { return (n <= 1048576.0) && n >= 0 && n <= 1048576 && n == floor(n); }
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
#define UDF(name, id, shape, help) SHAPE_##shape(name)
#include "udf_list.h"
#undef UDF
#define TYPES_value "QBB$"
#define TYPES_pair "QBB$"
#define TYPES_all "QBQ$"
#define UDF(name, id, shape, help) {"xll_" #name, TYPES_##shape, "ORTHOPOLY." #id, help},
static const struct { const char *proc, *types, *name, *help; } rows[] = {
#include "udf_list.h"
};
#undef UDF
static void string_operand(XLOPER12 *op, XCHAR *buffer, const char *text) {
    size_t len = strlen(text);
    if (len > 255) { len = 255; }
    buffer[0] = (XCHAR)len;
    for (size_t i = 0; i < len; ++i) { buffer[i + 1] = (unsigned char)text[i]; }
    op->xltype = xltypeStr; op->val.str = buffer;
}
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
