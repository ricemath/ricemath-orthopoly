/* C99 harness for the _propagate exports; argv[1] is tests/data/uncertain_reference.tsv. */
#include "ricemath_orthopoly_uncertain.h"
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>

typedef int32_t (*pfn)(size_t, const double *, const double *, const double *, double *, double *, uint32_t *, double *, rm_orthopoly_error *);
typedef void (*vf)(void);
typedef int32_t (*p1)(size_t, double, double *, rm_orthopoly_error *);
typedef int32_t (*p2)(size_t, double, double, double *, rm_orthopoly_error *);
typedef int32_t (*p3)(size_t, double, double, double, double *, rm_orthopoly_error *);

static int failures;
static void check(int ok, int line) {
    if (ok == 0) {
        failures++;
        fprintf(stderr, "FAIL line %d\n", line);
    }
}
#define CHECK(c) check((c) ? 1 : 0, __LINE__)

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
    if (T[i].nin == 1) {
        return ((p1)T[i].plain)(n, v[0], out, &d);
    }
    if (T[i].nin == 2) {
        return ((p2)T[i].plain)(n, v[0], v[1], out, &d);
    }
    return ((p3)T[i].plain)(n, v[0], v[1], v[2], out, &d);
}

static int close_to(double got, double want) {
    return fabs(got - want) <= 1e-9 * fmax(fabs(want), 1.0);
}

