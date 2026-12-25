/* Copyright 2026 Kevin J. Rice. .Call wrappers over capi/include/ricemath_orthopoly.h. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stddef.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_orthopoly.h"
#include "ricemath_orthopoly_uncertain.h"

typedef rm_orthopoly_error err_t;
typedef int32_t (*ev0)(size_t, double, double *, err_t *);
typedef int32_t (*ev1)(size_t, double, double, double *, err_t *);
typedef int32_t (*ev2)(size_t, double, double, double, double *, err_t *);
typedef int32_t (*dv0)(size_t, double, double *, double *, err_t *);
typedef int32_t (*dv1)(size_t, double, double, double *, double *, err_t *);
typedef int32_t (*dv2)(size_t, double, double, double, double *, double *, err_t *);
typedef int32_t (*al0)(double, double *, size_t, err_t *);
typedef int32_t (*al1)(double, double, double *, size_t, err_t *);
typedef int32_t (*al2)(double, double, double, double *, size_t, err_t *);

typedef struct {
    int np;
    void *v, *d, *a;
} fam_t;
#define FAM(np, name) \
    { np, (void *)rm_orthopoly_##name, (void *)rm_orthopoly_##name##_with_derivative, (void *)rm_orthopoly_##name##_all }
static const fam_t FAMS[9] = {
    FAM(0, legendre_p), FAM(0, chebyshev_t), FAM(0, chebyshev_u), FAM(0, hermite_h), FAM(0, hermite_he),
    FAM(0, laguerre_l), FAM(1, gen_laguerre_l), FAM(1, gegenbauer_c), FAM(2, jacobi_p)};

static SEXP detail_list(const err_t *e) {
    SEXP r = PROTECT(allocVector(VECSXP, 5));
    SEXP nm = PROTECT(allocVector(STRSXP, 5));
    const char *names[5] = {"status", "value", "limit", "name", "reason"};
    for (int i = 0; i < 5; i++) SET_STRING_ELT(nm, i, mkChar(names[i]));
    SET_VECTOR_ELT(r, 0, ScalarInteger(e->status));
    SET_VECTOR_ELT(r, 1, ScalarReal((double)e->value));
    SET_VECTOR_ELT(r, 2, ScalarReal((double)e->limit));
    char buf[65];
    size_t i;
    for (i = 0; i < 19 && e->name[i]; i++) buf[i] = e->name[i];
    buf[i] = 0;
    SET_VECTOR_ELT(r, 3, mkString(buf));
    for (i = 0; i < 63 && e->reason[i]; i++) buf[i] = e->reason[i];
    buf[i] = 0;
    SET_VECTOR_ELT(r, 4, mkString(buf));
    setAttrib(r, R_NamesSymbol, nm);
    UNPROTECT(2);
    return r;
}

/* Result: list(status, values, detail). values is protected by the caller until return. */
static SEXP result(int32_t status, SEXP values, const err_t *e) {
    SEXP r = PROTECT(allocVector(VECSXP, 3));
    SET_VECTOR_ELT(r, 0, ScalarInteger(status));
    SET_VECTOR_ELT(r, 1, values);
    SET_VECTOR_ELT(r, 2, detail_list(e));
    UNPROTECT(1);
    return r;
}

static void clear(err_t *e) {
    e->value = 0;
    e->limit = 0;
    e->status = 0;
    e->name[0] = 0;
    e->reason[0] = 0;
}

static int to_size(SEXP x, size_t *out) {
    if (TYPEOF(x) != REALSXP || XLENGTH(x) != 1) return 0;
    double d = REAL(x)[0];
    if (!(d >= 0.0) || d != floor(d) || d > 9007199254740992.0) return 0;
    *out = (size_t)d;
    return 1;
}

static SEXP bad(const char *name, const char *why) {
    err_t e;
    clear(&e);
    e.status = RM_ORTHOPOLY_INVALID_INPUT;
    snprintf(e.name, sizeof e.name, "%s", name);
    snprintf(e.reason, sizeof e.reason, "%s", why);
    return result(RM_ORTHOPOLY_INVALID_INPUT, R_NilValue, &e);
}

static int params(SEXP p, int np, double *out) {
    if (TYPEOF(p) != REALSXP || XLENGTH(p) != np) return 0;
    for (int i = 0; i < np; i++) out[i] = REAL(p)[i];
    return 1;
}

