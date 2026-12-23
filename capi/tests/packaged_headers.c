/* Compile-only check of the packaged headers, for C99 and for C++. */
#include "ricemath_orthopoly.h"
#include "ricemath_orthopoly_uncertain.h"
#include "ricemath_orthopoly_measured.h"

int rm_packaged_headers_check(void) {
    rm_measured x;
    x.value = 0.5;
    x.std_dev = 0.01;
    return (int)sizeof(rm_measured_out) + (int)x.value + RM_ORTHOPOLY_NOTE_NEAR_LIMIT;
}
