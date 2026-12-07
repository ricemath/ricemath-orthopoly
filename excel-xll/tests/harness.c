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
#include <math.h>
#include <stdio.h>
#include <string.h>

#define UDF(name, id, shape, help) {"xll_" #name, "ORTHOPOLY." #id, TYPES_##shape, help},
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
};
#undef UDF
static unsigned seen[sizeof rows / sizeof rows[0]], failures, frees;
static int reject_registration, reject_coercion;
static void check(int ok) { if (!ok) { ++failures; (void)fprintf(stderr, "check failed\n"); } }
static int text_is(const XLOPER12 *op, const char *text) {
    size_t len = strlen(text);
    if (op->xltype != xltypeStr || op->val.str == NULL || op->val.str[0] != len) { return 0; }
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
int main(int argc, char **argv) {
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
    double expected[6] = {0};
#define TEST_value(name) \
    typedef XLOPER12 * (WINAPI *fn_type)(double, double); fn_type fn = NULL; \
    memcpy((void *)&fn, (const void *)&symbol, sizeof fn); if (fn == NULL) { return 1; } \
    check(rm_orthopoly_##name(5, 0.3, expected, NULL) == 0); check_result(fn(5, 0.3), expected, 1, 0); \
    check_error(fn(-1, 0.3), xlerrNum); check_error(fn(0.5, 0.3), xlerrNum); check_error(fn(NAN, 0.3), xlerrNum); check_error(fn(1048577, 0.3), xlerrNum); \
    check(rm_orthopoly_##name(0, 0.3, expected, NULL) == 0); check_result(fn(0, 0.3), expected, 1, 0)
#define TEST_pair(name) \
    typedef XLOPER12 * (WINAPI *fn_type)(double, double); fn_type fn = NULL; \
    memcpy((void *)&fn, (const void *)&symbol, sizeof fn); if (fn == NULL) { return 1; } \
    check(rm_orthopoly_##name(5, 0.3, expected, expected + 1, NULL) == 0); check_result(fn(5, 0.3), expected, 2, 0); \
    check_error(fn(-1, 0.3), xlerrNum); check_error(fn(5, INFINITY), xlerrNum)
#define TEST_all(name) \
    typedef XLOPER12 * (WINAPI *fn_type)(double, XLOPER12 *); fn_type fn = NULL; \
    memcpy((void *)&fn, (const void *)&symbol, sizeof fn); if (fn == NULL) { return 1; } \
    XLOPER12 cells[6] = {0}; XLOPER12 input = {.val.array = {cells, 2, 3}, .xltype = xltypeMulti}; \
    check(rm_orthopoly_##name(0.3, expected, 6, NULL) == 0); check_result(fn(0.3, &input), expected, 6, 1); \
    check_error(fn(INFINITY, &input), xlerrNum); input.val.array.rows = 0; check_error(fn(0.3, &input), xlerrValue); \
    input.val.array.rows = 2; reject_coercion = 1; check_error(fn(0.3, &input), xlerrValue); reject_coercion = 0; \
    input.val.array.rows = 1; input.val.array.columns = 1; check(rm_orthopoly_##name(0.3, expected, 1, NULL) == 0); check_result(fn(0.3, &input), expected, 1, 1); \
    input.val.array.rows = 1048577; input.val.array.columns = 2; check_error(fn(0.3, &input), xlerrValue); \
    input.xltype = xltypeNum; check_error(fn(0.3, &input), xlerrValue)
#define UDF(name, id, shape, help) { symbol = GetProcAddress(dll, "xll_" #name); TEST_##shape(name); }
#include "udf_list.h"
#undef UDF
    reject_registration = 1; check(open_fn() == 0); check(close_fn() == 1);
    check(FreeLibrary(dll) != 0);
    (void)printf("XLL harness: %u failures, %u UDFs checked\n", failures, (unsigned)(sizeof rows / sizeof rows[0]));
    return failures == 0 ? 0 : 1;
}
