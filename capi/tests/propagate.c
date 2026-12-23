/* C99 harness for the _propagate exports; argv[1] is tests/data/uncertain_reference.tsv. */
#include "ricemath_orthopoly_uncertain.h"
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef int32_t (*pfn)(size_t, const double *, const double *, const double *, double *, double *, uint32_t *, double *, rm_orthopoly_error *);
typedef void (*vf)(void);
typedef int32_t (*p1)(size_t, double, double *, rm_orthopoly_error *);
typedef int32_t (*p2)(size_t, double, double, double *, rm_orthopoly_error *);
typedef int32_t (*p3)(size_t, double, double, double, double *, rm_orthopoly_error *);

static int failures;
#define CHECK(c) do { if (!(c)) { failures++; fprintf(stderr, "FAIL line %d: %s\n", __LINE__, #c); } } while (0)

static const struct { const char *name; int nin; pfn der; pfn val; vf plain; } T[] = {
    {"chebyshev_t", 1, rm_orthopoly_chebyshev_t_with_derivative_propagate, rm_orthopoly_chebyshev_t_propagate, (vf)rm_orthopoly_chebyshev_t},
    {"chebyshev_u", 1, rm_orthopoly_chebyshev_u_with_derivative_propagate, rm_orthopoly_chebyshev_u_propagate, (vf)rm_orthopoly_chebyshev_u},
    {"legendre_p", 1, rm_orthopoly_legendre_p_with_derivative_propagate, rm_orthopoly_legendre_p_propagate, (vf)rm_orthopoly_legendre_p},
    {"hermite_h", 1, rm_orthopoly_hermite_h_with_derivative_propagate, rm_orthopoly_hermite_h_propagate, (vf)rm_orthopoly_hermite_h},
    {"hermite_he", 1, rm_orthopoly_hermite_he_with_derivative_propagate, rm_orthopoly_hermite_he_propagate, (vf)rm_orthopoly_hermite_he},
    {"laguerre_l", 1, rm_orthopoly_laguerre_l_with_derivative_propagate, rm_orthopoly_laguerre_l_propagate, (vf)rm_orthopoly_laguerre_l},
    {"gegenbauer_c", 2, rm_orthopoly_gegenbauer_c_with_derivative_propagate, rm_orthopoly_gegenbauer_c_propagate, (vf)rm_orthopoly_gegenbauer_c},
    {"gen_laguerre_l", 2, rm_orthopoly_gen_laguerre_l_with_derivative_propagate, rm_orthopoly_gen_laguerre_l_propagate, (vf)rm_orthopoly_gen_laguerre_l},
    {"jacobi_p", 3, rm_orthopoly_jacobi_p_with_derivative_propagate, rm_orthopoly_jacobi_p_propagate, (vf)rm_orthopoly_jacobi_p},
};

static int plain(int i, size_t n, const double *v, double *out) {
    rm_orthopoly_error d;
    if (T[i].nin == 1) return ((p1)T[i].plain)(n, v[0], out, &d);
    if (T[i].nin == 2) return ((p2)T[i].plain)(n, v[0], v[1], out, &d);
    return ((p3)T[i].plain)(n, v[0], v[1], v[2], out, &d);
}

static int close_to(double got, double want) {
    return fabs(got - want) <= 1e-9 * fmax(fabs(want), 1.0);
}

static int parse_list(char *s, double *o) {
    int k = 0;
    for (char *t = strtok(s, ","); t; t = strtok(NULL, ",")) o[k++] = strtod(t, NULL);
    return k;
}