static SEXP pair(double a, double b, const err_t *e, int32_t s) {
    SEXP o = PROTECT(allocVector(REALSXP, 2));
    REAL(o)[0] = a;
    REAL(o)[1] = b;
    SEXP r = result(s, o, e);
    UNPROTECT(1);
    return r;
}

/* kind: 0 value, 1 value and derivative, 2 all orders 0..n-1 (n is the length). */
SEXP C_eval(SEXP kind, SEXP fam, SEXP nn, SEXP par, SEXP xx) {
    int k = asInteger(kind), f = asInteger(fam);
    size_t n;
    double p[2] = {0, 0}, x;
    err_t e;
    clear(&e);
    if (f < 0 || f > 8 || k < 0 || k > 2) return bad("family", "unknown function");
    const fam_t *F_ = &FAMS[f];
    if (!to_size(nn, &n)) return bad("n", "must be a whole number >= 0");
    if (!params(par, F_->np, p)) return bad("parameters", "wrong number of parameters");
    if (TYPEOF(xx) != REALSXP || XLENGTH(xx) != 1) return bad("x", "must be one number");
    x = REAL(xx)[0];
    int32_t s;
    if (k == 0) {
        double v = 0;
        s = F_->np == 0   ? ((ev0)F_->v)(n, x, &v, &e)
            : F_->np == 1 ? ((ev1)F_->v)(n, p[0], x, &v, &e)
                          : ((ev2)F_->v)(n, p[0], p[1], x, &v, &e);
        return result(s, s == 0 ? ScalarReal(v) : R_NilValue, &e);
    }
    if (k == 1) {
        double v = 0, d = 0;
        s = F_->np == 0   ? ((dv0)F_->d)(n, x, &v, &d, &e)
            : F_->np == 1 ? ((dv1)F_->d)(n, p[0], x, &v, &d, &e)
                          : ((dv2)F_->d)(n, p[0], p[1], x, &v, &d, &e);
        if (s != 0) return result(s, R_NilValue, &e);
        return pair(v, d, &e, s);
    }
    if (n == 0) return bad("len", "must be at least 1");
    if (n > 100000000) return bad("len", "too large");
    double *buf = (double *)calloc(n, sizeof(double));
    if (!buf) return bad("len", "out of memory");
    s = F_->np == 0   ? ((al0)F_->a)(x, buf, n, &e)
        : F_->np == 1 ? ((al1)F_->a)(p[0], x, buf, n, &e)
                      : ((al2)F_->a)(p[0], p[1], x, buf, n, &e);
    SEXP o = R_NilValue;
    if (s == 0) {
        o = PROTECT(allocVector(REALSXP, (R_xlen_t)n));
        for (size_t i = 0; i < n; i++) REAL(o)[i] = buf[i];
    }
    free(buf);
    SEXP r = result(s, o, &e);
    if (s == 0) UNPROTECT(1);
    return r;
}

/* kind 0: Chebyshev T series, 1: Legendre P series. */
SEXP C_series(SEXP kind, SEXP coeffs, SEXP xx) {
    err_t e;
    clear(&e);
    if (TYPEOF(coeffs) != REALSXP) return bad("coeffs", "must be numeric");
    if (TYPEOF(xx) != REALSXP || XLENGTH(xx) != 1) return bad("x", "must be one number");
    double v = 0;
    size_t len = (size_t)XLENGTH(coeffs);
    const double *c = len ? REAL(coeffs) : NULL;
    int32_t s = asInteger(kind) == 0 ? rm_orthopoly_chebyshev_series(c, len, REAL(xx)[0], &v, &e)
                                     : rm_orthopoly_legendre_series(c, len, REAL(xx)[0], &v, &e);
    return result(s, s == 0 ? ScalarReal(v) : R_NilValue, &e);
}

static SEXP rule_result(int32_t s, const double *nodes, const double *w, size_t n, const err_t *e) {
    SEXP out = R_NilValue;
    if (s == 0) {
        out = PROTECT(allocVector(VECSXP, 2));
        SEXP a = allocVector(REALSXP, (R_xlen_t)n);
        SET_VECTOR_ELT(out, 0, a);
        SEXP b = allocVector(REALSXP, (R_xlen_t)n);
        SET_VECTOR_ELT(out, 1, b);
        for (size_t j = 0; j < n; j++) {
            REAL(a)[j] = nodes[j];
            REAL(b)[j] = w[j];
        }
    }
    SEXP r = result(s, out, e);
    if (s == 0) UNPROTECT(1);
    return r;
}

