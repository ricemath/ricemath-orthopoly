/* C99 harness for the recurrence_coefficients uncertainty forms; argv[1] is tests/data/recurrence_uncertain_reference.tsv. */
#include "ricemath_orthopoly_measured.h"
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static int failures;
static void check(int ok, int line) {
    if (ok == 0) {
        failures++;
        fprintf(stderr, "FAIL line %d\n", line);
    }
}
#define CHECK(c) check((c) ? 1 : 0, __LINE__)

static int close_to(double got, double want) {
    return fabs(got - want) <= 1e-12 * fmax(fabs(want), 1.0);
}

static int family_code(const char *s) {
    if (strcmp(s, "legendre") == 0) {
        return RM_ORTHOPOLY_FAMILY_LEGENDRE;
    }
    if (strcmp(s, "hermite_h") == 0) {
        return RM_ORTHOPOLY_FAMILY_HERMITE_H;
    }
    if (strcmp(s, "laguerre") == 0) {
        return RM_ORTHOPOLY_FAMILY_LAGUERRE;
    }
    if (strcmp(s, "gegenbauer") == 0) {
        return RM_ORTHOPOLY_FAMILY_GEGENBAUER;
    }
    return RM_ORTHOPOLY_FAMILY_JACOBI;
}

struct row {
    int family;
    size_t k;
    double a;
    double b;
    double grad[2];
};

/* Splits a tab line in place; returns the number of fields found (at most 8). */
static int split_tabs(char *line, char **fld) {
    int n = 0;
    char *p = line;
    while (n < 8 && p != NULL) {
        fld[n] = p;
        n++;
        p = strchr(p, '\t');
        if (p != NULL) {
            *p = '\0';
            p++;
        }
    }
    return n;
}

static int parse_row(char *line, struct row *r) {
    char *f[8];
    if (split_tabs(line, f) != 8) {
        return 0;
    }
    r->family = family_code(f[0]);
    r->k = (size_t)strtol(f[1], NULL, 10);
    r->a = strtod(f[2], NULL);
    r->b = strtod(f[3], NULL);
    r->grad[0] = strtod(f[6], NULL);
    r->grad[1] = strtod(f[7], NULL);
    return 1;
}

static void replay_pair(const struct row *ra, const struct row *rb) {
    const double v[2] = {ra->a, ra->b};
    const double u[2] = {0.01, 0.01};
    double ov[2] = {0.0, 0.0};
    double os[2] = {0.0, 0.0};
    double g[4] = {0.0, 0.0, 0.0, 0.0};
    double pa = 0.0;
    double pb = 0.0;
    uint32_t note[2] = {0, 0};
    rm_orthopoly_error d;
    CHECK(rm_orthopoly_recurrence_coefficients_propagate(ra->family, ra->k, v, u, NULL, ov, os, note, g, &d) == 0);
    CHECK(rm_orthopoly_recurrence_coefficients(ra->family, ra->a, ra->b, ra->k, &pa, &pb, &d) == 0);
    CHECK(ov[0] == pa && ov[1] == pb);
    CHECK(close_to(g[0], ra->grad[0]) && close_to(g[1], ra->grad[1]));
    CHECK(close_to(g[2], rb->grad[0]) && close_to(g[3], rb->grad[1]));
}

static void replay(const char *path) {
    char l1[512];
    char l2[512];
    int rows = 0;
    FILE *f = fopen(path, "r");
    if (f == NULL) {
        CHECK(0);
        return;
    }
    while (fgets(l1, (int)sizeof l1, f) != NULL) {
        struct row ra = {0, 0, 0.0, 0.0, {0.0, 0.0}};
        struct row rb = {0, 0, 0.0, 0.0, {0.0, 0.0}};
        if (l1[0] == '#' || l1[0] == '\n') {
            continue;
        }
        if (fgets(l2, (int)sizeof l2, f) == NULL) {
            CHECK(0);
            break;
        }
        CHECK(parse_row(l1, &ra) == 1 && parse_row(l2, &rb) == 1);
        replay_pair(&ra, &rb);
        rows++;
    }
    (void)fclose(f);
    CHECK(rows > 20);
}

static void measured_seam(void) {
    rm_measured a = {0.25, 0.01};
    rm_measured b = {0.25, 0.02};
    rm_measured_f32 a32 = {0.25f, 0.01f};
    rm_measured_f32 b32 = {0.25f, 0.02f};
    rm_measured_pair_out out;
    rm_measured_pair_out_f32 out32;
    rm_orthopoly_error d;
    CHECK(rm_orthopoly_recurrence_coefficients_u(RM_ORTHOPOLY_FAMILY_JACOBI, 1, a, b, &out, &d) == 0);
    CHECK(out.value.value == 0.0 && out.value.std_dev > 0.0); /* the seam alpha = beta keeps its slope */
    CHECK(rm_orthopoly_recurrence_coefficients_f32_u(RM_ORTHOPOLY_FAMILY_JACOBI, 1, a32, b32, &out32, &d) == 0);
    CHECK(out32.value.std_dev > 0.0f);
}

static void errors_and_notes(void) {
    double v[2] = {0.25, 0.25};
    double u[2] = {0.01, 0.02};
    double ov[2] = {-7.0, -7.0};
    double os[2] = {-7.0, -7.0};
    double g[4] = {0.0, 0.0, 0.0, 0.0};
    uint32_t note[2] = {0, 0};
    rm_orthopoly_error d;
    CHECK(rm_orthopoly_recurrence_coefficients_propagate(99, 1, v, u, NULL, ov, os, note, g, &d) == RM_ORTHOPOLY_UNKNOWN_FAMILY);
    CHECK(ov[0] == -7.0 && os[0] == -7.0);
    v[0] = -0.995;
    CHECK(rm_orthopoly_recurrence_coefficients_propagate(RM_ORTHOPOLY_FAMILY_LAGUERRE, 2, v, u, NULL, ov, os, note, g, &d) == 0);
    CHECK((note[1] & 0xffU) == RM_ORTHOPOLY_NOTE_NEAR_LIMIT);
    u[0] = -1.0;
    CHECK(rm_orthopoly_recurrence_coefficients_propagate(RM_ORTHOPOLY_FAMILY_LAGUERRE, 2, v, u, NULL, ov, os, note, g, &d) == RM_ORTHOPOLY_BAD_STD_DEV);
}

int main(int argc, char **argv) {
    if (argc > 1) {
        replay(argv[1]);
    }
    measured_seam();
    errors_and_notes();
    if (failures != 0) {
        fprintf(stderr, "%d failures\n", failures);
        return 1;
    }
    puts("recurrence_propagate ok");
    return 0;
}