static void replay(const char *path) {
    FILE *f = fopen(path, "r");
    char line[1024];
    long rows = 0;
    if (!f) { failures++; fprintf(stderr, "cannot open %s\n", path); return; }
    while (fgets(line, sizeof line, f)) {
        char *fld[5];
        char *p = line;
        double in[3] = {0.0, 0.0, 0.0}, want[3] = {0.0, 0.0, 0.0}, u[3], g[6], ov[2], os[2], vv;
        uint32_t note[2];
        rm_orthopoly_error d;
        int i, k, isder, nin = 0;
        double var = 0.0;
        if (line[0] == '#') continue;
        line[strcspn(line, "\r\n")] = 0;
        for (k = 0; k < 5; k++) { fld[k] = p; p = strchr(p, '\t'); if (!p) break; *p++ = 0; }
        if (k < 4) continue;
        for (i = 0; i < 9 && strcmp(T[i].name, fld[0]); i++) {}
        if (i == 9) { failures++; continue; }
        isder = strcmp(fld[1], "deriv") == 0;
        nin = parse_list(fld[3], in);
        parse_list(fld[4], want);
        CHECK(nin == T[i].nin);
        for (k = 0; k < nin; k++) u[k] = 1e-3 * (k + 1);
        memset(g, 0, sizeof g);
        CHECK(T[i].der((size_t)atol(fld[2]), in, u, NULL, ov, os, note, g, &d) == 0);
        for (k = 0; k < nin; k++) {
            CHECK(close_to(g[(isder ? nin : 0) + k], want[k]));
            var += want[k] * want[k] * u[k] * u[k];
        }
        CHECK(fabs(os[isder] - sqrt(var)) <= 1e-8 * fmax(sqrt(var), 1e-3));
        if (!isder && plain(i, (size_t)atol(fld[2]), in, &vv) == 0)
            CHECK(memcmp(&vv, &ov[0], sizeof vv) == 0);
        if (!isder) {
            double o1, s1, g1[3];
            uint32_t n1;
            CHECK(T[i].val((size_t)atol(fld[2]), in, u, NULL, &o1, &s1, &n1, g1, &d) == 0);
            CHECK(memcmp(&o1, &ov[0], sizeof o1) == 0);
            for (k = 0; k < nin; k++) CHECK(close_to(g1[k], want[k]));
        }
        rows++;
    }
    fclose(f);
    CHECK(rows > 500);
}

static void correlation_and_exact(void) {
    double v[3] = {0.5, 0.25, 0.3}, u[3] = {1e-3, 2e-3, 1e-3};
    double r[9] = {1, 0.5, 0, 0.5, 1, 0, 0, 0, 1}, id[9] = {1, 0, 0, 0, 1, 0, 0, 0, 1};
    double ov, os, os2, os3, g[3], z[3] = {0, 0, 0}, ux[3] = {0, 2e-3, 0};
    uint32_t note;
    rm_orthopoly_error d;
    double var;
    CHECK(rm_orthopoly_jacobi_p_propagate(4, v, u, r, &ov, &os, &note, g, &d) == 0);
    var = g[0] * g[0] * u[0] * u[0] + g[1] * g[1] * u[1] * u[1] + g[2] * g[2] * u[2] * u[2] + 2 * 0.5 * g[0] * g[1] * u[0] * u[1];
    CHECK(fabs(os - sqrt(var)) <= 1e-12 * fabs(os));
    CHECK(rm_orthopoly_jacobi_p_propagate(4, v, u, NULL, &ov, &os2, &note, NULL, &d) == 0);
    CHECK(rm_orthopoly_jacobi_p_propagate(4, v, u, id, &ov, &os3, &note, NULL, &d) == 0);
    CHECK(os2 == os3);
    CHECK(os2 != os);
    CHECK(rm_orthopoly_jacobi_p_propagate(4, v, ux, NULL, &ov, &os, &note, g, &d) == 0);
    CHECK(fabs(os - fabs(g[1]) * 2e-3) <= 1e-12 * os);
    CHECK(g[0] != 0.0 && g[2] != 0.0);
    CHECK(rm_orthopoly_jacobi_p_propagate(4, v, z, NULL, &ov, &os, &note, g, &d) == 0);
    CHECK(os == 0.0 && g[0] != 0.0 && note == 0);
}