/* idx: 0 legendre 1 chebyshev_t 2 chebyshev_u 3 lobatto 4 radau 5 hermite 6 hermite_e
   7 laguerre 8 gen_laguerre 9 gegenbauer 10 jacobi. */
SEXP C_gauss(SEXP idx, SEXP par, SEXP nn) {
    int i = asInteger(idx);
    size_t n;
    double p[2] = {0, 0};
    err_t e;
    clear(&e);
    if (i < 0 || i > 10) return bad("rule", "unknown rule");
    if (!to_size(nn, &n)) return bad("n", "must be a whole number >= 0");
    int np = i == 8 || i == 9 ? 1 : i == 10 ? 2 : 0;
    if (!params(par, np, p)) return bad("parameters", "wrong number of parameters");
    if (n > 100000000) return bad("n", "too large");
    size_t m = n ? n : 1;
    double *nodes = (double *)calloc(m, sizeof(double));
    double *w = (double *)calloc(m, sizeof(double));
    double *work = (double *)calloc(m, sizeof(double));
    if (!nodes || !w || !work) {
        free(nodes);
        free(w);
        free(work);
        return bad("n", "out of memory");
    }
    double *nd = n ? nodes : NULL, *wt = n ? w : NULL;
    int32_t s;
    switch (i) {
    case 0: s = rm_orthopoly_gauss_legendre(nd, wt, n, &e); break;
    case 1: s = rm_orthopoly_gauss_chebyshev_t(nd, wt, n, &e); break;
    case 2: s = rm_orthopoly_gauss_chebyshev_u(nd, wt, n, &e); break;
    case 3: s = rm_orthopoly_gauss_lobatto_legendre(nd, wt, n, &e); break;
    case 4: s = rm_orthopoly_gauss_radau_legendre(nd, wt, n, &e); break;
    case 5: s = rm_orthopoly_gauss_hermite(nd, wt, n ? work : NULL, n, &e); break;
    case 6: s = rm_orthopoly_gauss_hermite_e(nd, wt, n ? work : NULL, n, &e); break;
    case 7: s = rm_orthopoly_gauss_laguerre(nd, wt, n ? work : NULL, n, &e); break;
    case 8: s = rm_orthopoly_gauss_gen_laguerre(p[0], nd, wt, n ? work : NULL, n, &e); break;
    case 9: s = rm_orthopoly_gauss_gegenbauer(p[0], nd, wt, n ? work : NULL, n, &e); break;
    default: s = rm_orthopoly_gauss_jacobi(p[0], p[1], nd, wt, n ? work : NULL, n, &e); break;
    }
    SEXP r = rule_result(s, nodes, w, n, &e);
    free(nodes);
    free(w);
    free(work);
    return r;
}

SEXP C_gauss_from_recurrence(SEXP alpha, SEXP beta) {
    err_t e;
    clear(&e);
    if (TYPEOF(alpha) != REALSXP || TYPEOF(beta) != REALSXP) return bad("alpha", "must be numeric");
    if (XLENGTH(alpha) != XLENGTH(beta)) return bad("beta", "length differs from alpha");
    size_t n = (size_t)XLENGTH(alpha);
    if (n == 0) return bad("n", "must be at least 1");
    double *nodes = (double *)calloc(n, sizeof(double));
    double *w = (double *)calloc(n, sizeof(double));
    double *work = (double *)calloc(n, sizeof(double));
    if (!nodes || !w || !work) {
        free(nodes);
        free(w);
        free(work);
        return bad("n", "out of memory");
    }
    int32_t s = rm_orthopoly_gauss_from_recurrence(REAL(alpha), REAL(beta), nodes, w, work, n, &e);
    SEXP r = rule_result(s, nodes, w, n, &e);
    free(nodes);
    free(w);
    free(work);
    return r;
}

SEXP C_recurrence(SEXP fam, SEXP aa, SEXP bb, SEXP kk) {
    err_t e;
    size_t k;
    clear(&e);
    if (!to_size(kk, &k)) return bad("k", "must be a whole number >= 0");
    double al = 0, be = 0;
    int32_t s = rm_orthopoly_recurrence_coefficients(asInteger(fam), asReal(aa), asReal(bb), k, &al, &be, &e);
    if (s != 0) return result(s, R_NilValue, &e);
    return pair(al, be, &e, s);
}

