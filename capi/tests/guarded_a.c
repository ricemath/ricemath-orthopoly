/* Includes the uncertainty header twice and the plain header; the layouts are frozen. */
#include <stddef.h>
#include "ricemath_orthopoly.h"
#define SECOND_INCLUDE "ricemath_orthopoly_uncertain.h"
#include "ricemath_orthopoly_uncertain.h"
#include SECOND_INCLUDE /* NOLINT(readability-duplicate-include) */
typedef char sz1[sizeof(rm_measured) == 16 ? 1 : -1];
typedef char sz2[sizeof(rm_measured_out) == 24 ? 1 : -1];
typedef char sz3[sizeof(rm_measured_f32) == 8 ? 1 : -1];
typedef char sz4[sizeof(rm_measured_out_f32) == 16 ? 1 : -1];
typedef char of1[offsetof(rm_measured_out, note) == 16 ? 1 : -1];
int main(void) { return 0; }