static void limits(void) {
    double v[2] = {-0.995, 0.3}, u[2] = {1e-3, 1e-3}, ov, os, g[2];
    double l[2] = {0.001, 0.3};
    uint32_t note;
    rm_orthopoly_error d;
    u[0] = 3e-3;
    CHECK(rm_orthopoly_gen_laguerre_l_propagate(3, v, u, NULL, &ov, &os, &note, g, &d) == 0);
    CHECK(note == (RM_ORTHOPOLY_NOTE_NEAR_LIMIT | (1u << 8)));
    CHECK(strstr(rm_orthopoly_note_text(note), "near_limit") != NULL);
    u[0] = 1e-3;
    CHECK(rm_orthopoly_gegenbauer_c_propagate(3, l, u, NULL, &ov, &os, &note, g, &d) == 0);
    CHECK(note == (RM_ORTHOPOLY_NOTE_NEAR_LIMIT | (1u << 8)));
    CHECK(os > 0.0 && isfinite(g[0]) && isfinite(g[1]));
    l[0] = 1.0;
    CHECK(rm_orthopoly_gegenbauer_c_propagate(3, l, u, NULL, &ov, &os, &note, g, &d) == 0 && note == 0);
}

static void availability(void) {
    double v[1] = {1e300}, u[1] = {1.0}, ov[2] = {-7, -7}, os[2] = {-7, -7}, g[2] = {-7, -7};
    uint32_t note[2] = {77, 77};
    rm_orthopoly_error d;
    CHECK(rm_orthopoly_hermite_h_with_derivative_propagate(100, v, u, NULL, ov, os, note, g, &d) == RM_ORTHOPOLY_UNAVAILABLE);
    CHECK(d.status == RM_ORTHOPOLY_UNAVAILABLE);
    CHECK(ov[0] == -7 && os[1] == -7 && note[0] == 77 && g[0] == -7);
}

static void errors(void) {
    double v[3] = {0.5, 0.25, 0.3}, u[3] = {1e-3, 1e-3, 1e-3}, ov = -7, os = -7, g[3] = {-7, -7, -7}, bad[3] = {-1.0, INFINITY, NAN};
    uint32_t note = 77;
    rm_orthopoly_error d;
    int k;
    for (k = 0; k < 3; k++) {
        double ub[3];
        ub[0] = 1e-3; ub[1] = bad[k]; ub[2] = 1e-3;
        CHECK(rm_orthopoly_jacobi_p_propagate(2, v, ub, NULL, &ov, &os, &note, g, &d) == RM_ORTHOPOLY_BAD_STD_DEV);
        CHECK(strcmp(d.name, "std_dev") == 0 && d.status == RM_ORTHOPOLY_BAD_STD_DEV);
    }
    CHECK(rm_orthopoly_jacobi_p_propagate(2, NULL, u, NULL, &ov, &os, &note, g, &d) == RM_ORTHOPOLY_NULL_POINTER);
    CHECK(rm_orthopoly_jacobi_p_propagate(2, v, NULL, NULL, &ov, &os, &note, g, &d) == RM_ORTHOPOLY_NULL_POINTER);
    CHECK(rm_orthopoly_jacobi_p_propagate(2, v, u, NULL, NULL, &os, &note, g, &d) == RM_ORTHOPOLY_NULL_POINTER);
    CHECK(rm_orthopoly_jacobi_p_propagate(2, v, u, NULL, &ov, &os, NULL, g, &d) == RM_ORTHOPOLY_NULL_POINTER);
    v[0] = -1.0;
    CHECK(rm_orthopoly_jacobi_p_propagate(2, v, u, NULL, &ov, &os, &note, g, &d) == RM_ORTHOPOLY_INVALID_INPUT);
    v[0] = 0.5;
    CHECK(rm_orthopoly_jacobi_p_propagate((size_t)-1, v, u, NULL, &ov, &os, &note, g, &d) == RM_ORTHOPOLY_ORDER_TOO_LARGE);
    {
        double badr[9] = {1, 2, 0, 2, 1, 0, 0, 0, 1};
        CHECK(rm_orthopoly_jacobi_p_propagate(2, v, u, badr, &ov, &os, &note, g, &d) == RM_ORTHOPOLY_BAD_CORRELATION);
    }
    CHECK(ov == -7 && os == -7 && note == 77 && g[0] == -7 && g[2] == -7);
    CHECK(strlen(rm_orthopoly_note_text(0)) > 0);
}

int main(int argc, char **argv) {
    if (argc < 2) return 2;
    replay(argv[1]);
    correlation_and_exact();
    limits();
    availability();
    errors();
    if (failures) { fprintf(stderr, "%d failures\n", failures); return 1; }
    puts("propagate ok");
    return 0;
}