SEXP C_family_check(SEXP fam, SEXP aa, SEXP bb) {
    err_t e;
    clear(&e);
    int32_t s = rm_orthopoly_family_check(asInteger(fam), asReal(aa), asReal(bb), &e);
    return result(s, s == 0 ? ScalarLogical(1) : R_NilValue, &e);
}

SEXP C_family_support(SEXP fam, SEXP aa, SEXP bb) {
    err_t e;
    clear(&e);
    double lo = 0, hi = 0;
    int32_t s = rm_orthopoly_family_support(asInteger(fam), asReal(aa), asReal(bb), &lo, &hi);
    if (s != 0) {
        e.status = s;
        return result(s, R_NilValue, &e);
    }
    return pair(lo, hi, &e, s);
}

SEXP C_family_is_symmetric(SEXP fam, SEXP aa, SEXP bb) {
    err_t e;
    clear(&e);
    int32_t out = 0;
    int32_t s = rm_orthopoly_family_is_symmetric(asInteger(fam), asReal(aa), asReal(bb), &out);
    if (s != 0) {
        e.status = s;
        return result(s, R_NilValue, &e);
    }
    return result(s, ScalarLogical(out != 0), &e);
}

SEXP C_recurrence_table(SEXP fam, SEXP aa, SEXP bb, SEXP llen) {
    err_t e;
    size_t len;
    clear(&e);
    if (!to_size(llen, &len)) return bad("len", "must be a whole number >= 0");
    if (len > 100000000) return bad("len", "too large");
    double *al = (double *)calloc(len ? len : 1, sizeof(double));
    double *be = (double *)calloc(len ? len : 1, sizeof(double));
    if (!al || !be) {
        free(al);
        free(be);
        return bad("len", "out of memory");
    }
    int32_t s = rm_orthopoly_recurrence_table(asInteger(fam), asReal(aa), asReal(bb),
                                              len ? al : NULL, len ? be : NULL, len, &e);
    SEXP r = rule_result(s, al, be, len, &e);
    free(al);
    free(be);
    return r;
}

/* which 0: Stieltjes, 1: Lanczos. m is the number of coefficient pairs. */
SEXP C_discrete(SEXP which, SEXP nodes, SEXP weights, SEXP mm) {
    err_t e;
    size_t m;
    clear(&e);
    int kind = asInteger(which);
    if (kind != 0 && kind != 1) return bad("method", "unknown method");
    if (TYPEOF(nodes) != REALSXP || TYPEOF(weights) != REALSXP) return bad("nodes", "must be numeric");
    if (XLENGTH(nodes) != XLENGTH(weights)) {
        e.status = RM_ORTHOPOLY_LENGTH_MISMATCH;
        snprintf(e.name, sizeof e.name, "weights");
        e.value = (uint64_t)XLENGTH(weights);
        e.limit = (uint64_t)XLENGTH(nodes);
        return result(e.status, R_NilValue, &e);
    }
    size_t n = (size_t)XLENGTH(nodes);
    if (!to_size(mm, &m)) return bad("m", "must be a whole number >= 0");
    if (n > 100000000 || m > 100000000) return bad("n", "too large");
    double *al = (double *)calloc(m ? m : 1, sizeof(double));
    double *be = (double *)calloc(m ? m : 1, sizeof(double));
    double *work = (double *)calloc(n ? 2 * n : 1, sizeof(double));
    if (!al || !be || !work) {
        free(al);
        free(be);
        free(work);
        return bad("n", "out of memory");
    }
    const double *nd = n ? REAL(nodes) : NULL;
    const double *wt = n ? REAL(weights) : NULL;
    int32_t s = kind == 0 ? rm_orthopoly_stieltjes(nd, wt, n, m ? al : NULL, m ? be : NULL, m, n ? work : NULL, &e)
                          : rm_orthopoly_lanczos(nd, wt, n, m ? al : NULL, m ? be : NULL, m, n ? work : NULL, &e);
    SEXP r = rule_result(s, al, be, m, &e);
    free(al);
    free(be);
    free(work);
    return r;
}

typedef int32_t (*pr_t)(size_t, const double *, const double *, const double *, double *, double *, uint32_t *,
                        double *, err_t *);
