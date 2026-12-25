#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
#include <stddef.h>
#include <stdint.h>
#include <windows.h>
#ifndef _WIN64
#error This XLL supports 64-bit Windows only.
#endif
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t w;
        struct { XLOPER12 *lparray; int32_t rows, columns; } array;
        unsigned char padding[24];
    } val;
    uint32_t xltype;
};
/* Win64: the largest union member occupies 24 bytes; the 4-byte tag follows
 * at 24, then 4 bytes of tail padding give 32 bytes at 8-byte alignment. */
_Static_assert(sizeof(XCHAR) == 2, "Excel UTF-16 character");
_Static_assert(sizeof(XLOPER12) == 32, "Excel Win64 operand size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "Excel Win64 type offset");
enum { xltypeNum = 1, xltypeStr = 2, xltypeErr = 16, xltypeMulti = 64,
       xltypeInt = 2048, xltypeNil = 256, xltypeMissing = 128, xlerrValue = 15, xlerrNum = 36, xlerrNA = 42, xlretSuccess = 0,
       xlSpecial = 0x4000, xlFree = xlSpecial, xlCoerce = xlSpecial | 2,
       xlGetName = xlSpecial | 9, xlfRegister = 149 };
typedef int (WINAPI *xll_callback)(int, int, XLOPER12 **, XLOPER12 *);
#endif
