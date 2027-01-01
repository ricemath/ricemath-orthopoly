# C library

The public header is `include/ricemath_orthopoly.h`. The full guide is
[C API](../docs/c-api.md).

## Number types

Plain functions take `double`. The `_f32` forms take and return `float` through
caller-owned output pointers. For example, `rm_orthopoly_legendre_p_f32(2,
0.5f, &out, NULL)` writes `-0.125f` and returns status 0.

The `_ratio` forms take `rm_ratio { int64_t num; int64_t den; }` for each real
input. For example, `rm_orthopoly_legendre_p_ratio(2, (rm_ratio){1, 2}, &out,
NULL)` writes `-0.125` and returns 0. The shared list currently marks all C
ratio results as rounded: outputs are `double`, rounded by the plain routine.
There are no exact-result C forms in the current list. An exact-result form
would return `rm_ratio` and report an error if its numerator or denominator
does not fit in `int64_t`.

The `_i64` forms take `int64_t` for each real input. For example,
`rm_orthopoly_legendre_p_i64(2, 1, &out, NULL)` writes `1.0` and returns 0.
C converts `int64_t` to `double` silently, including values above 2^53.
These forms reject integers that `double` cannot represent exactly, including
2^53 + 1. An `int32_t` passes to `_i64` without loss.

A zero denominator is an error. Integral ratios receive the same exact-input
check as integers. Ratios with non-integral values round once to `double`.
Outputs remain unchanged on scalar input errors. Values beyond the `float`
range are not valid finite `_f32` inputs; the existing finite-input checks apply.
No form allocates storage in the library.

The [generated exceptions table](../docs/c-number-forms.md) names functions
without a listed form and gives the reason. Array and structured inputs retain
only forms supported by their existing binding without library allocation.