#define PR(name) {rm_orthopoly_##name##_propagate, rm_orthopoly_##name##_with_derivative_propagate}
static const pr_t PRS[9][2] = {PR(legendre_p), PR(chebyshev_t), PR(chebyshev_u), PR(hermite_h), PR(hermite_he),
                               PR(laguerre_l), PR(gen_laguerre_l), PR(gegenbauer_c), PR(jacobi_p)};

/* Measured call. kind 0 value, 1 value and derivative; vals and sds hold the inputs (parameters, then x);
 * corr is a row-major matrix or NULL (identity). Result values: list(value, std_dev, note, grad, note_text). */
SEXP C_propagate(SEXP kind, SEXP fam, SEXP nn, SEXP vals, SEXP sds, SEXP corr) {
    int k = asInteger(kind), f = asInteger(fam);
    size_t n;
    err_t e;
    clear(&e);
    if (f < 0 || f > 8 || k < 0 || k > 1) return bad("family", "unknown function");
    if (!to_size(nn, &n)) return bad("n", "must be a whole number >= 0");
    if (TYPEOF(vals) != REALSXP || TYPEOF(sds) != REALSXP || XLENGTH(vals) != XLENGTH(sds) ||
        XLENGTH(vals) != FAMS[f].np + 1)
        return bad("parameters", "wrong number of inputs");
    size_t m = (size_t)XLENGTH(vals), outs = k ? 2 : 1;
    const double *c = NULL;
    if (corr != R_NilValue) {
        if (TYPEOF(corr) != REALSXP || (size_t)XLENGTH(corr) != m * m) return bad("corr", "wrong size");
        c = REAL(corr);
    }
    double ov[2] = {0, 0}, os[2] = {0, 0}, og[6] = {0, 0, 0, 0, 0, 0};
    uint32_t on[2] = {0, 0};
    int32_t s = PRS[f][k](n, REAL(vals), REAL(sds), c, ov, os, on, og, &e);
    if (s != 0) return result(s, R_NilValue, &e);
    SEXP r = PROTECT(allocVector(VECSXP, 5));
    SEXP a = PROTECT(allocVector(REALSXP, outs)), b = PROTECT(allocVector(REALSXP, outs));
    SEXP nt = PROTECT(allocVector(INTSXP, outs)), g = PROTECT(allocVector(REALSXP, outs * m));
    SEXP tx = PROTECT(allocVector(STRSXP, outs));
    for (size_t i = 0; i < outs; i++) {
        REAL(a)[i] = ov[i];
        REAL(b)[i] = os[i];
        INTEGER(nt)[i] = (int)on[i];
        SET_STRING_ELT(tx, i, mkChar(rm_orthopoly_note_text(on[i])));
    }
    for (size_t i = 0; i < outs * m; i++) REAL(g)[i] = og[i];
    SET_VECTOR_ELT(r, 0, a);
    SET_VECTOR_ELT(r, 1, b);
    SET_VECTOR_ELT(r, 2, nt);
    SET_VECTOR_ELT(r, 3, g);
    SET_VECTOR_ELT(r, 4, tx);
    SEXP res = result(0, r, &e);
    UNPROTECT(6);
    return res;
}

SEXP C_version(void) { return mkString(rm_orthopoly_version()); }
SEXP C_max_order(void) { return ScalarReal((double)rm_orthopoly_max_order()); }
SEXP C_status_name(SEXP s) { return mkString(rm_orthopoly_status_name(asInteger(s))); }

