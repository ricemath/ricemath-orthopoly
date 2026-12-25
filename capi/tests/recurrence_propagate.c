/* C99 harness for the recurrence_coefficients uncertainty forms; argv[1] is tests/data/recurrence_uncertain_reference.tsv. */
#include "ricemath_orthopoly_measured.h"
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static int failures;
#define CHECK(c) do { if (!(c)) { failures++; fprintf(stderr, "line %d: %s\n", __LINE__, #c); } } while (0)

static int close_to(double got, double want) { return fabs(got - want) <= 1e-12 * fmax(fabs(want), 1.0); }

static int family_code(const char *s) {
    if (!strcmp(s, "legendre")) return RM_ORTHOPOLY_FAMILY_LEGENDRE;
    if (!strcmp(s, "hermite_h")) return RM_ORTHOPOLY_FAMILY_HERMITE_H;
    if (!strcmp(s, "laguerre")) return RM_ORTHOPOLY_FAMILY_LAGUERRE;
    if (!strcmp(s, "gegenbauer")) return RM_ORTHOPOLY_FAMILY_GEGENBAUER;
    return RM_ORTHOPOLY_FAMILY_JACOBI;
}

static void replay(const char *path) {
    char line[512];
    int rows = 0;
    FILE *f = fopen(path, "r");
    if (!f) { failures++; return; }
    while (fgets(line, sizeof line, f)) {
        char fam[32], out[16];
        unsigned long k;
        double a, b, val, ga, gb;
        double v[2], u[2] = {0.01, 0.01}, ov[2], os[2], g[4];
        uint32_t note[2];
        rm_orthopoly_error d;
        double pa, pb;
        int i;
        if (line[0] == '#' || line[0] == '\n') continue;
        if (sscanf(line, "%31s %lu %lf %lf %15s %lf %lf %lf", fam, &k, &a, &b, out, &val, &ga, &gb) != 8) { failures++; continue; }
        if (strcmp(out, "alpha") != 0) continue; /* one call gives both outputs; beta is read from the next row */
        v[0] = a; v[1] = b;
        CHECK(rm_orthopoly_recurrence_coefficients_propagate(family_code(fam), k, v, u, NULL, ov, os, note, g, &d) == 0);
        CHECK(rm_orthopoly_recurrence_coefficients(family_code(fam), a, b, k, &pa, &pb, &d) == 0);
        CHECK(ov[0] == pa && ov[1] == pb);
        CHECK(close_to(g[0], ga) && close_to(g[1], gb));
        if (!fgets(line, sizeof line, f) || sscanf(line, "%31s %lu %lf %lf %15s %lf %lf %lf", fam, &k, &a, &b, out, &val, &ga, &gb) != 8) { failures++; break; }
        CHECK(close_to(g[2], ga) && close_to(g[3], gb));
        for (i = 0; i < 2; i++) CHECK(os[i] >= 0.0);
        rows++;
    }
    fclose(f);
    CHECK(rows > 20);
}

static void measured_and_errors(void) {
    rm_measured a = {0.25, 0.01}, b = {0.25, 0.02};
    rm_measured_pair_out out;
    rm_measured_pair_out_f32 out32;
    rm_measured_f32 a32 = {0.25f, 0.01f}, b32 = {0.25f, 0.02f};
    rm_orthopoly_error d;
    double v[2] = {0.25, 0.25}, u[2] = {0.01, 0.02}, ov[2] = {-7, -7}, os[2] = {-7, -7}, g[4];
    uint32_t note[2];
    CHECK(rm_orthopoly_recurrence_coefficients_u(RM_ORTHOPOLY_FAMILY_JACOBI, 1, a, b, &out, &d) == 0);
    CHECK(out.value.value == 0.0 && out.value.std_dev > 0.0); /* the seam alpha = beta keeps its slope */
    CHECK(rm_orthopoly_recurrence_coefficients_f32_u(RM_ORTHOPOLY_FAMILY_JACOBI, 1, a32, b32, &out32, &d) == 0);
    CHECK(out32.value.std_dev > 0.0f);
    CHECK(rm_orthopoly_recurrence_coefficients_propagate(99, 1, v, u, NULL, ov, os, note, g, &d) == RM_ORTHOPOLY_UNKNOWN_FAMILY);
    CHECK(ov[0] == -7 && os[0] == -7);
    v[0] = -0.995;
    CHECK(rm_orthopoly_recurrence_coefficients_propagate(RM_ORTHOPOLY_FAMILY_LAGUERRE, 2, v, u, NULL, ov, os, note, g, &d) == 0);
    CHECK((note[1] & 0xff) == RM_ORTHOPOLY_NOTE_NEAR_LIMIT);
    u[0] = -1.0;
    CHECK(rm_orthopoly_recurrence_coefficients_propagate(RM_ORTHOPOLY_FAMILY_LAGUERRE, 2, v, u, NULL, ov, os, note, g, &d) == RM_ORTHOPOLY_BAD_STD_DEV);
}

int main(int argc, char **argv) {
    if (argc > 1) replay(argv[1]);
    measured_and_errors();
    if (failures) { fprintf(stderr, "%d failures\n", failures); return 1; }
    puts("recurrence_propagate ok");
    return 0;
}