static uint64_t bits(double x) {
    uint64_t b = 0;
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

static int find_fn(const char *name) {
    int i = 0;
    while (i < 9 && strcmp(T[i].name, name) != 0) {
        i++;
    }
    return i;
}

/* Splits a tab line in place; returns the number of fields found (at most 5). */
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

static void replay_value_only(int i, const char *ord, const double *in, const double *u, const double *want, const double *ov) {
    double o1 = 0.0;
    double s1 = 0.0;
    double g1[3] = {0.0, 0.0, 0.0};
    uint32_t n1 = 0;
    double vv = 0.0;
    rm_orthopoly_error d;
    int k;
    if (plain(i, order_of(ord), in, &vv) == 0) {
        CHECK(bits(vv) == bits(ov[0]));
    }
    CHECK(T[i].val(order_of(ord), in, u, NULL, &o1, &s1, &n1, g1, &d) == 0);
    CHECK(bits(o1) == bits(ov[0]));
    for (k = 0; k < T[i].nin; k++) {
        CHECK(close_to(g1[k], want[k]));
    }
}

static void replay_row(char **fld) {
    double in[3] = {0.0, 0.0, 0.0};
    double want[3] = {0.0, 0.0, 0.0};
    double u[3] = {0.0, 0.0, 0.0};
    double g[6] = {0.0, 0.0, 0.0, 0.0, 0.0, 0.0};
    double ov[2] = {0.0, 0.0};
    double os[2] = {0.0, 0.0};
    double var = 0.0;
    uint32_t note[2] = {0, 0};
    rm_orthopoly_error d;
    int i;
    int isder = strcmp(fld[1], "deriv") == 0;
    int nin;
    int k;
    /* recurrence_* rows replay in Rust only: the C header has no recurrence_coefficients export. */
    if (strncmp(fld[0], "recurrence_", 11) == 0) {
        return;
    }
    i = find_fn(fld[0]);
    if (i == 9) {
        failures++;
        return;
    }
    nin = parse_list(fld[3], in);
    parse_list(fld[4], want);
    CHECK(nin == T[i].nin);
    for (k = 0; k < nin; k++) {
        u[k] = 1e-3 * (k + 1);
    }
    CHECK(T[i].der(order_of(fld[2]), in, u, NULL, ov, os, note, g, &d) == 0);
    for (k = 0; k < nin; k++) {
        CHECK(close_to(g[(isder != 0 ? nin : 0) + k], want[k]));
        var += want[k] * want[k] * u[k] * u[k];
    }
    CHECK(fabs(os[isder] - sqrt(var)) <= 1e-8 * fmax(sqrt(var), 1e-3));
    if (isder == 0) {
        replay_value_only(i, fld[2], in, u, want, ov);
    }
}

static void replay(const char *path) {
    FILE *f = fopen(path, "r");
    char line[1024];
    char *fld[5] = {NULL, NULL, NULL, NULL, NULL};
    long rows = 0;
    if (f == NULL) {
        failures++;
        fprintf(stderr, "cannot open %s\n", path);
        return;
    }
    while (fgets(line, sizeof line, f) != NULL) {
        char *nl = strpbrk(line, "\r\n");
        if (nl != NULL) {
            *nl = '\0';
        }
        if (line[0] != '#' && split_tabs(line, fld) >= 5) {
            replay_row(fld);
            rows++;
        }
    }
    fclose(f);
    CHECK(rows > 500);
}

static void correlation_and_exact(void) {
    const double v[3] = {0.5, 0.25, 0.3};
    const double u[3] = {1e-3, 2e-3, 1e-3};
    const double r[9] = {1, 0.5, 0, 0.5, 1, 0, 0, 0, 1};
    const double id[9] = {1, 0, 0, 0, 1, 0, 0, 0, 1};
    const double z[3] = {0, 0, 0};
    const double ux[3] = {0, 2e-3, 0};
    double g[3] = {0, 0, 0};
    double ov = 0;
    double os = 0;
    double os2 = 0;
    double os3 = 0;
    double var;
    uint32_t note = 0;
    rm_orthopoly_error d;
    CHECK(rm_orthopoly_jacobi_p_propagate(4, v, u, r, &ov, &os, &note, g, &d) == 0);
    var = g[0] * g[0] * u[0] * u[0] + g[1] * g[1] * u[1] * u[1] + g[2] * g[2] * u[2] * u[2] + 2 * 0.5 * g[0] * g[1] * u[0] * u[1];
    CHECK(fabs(os - sqrt(var)) <= 1e-12 * fabs(os));
    CHECK(rm_orthopoly_jacobi_p_propagate(4, v, u, NULL, &ov, &os2, &note, NULL, &d) == 0);
    CHECK(rm_orthopoly_jacobi_p_propagate(4, v, u, id, &ov, &os3, &note, NULL, &d) == 0);
    CHECK(bits(os2) == bits(os3));
    CHECK(bits(os2) != bits(os));
    CHECK(rm_orthopoly_jacobi_p_propagate(4, v, ux, NULL, &ov, &os, &note, g, &d) == 0);
    CHECK(fabs(os - fabs(g[1]) * 2e-3) <= 1e-12 * os);
    CHECK(fabs(g[0]) > 0.0 && fabs(g[2]) > 0.0);
    CHECK(rm_orthopoly_jacobi_p_propagate(4, v, z, NULL, &ov, &os, &note, g, &d) == 0);
    CHECK(fabs(os) == 0.0 && fabs(g[0]) > 0.0 && note == 0);
}

static void limits(void) {
    const double v[2] = {-0.995, 0.3};
    double u[2] = {3e-3, 1e-3};
    double l[2] = {0.001, 0.3};
    double g[2] = {0, 0};
    double ov = 0;
    double os = 0;
    uint32_t note = 0;
    rm_orthopoly_error d;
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
    const double v[1] = {1e300};
    const double u[1] = {1.0};
    double ov[2] = {-7, -7};
    double os[2] = {-7, -7};
    double g[2] = {-7, -7};
    uint32_t note[2] = {77, 77};
    rm_orthopoly_error d;
    CHECK(rm_orthopoly_hermite_h_with_derivative_propagate(100, v, u, NULL, ov, os, note, g, &d) == RM_ORTHOPOLY_UNAVAILABLE);
    CHECK(d.status == RM_ORTHOPOLY_UNAVAILABLE);
    CHECK(fabs(ov[0] + 7) == 0.0 && fabs(os[1] + 7) == 0.0 && note[0] == 77 && fabs(g[0] + 7) == 0.0);
}

static void bad_std_devs(void) {
    const double v[3] = {0.5, 0.25, 0.3};
    const double bad[3] = {-1.0, INFINITY, NAN};
    double ov = -7;
    double os = -7;
    double g[3] = {-7, -7, -7};
    uint32_t note = 77;
    rm_orthopoly_error d;
    int k;
    for (k = 0; k < 3; k++) {
        double ub[3] = {1e-3, 1e-3, 1e-3};
        ub[1] = bad[k];
        CHECK(rm_orthopoly_jacobi_p_propagate(2, v, ub, NULL, &ov, &os, &note, g, &d) == RM_ORTHOPOLY_BAD_STD_DEV);
        CHECK(strcmp(d.name, "std_dev") == 0 && d.status == RM_ORTHOPOLY_BAD_STD_DEV);
    }
    CHECK(fabs(ov + 7) == 0.0 && fabs(os + 7) == 0.0 && note == 77 && fabs(g[0] + 7) == 0.0);
}

static void errors(void) {
    double v[3] = {0.5, 0.25, 0.3};
    const double u[3] = {1e-3, 1e-3, 1e-3};
    const double badr[9] = {1, 2, 0, 2, 1, 0, 0, 0, 1};
    double ov = -7;
    double os = -7;
    double g[3] = {-7, -7, -7};
    uint32_t note = 77;
    rm_orthopoly_error d;
    bad_std_devs();
    CHECK(rm_orthopoly_jacobi_p_propagate(2, NULL, u, NULL, &ov, &os, &note, g, &d) == RM_ORTHOPOLY_NULL_POINTER);
    CHECK(rm_orthopoly_jacobi_p_propagate(2, v, NULL, NULL, &ov, &os, &note, g, &d) == RM_ORTHOPOLY_NULL_POINTER);
    CHECK(rm_orthopoly_jacobi_p_propagate(2, v, u, NULL, NULL, &os, &note, g, &d) == RM_ORTHOPOLY_NULL_POINTER);
    CHECK(rm_orthopoly_jacobi_p_propagate(2, v, u, NULL, &ov, &os, NULL, g, &d) == RM_ORTHOPOLY_NULL_POINTER);
    v[0] = -1.0;
    CHECK(rm_orthopoly_jacobi_p_propagate(2, v, u, NULL, &ov, &os, &note, g, &d) == RM_ORTHOPOLY_INVALID_INPUT);
    v[0] = 0.5;
    CHECK(rm_orthopoly_jacobi_p_propagate((size_t)-1, v, u, NULL, &ov, &os, &note, g, &d) == RM_ORTHOPOLY_ORDER_TOO_LARGE);
    CHECK(rm_orthopoly_jacobi_p_propagate(2, v, u, badr, &ov, &os, &note, g, &d) == RM_ORTHOPOLY_BAD_CORRELATION);
    CHECK(fabs(ov + 7) == 0.0 && fabs(os + 7) == 0.0 && note == 77 && fabs(g[0] + 7) == 0.0 && fabs(g[2] + 7) == 0.0);
    CHECK(strlen(rm_orthopoly_note_text(0)) > 0);
}

int main(int argc, char **argv) {
    if (argc < 2) {
        return 2;
    }
    replay(argv[1]);
    correlation_and_exact();
    limits();
    availability();
    errors();
    if (failures != 0) {
        fprintf(stderr, "%d failures\n", failures);
        return 1;
    }
    puts("propagate ok");
    return 0;
}