/* Associated Legendre functions, spherical harmonics and Zernike polynomials (double precision). */
typedef struct {
    const char *name;
    int shape;
    void *fn;
} special_t;
static const special_t SPECIALS[] = {
    {"assoc_legendre_p", 0, (void *)rm_orthopoly_assoc_legendre_p},
    {"assoc_legendre_p_all", 2, (void *)rm_orthopoly_assoc_legendre_p_all},
    {"assoc_legendre_p_orthonormal", 0, (void *)rm_orthopoly_assoc_legendre_p_orthonormal},
    {"assoc_legendre_p_orthonormal_all", 2, (void *)rm_orthopoly_assoc_legendre_p_orthonormal_all},
    {"assoc_legendre_p_orthonormal_with_dtheta", 1, (void *)rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta},
    {"assoc_legendre_p_schmidt", 0, (void *)rm_orthopoly_assoc_legendre_p_schmidt},
    {"assoc_legendre_p_schmidt_all", 2, (void *)rm_orthopoly_assoc_legendre_p_schmidt_all},
    {"assoc_legendre_p_schmidt_with_dtheta", 1, (void *)rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta},
    {"assoc_legendre_p_with_dtheta", 1, (void *)rm_orthopoly_assoc_legendre_p_with_dtheta},
    {"complex_spherical_harmonic", 3, (void *)rm_orthopoly_complex_spherical_harmonic},
    {"real_spherical_harmonic", 4, (void *)rm_orthopoly_real_spherical_harmonic},
    {"zernike", 4, (void *)rm_orthopoly_zernike},
    {"zernike_fit", 12, (void *)rm_orthopoly_zernike_fit},
    {"zernike_fit_work_len", 15, (void *)rm_orthopoly_zernike_fit_work_len},
    {"zernike_nm_to_noll", 14, (void *)rm_orthopoly_zernike_nm_to_noll},
    {"zernike_nm_to_osa", 14, (void *)rm_orthopoly_zernike_nm_to_osa},
    {"zernike_noll_to_nm", 13, (void *)rm_orthopoly_zernike_noll_to_nm},
    {"zernike_osa_to_nm", 13, (void *)rm_orthopoly_zernike_osa_to_nm},
    {"zernike_radial", 5, (void *)rm_orthopoly_zernike_radial},
    {"zernike_radial_with_derivative", 6, (void *)rm_orthopoly_zernike_radial_with_derivative},
    {"zernike_rms", 11, (void *)rm_orthopoly_zernike_rms},
    {"zernike_rms_total", 11, (void *)rm_orthopoly_zernike_rms_total},
    {"zernike_wavefront", 9, (void *)rm_orthopoly_zernike_wavefront},
    {"zernike_wavefront_with_gradient", 10, (void *)rm_orthopoly_zernike_wavefront_with_gradient},
    {"zernike_with_gradient", 8, (void *)rm_orthopoly_zernike_with_gradient},
};

static int arg_real(SEXP a, int k, double *out) {
    SEXP v = VECTOR_ELT(a, k);
    if (TYPEOF(v) != REALSXP || XLENGTH(v) != 1) return 0;
    *out = REAL(v)[0];
    return 1;
}
static int arg_size(SEXP a, int k, size_t *out) { return to_size(VECTOR_ELT(a, k), out); }
static int arg_ssize(SEXP a, int k, ptrdiff_t *out) {
    double d;
    if (!arg_real(a, k, &d) || d != floor(d) || fabs(d) > 9007199254740992.0) return 0;
    *out = (ptrdiff_t)d;
    return 1;
}
static int arg_int(SEXP a, int k, int32_t *out) {
    double d;
    if (!arg_real(a, k, &d) || d != floor(d) || fabs(d) > 2147483647.0) return 0;
    *out = (int32_t)d;
    return 1;
}
static int arg_vec(SEXP a, int k, const double **p, size_t *len) {
    SEXP v = VECTOR_ELT(a, k);
    if (TYPEOF(v) != REALSXP) return 0;
    *p = REAL(v);
    *len = (size_t)XLENGTH(v);
    return 1;
}
static SEXP reals(const double *x, int n, const err_t *e, int32_t s) {
    SEXP o = PROTECT(allocVector(REALSXP, n));
    for (int i = 0; i < n; i++) REAL(o)[i] = x[i];
    SEXP r = result(s, o, e);
    UNPROTECT(1);
    return r;
}

