/* C99 harness for the measured _u and _f32_u calls; argv[1] is tests/data/uncertain_reference.tsv.
 * The precision-generic scenarios live in measured_body.h and are included once per precision. */
#include "ricemath_orthopoly_measured.h"
#include <math.h>
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>

static int failures;
static void check(int ok, int line) {
    if (ok == 0) {
        failures++;
        fprintf(stderr, "FAIL line %d\n", line);
    }
}
#define CHECK(c) check((c) ? 1 : 0, __LINE__)

static int close_to(double got, double want) {
    return fabs(got - want) <= 1e-9 * fmax(fabs(want), 1.0);
}
static uint64_t bits_d(double x) {
    uint64_t b = 0;
    memcpy(&b, &x, sizeof b);
    return b;
}
static uint64_t bits_s(float x) {
    uint32_t b = 0;
    memcpy(&b, &x, sizeof b);
    return b;
}
static int parse_list(char *s, double *o) {
    int k = 0;
    const char *t = strtok(s, ",");
    while (t != NULL && k < 3) {
        o[k] = strtod(t, NULL);
        k++;
        t = strtok(NULL, ",");
    }
    return k;
}
static size_t order_of(const char *s) {
    return (size_t)strtol(s, NULL, 10);
}
static int split_tabs(char *line, char **fld) {
    int k = 0;
    char *p = line;
    while (k < 5 && p != NULL) {
        fld[k] = p;
        k++;
        p = strchr(p, '\t');
        if (p != NULL) {
            *p = '\0';
            p++;
        }
    }
    return k;
}

#define T double
#define M rm_measured
#define MO rm_measured_out
#define PO rm_measured_pair_out
#define SFX
#define P(x) x##_d
#define BITS bits_d
#define EPS 1e-8
#define HERMITE_U rm_orthopoly_hermite_h_u
#define HERMITE_DER_U rm_orthopoly_hermite_h_with_derivative_u
#define GEN_LAG_U rm_orthopoly_gen_laguerre_l_u
#define JACOBI_U rm_orthopoly_jacobi_p_u
#include "measured_body.h"
#undef T
#undef M
#undef MO
#undef PO
#undef SFX
#undef P
#undef BITS
#undef EPS
#undef HERMITE_U
#undef HERMITE_DER_U
#undef GEN_LAG_U
#undef JACOBI_U

#define T float
#define M rm_measured_f32
#define MO rm_measured_out_f32
#define PO rm_measured_pair_out_f32
#define SFX _f32
#define P(x) x##_s
#define BITS bits_s
#define EPS 1e-3
#define HERMITE_U rm_orthopoly_hermite_h_f32_u
#define HERMITE_DER_U rm_orthopoly_hermite_h_with_derivative_f32_u
#define GEN_LAG_U rm_orthopoly_gen_laguerre_l_f32_u
#define JACOBI_U rm_orthopoly_jacobi_p_f32_u
#include "measured_body.h"

int main(int argc, char **argv) {
    if (argc < 2) {
        return 2;
    }
    CHECK(replay_d(argv[1]) > 500);
    CHECK(replay_s(argv[1]) > 500);
    warnings_d();
    warnings_s();
    partial_and_failures_d();
    partial_and_failures_s();
    threads_d();
    threads_s();
    if (failures != 0) {
        fprintf(stderr, "%d failures\n", failures);
        return 1;
    }
    puts("measured ok");
    return 0;
}