SEXP C_special(SEXP name, SEXP a) {
    if (TYPEOF(name) != STRSXP || XLENGTH(name) != 1 || TYPEOF(a) != VECSXP) return bad("arguments", "bad call");
    const special_t *f = NULL;
    for (size_t i = 0; i < sizeof SPECIALS / sizeof SPECIALS[0]; i++)
        if (strcmp(SPECIALS[i].name, CHAR(STRING_ELT(name, 0))) == 0) f = &SPECIALS[i];
    if (!f) return bad("name", "unknown function");
    static const int want[] = {4, 4, 3, 5, 5, 3, 3, 5, 5, 5, 5, 3, 6, 1, 2, 1};
    if (XLENGTH(a) != want[f->shape]) return bad("arguments", "wrong number of arguments");
    err_t e;
    clear(&e);
    size_t n = 0, n2 = 0;
    ptrdiff_t z = 0;
    int32_t i1 = 0, i2 = 0;
    double x1 = 0, x2 = 0, o[3] = {0, 0, 0};
    const double *c = NULL, *c2 = NULL, *c3 = NULL;
    size_t cl = 0, cl2 = 0, cl3 = 0;
    int32_t s = 0;
    int ok = 0;
    switch (f->shape) {
    case 0:
        ok = arg_size(a, 0, &n) && arg_size(a, 1, &n2) && arg_real(a, 2, &x1) && arg_int(a, 3, &i1);
        if (ok) s = ((int32_t(*)(size_t, size_t, double, int32_t, double *, err_t *))f->fn)(n, n2, x1, i1, o, &e);
        if (ok) return reals(o, 1, &e, s);
        break;
    case 1:
        ok = arg_size(a, 0, &n) && arg_size(a, 1, &n2) && arg_real(a, 2, &x1) && arg_int(a, 3, &i1);
        if (ok)
            s = ((int32_t(*)(size_t, size_t, double, int32_t, double *, double *, err_t *))f->fn)(n, n2, x1, i1, o, o + 1, &e);
        if (ok) return reals(o, 2, &e, s);
        break;
    case 2: {
        ok = arg_size(a, 0, &n) && arg_real(a, 1, &x1) && arg_int(a, 2, &i1);
        if (ok && n > 4096) return bad("lmax", "above 4096 for the R call");
        if (ok) {
            size_t len = (n + 1) * (n + 2) / 2;
            double *buf = (double *)R_alloc(len, sizeof(double));
            s = ((int32_t(*)(size_t, double, int32_t, double *, size_t, err_t *))f->fn)(n, x1, i1, buf, len, &e);
            return reals(buf, (int)len, &e, s);
        }
        break;
    }
    case 3:
        ok = arg_size(a, 0, &n) && arg_ssize(a, 1, &z) && arg_real(a, 2, &x1) && arg_real(a, 3, &x2) && arg_int(a, 4, &i1);
        if (ok)
            s = ((int32_t(*)(size_t, ptrdiff_t, double, double, int32_t, double *, double *, err_t *))f->fn)(n, z, x1, x2, i1, o, o + 1, &e);
        if (ok) return reals(o, 2, &e, s);
        break;
    case 4:
        ok = arg_size(a, 0, &n) && arg_ssize(a, 1, &z) && arg_real(a, 2, &x1) && arg_real(a, 3, &x2) && arg_int(a, 4, &i1);
        if (ok)
            s = ((int32_t(*)(size_t, ptrdiff_t, double, double, int32_t, double *, err_t *))f->fn)(n, z, x1, x2, i1, o, &e);
        if (ok) return reals(o, 1, &e, s);
        break;
    case 5:
        ok = arg_size(a, 0, &n) && arg_ssize(a, 1, &z) && arg_real(a, 2, &x1);
        if (ok) s = ((int32_t(*)(size_t, ptrdiff_t, double, double *, err_t *))f->fn)(n, z, x1, o, &e);
        if (ok) return reals(o, 1, &e, s);
        break;
    case 6:
        ok = arg_size(a, 0, &n) && arg_ssize(a, 1, &z) && arg_real(a, 2, &x1);
        if (ok) s = ((int32_t(*)(size_t, ptrdiff_t, double, double *, double *, err_t *))f->fn)(n, z, x1, o, o + 1, &e);
        if (ok) return reals(o, 2, &e, s);
        break;
    case 8:
        ok = arg_size(a, 0, &n) && arg_ssize(a, 1, &z) && arg_real(a, 2, &x1) && arg_real(a, 3, &x2) && arg_int(a, 4, &i1);
        if (ok)
            s = ((int32_t(*)(size_t, ptrdiff_t, double, double, int32_t, double *, double *, double *, err_t *))f->fn)(n, z, x1, x2, i1, o, o + 1, o + 2, &e);
        if (ok) return reals(o, 3, &e, s);
        break;
    case 9:
        ok = arg_vec(a, 0, &c, &cl) && arg_int(a, 1, &i1) && arg_int(a, 2, &i2) && arg_real(a, 3, &x1) && arg_real(a, 4, &x2);
        if (ok)
            s = ((int32_t(*)(const double *, size_t, int32_t, int32_t, double, double, double *, err_t *))f->fn)(c, cl, i1, i2, x1, x2, o, &e);
        if (ok) return reals(o, 1, &e, s);
        break;
    case 10:
        ok = arg_vec(a, 0, &c, &cl) && arg_int(a, 1, &i1) && arg_int(a, 2, &i2) && arg_real(a, 3, &x1) && arg_real(a, 4, &x2);
        if (ok)
            s = ((int32_t(*)(const double *, size_t, int32_t, int32_t, double, double, double *, double *, double *, err_t *))f->fn)(c, cl, i1, i2, x1, x2, o, o + 1, o + 2, &e);
        if (ok) return reals(o, 3, &e, s);
        break;
    case 11:
        ok = arg_vec(a, 0, &c, &cl) && arg_int(a, 1, &i1) && arg_int(a, 2, &i2);
        if (ok) s = ((int32_t(*)(const double *, size_t, int32_t, int32_t, double *, err_t *))f->fn)(c, cl, i1, i2, o, &e);
        if (ok) return reals(o, 1, &e, s);
        break;
    case 12:
        /* args: order, norm, xs, ys, values, ncoeffs */
        ok = arg_int(a, 0, &i1) && arg_int(a, 1, &i2) && arg_vec(a, 2, &c, &cl) && arg_vec(a, 3, &c2, &cl2) &&
             arg_vec(a, 4, &c3, &cl3) && arg_size(a, 5, &n);
        if (ok && (cl != cl2 || cl != cl3)) return bad("points", "xs, ys and values differ in length");
        if (ok && n > 4096) return bad("ncoeffs", "above 4096 for the R call");
        if (ok) {
            size_t nw = rm_orthopoly_zernike_fit_work_len(n);
            double *coeffs = (double *)R_alloc(n ? n : 1, sizeof(double));
            double *work = (double *)R_alloc(nw ? nw : 1, sizeof(double));
            s = ((int32_t(*)(int32_t, int32_t, const double *, const double *, const double *, size_t, double *, size_t, double *, size_t, err_t *))f->fn)(
                i1, i2, c, c2, c3, cl, coeffs, n, work, nw, &e);
            return reals(coeffs, (int)n, &e, s);
        }
        break;
    case 13: {
        ok = arg_size(a, 0, &n);
        size_t on = 0;
        ptrdiff_t om = 0;
        if (ok) s = ((int32_t(*)(size_t, size_t *, ptrdiff_t *, err_t *))f->fn)(n, &on, &om, &e);
        if (ok) {
            o[0] = (double)on;
            o[1] = (double)om;
            return reals(o, 2, &e, s);
        }
        break;
    }
    case 14: {
        ok = arg_size(a, 0, &n) && arg_ssize(a, 1, &z);
        size_t oj = 0;
        if (ok) s = ((int32_t(*)(size_t, ptrdiff_t, size_t *, err_t *))f->fn)(n, z, &oj, &e);
        if (ok) {
            o[0] = (double)oj;
            return reals(o, 1, &e, s);
        }
        break;
    }
    case 15:
        ok = arg_size(a, 0, &n);
        if (ok) {
            o[0] = (double)rm_orthopoly_zernike_fit_work_len(n);
            return reals(o, 1, &e, 0);
        }
        break;
    default:
        break;
    }
    return bad("arguments", "each argument must be one whole or real number as the page says");
}

static const R_CallMethodDef calls[] = {
    {"C_special", (DL_FUNC)&C_special, 2},
    {"C_eval", (DL_FUNC)&C_eval, 5},
    {"C_series", (DL_FUNC)&C_series, 3},
    {"C_gauss", (DL_FUNC)&C_gauss, 3},
    {"C_gauss_from_recurrence", (DL_FUNC)&C_gauss_from_recurrence, 2},
    {"C_recurrence", (DL_FUNC)&C_recurrence, 4},
    {"C_family_check", (DL_FUNC)&C_family_check, 3},
    {"C_family_support", (DL_FUNC)&C_family_support, 3},
    {"C_family_is_symmetric", (DL_FUNC)&C_family_is_symmetric, 3},
    {"C_recurrence_table", (DL_FUNC)&C_recurrence_table, 4},
    {"C_discrete", (DL_FUNC)&C_discrete, 4},
    {"C_propagate", (DL_FUNC)&C_propagate, 6},
    {"C_version", (DL_FUNC)&C_version, 0},
    {"C_max_order", (DL_FUNC)&C_max_order, 0},
    {"C_status_name", (DL_FUNC)&C_status_name, 1},
    {NULL, NULL, 0}};

void R_init_ricemathorthopoly(DllInfo *dll) {
    R_registerRoutines(dll, NULL, calls, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}
