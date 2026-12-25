/* Copyright 2026 Kevin J. Rice. .Call wrappers for the associated Legendre, spherical harmonic and
   Zernike calls of capi/include/ricemath_orthopoly.h. One entry point, C_special, picks the call by
   an id; the R side (R/special.R) holds the id table. Single precision calls take and give doubles. */
#include <R.h>
#include <Rinternals.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include "ricemath_orthopoly.h"

typedef rm_orthopoly_error err_t;

static SEXP sp_detail(const err_t *e) {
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

/* Result list(status, values, detail); values is a numeric vector or NULL. */
static SEXP sp_result(int32_t status, SEXP values, const err_t *e) {
    SEXP r = PROTECT(allocVector(VECSXP, 3));
    SET_VECTOR_ELT(r, 0, ScalarInteger(status));
    SET_VECTOR_ELT(r, 1, values);
    SET_VECTOR_ELT(r, 2, sp_detail(e));
    UNPROTECT(1);
    return r;
}

static void sp_clear(err_t *e) {
    e->value = 0;
    e->limit = 0;
    e->status = 0;
    e->name[0] = 0;
    e->reason[0] = 0;
}

static SEXP sp_bad(const char *name, const char *why) {
    err_t e;
    sp_clear(&e);
    e.status = RM_ORTHOPOLY_INVALID_INPUT;
    snprintf(e.name, sizeof e.name, "%s", name);
    snprintf(e.reason, sizeof e.reason, "%s", why);
    return sp_result(RM_ORTHOPOLY_INVALID_INPUT, R_NilValue, &e);
}

/* A whole number in range, or 0. */
static int sp_whole(double d, double lo, double hi) { return d >= lo && d <= hi && d == floor(d); }
#define ZMAX 9007199254740992.0
#define MAXTAB 20000.0

static SEXP sp_out(const double *v, size_t n, const err_t *e) {
    SEXP o = PROTECT(allocVector(REALSXP, (R_xlen_t)n));
    for (size_t i = 0; i < n; i++) REAL(o)[i] = v[i];
    SEXP r = sp_result(0, o, e);
    UNPROTECT(1);
    return r;
}

/* id: call number; a: scalar arguments as doubles; v1, v2, v3: vector arguments (numeric). */
SEXP C_special(SEXP id, SEXP a, SEXP v1, SEXP v2, SEXP v3) {
    err_t e;
    sp_clear(&e);
    if (TYPEOF(a) != REALSXP || TYPEOF(v1) != REALSXP || TYPEOF(v2) != REALSXP || TYPEOF(v3) != REALSXP)
        return sp_bad("arguments", "must be numeric");
    const double *A = REAL(a);
    R_xlen_t na = XLENGTH(a);
    for (R_xlen_t i = 0; i < na; i++)
        if (!ISNAN(A[i]) && 0) return sp_bad("arguments", "unreachable");
    int32_t s = 0;
    double o[4] = {0, 0, 0, 0};
    switch (asInteger(id)) {
    case 0: {
        if (na != 4) return sp_bad("arguments", "wrong number of arguments");
        if (!sp_whole(A[0], 0, ZMAX)) return sp_bad("l", "must be a whole number");
        size_t l_ = (size_t)A[0];
        if (!sp_whole(A[1], 0, ZMAX)) return sp_bad("m", "must be a whole number");
        size_t m_ = (size_t)A[1];
        if (!sp_whole(A[3], -2147483648.0, 2147483647.0)) return sp_bad("phase", "must be a whole number");
        int32_t phase_ = (int32_t)A[3];
        double v = 0;
        s = rm_orthopoly_assoc_legendre_p(l_, m_, (double)A[2], phase_, &v, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        o[0] = (double)v;
        return sp_out(o, 1, &e);
    }
    case 1: {
        if (na != 4) return sp_bad("arguments", "wrong number of arguments");
        if (!sp_whole(A[0], 0, ZMAX)) return sp_bad("l", "must be a whole number");
        size_t l_ = (size_t)A[0];
        if (!sp_whole(A[1], 0, ZMAX)) return sp_bad("m", "must be a whole number");
        size_t m_ = (size_t)A[1];
        if (!sp_whole(A[3], -2147483648.0, 2147483647.0)) return sp_bad("phase", "must be a whole number");
        int32_t phase_ = (int32_t)A[3];
        double v = 0, d = 0;
        s = rm_orthopoly_assoc_legendre_p_with_dtheta(l_, m_, (double)A[2], phase_, &v, &d, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        o[0] = (double)v;
        o[1] = (double)d;
        return sp_out(o, 2, &e);
    }
    case 2: {
        if (na != 3) return sp_bad("arguments", "wrong number of arguments");
        if (!sp_whole(A[0], 0, ZMAX)) return sp_bad("lmax", "must be a whole number");
        size_t lmax_ = (size_t)A[0];
        if (!sp_whole(A[2], -2147483648.0, 2147483647.0)) return sp_bad("phase", "must be a whole number");
        int32_t phase_ = (int32_t)A[2];
        if (A[0] > 200.0) return sp_bad("lmax", "at most 200 in this call");
        size_t len = (lmax_ + 1) * (lmax_ + 2) / 2;
        double *t = (double *)R_alloc(len, sizeof(double));
        s = rm_orthopoly_assoc_legendre_p_all(lmax_, (double)A[1], phase_, t, len, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        SEXP vo = PROTECT(allocVector(REALSXP, (R_xlen_t)len));
        for (size_t k = 0; k < len; k++) REAL(vo)[k] = (double)t[k];
        SEXP rr = sp_result(0, vo, &e);
        UNPROTECT(1);
        return rr;
    }
    case 3: {
        if (na != 4) return sp_bad("arguments", "wrong number of arguments");
        if (!sp_whole(A[0], 0, ZMAX)) return sp_bad("l", "must be a whole number");
        size_t l_ = (size_t)A[0];
        if (!sp_whole(A[1], 0, ZMAX)) return sp_bad("m", "must be a whole number");
        size_t m_ = (size_t)A[1];
        if (!sp_whole(A[3], -2147483648.0, 2147483647.0)) return sp_bad("phase", "must be a whole number");
        int32_t phase_ = (int32_t)A[3];
        double v = 0;
        s = rm_orthopoly_assoc_legendre_p_orthonormal(l_, m_, (double)A[2], phase_, &v, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        o[0] = (double)v;
        return sp_out(o, 1, &e);
    }
    case 4: {
        if (na != 4) return sp_bad("arguments", "wrong number of arguments");
        if (!sp_whole(A[0], 0, ZMAX)) return sp_bad("l", "must be a whole number");
        size_t l_ = (size_t)A[0];
        if (!sp_whole(A[1], 0, ZMAX)) return sp_bad("m", "must be a whole number");
        size_t m_ = (size_t)A[1];
        if (!sp_whole(A[3], -2147483648.0, 2147483647.0)) return sp_bad("phase", "must be a whole number");
        int32_t phase_ = (int32_t)A[3];
        double v = 0, d = 0;
        s = rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta(l_, m_, (double)A[2], phase_, &v, &d, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        o[0] = (double)v;
        o[1] = (double)d;
        return sp_out(o, 2, &e);
    }
    case 5: {
        if (na != 3) return sp_bad("arguments", "wrong number of arguments");
        if (!sp_whole(A[0], 0, ZMAX)) return sp_bad("lmax", "must be a whole number");
        size_t lmax_ = (size_t)A[0];
        if (!sp_whole(A[2], -2147483648.0, 2147483647.0)) return sp_bad("phase", "must be a whole number");
        int32_t phase_ = (int32_t)A[2];
        if (A[0] > 200.0) return sp_bad("lmax", "at most 200 in this call");
        size_t len = (lmax_ + 1) * (lmax_ + 2) / 2;
        double *t = (double *)R_alloc(len, sizeof(double));
        s = rm_orthopoly_assoc_legendre_p_orthonormal_all(lmax_, (double)A[1], phase_, t, len, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        SEXP vo = PROTECT(allocVector(REALSXP, (R_xlen_t)len));
        for (size_t k = 0; k < len; k++) REAL(vo)[k] = (double)t[k];
        SEXP rr = sp_result(0, vo, &e);
        UNPROTECT(1);
        return rr;
    }
    case 6: {
        if (na != 4) return sp_bad("arguments", "wrong number of arguments");
        if (!sp_whole(A[0], 0, ZMAX)) return sp_bad("l", "must be a whole number");
        size_t l_ = (size_t)A[0];
        if (!sp_whole(A[1], 0, ZMAX)) return sp_bad("m", "must be a whole number");
        size_t m_ = (size_t)A[1];
        if (!sp_whole(A[3], -2147483648.0, 2147483647.0)) return sp_bad("phase", "must be a whole number");
        int32_t phase_ = (int32_t)A[3];
        double v = 0;
        s = rm_orthopoly_assoc_legendre_p_schmidt(l_, m_, (double)A[2], phase_, &v, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        o[0] = (double)v;
        return sp_out(o, 1, &e);
    }
    case 7: {
        if (na != 4) return sp_bad("arguments", "wrong number of arguments");
        if (!sp_whole(A[0], 0, ZMAX)) return sp_bad("l", "must be a whole number");
        size_t l_ = (size_t)A[0];
        if (!sp_whole(A[1], 0, ZMAX)) return sp_bad("m", "must be a whole number");
        size_t m_ = (size_t)A[1];
        if (!sp_whole(A[3], -2147483648.0, 2147483647.0)) return sp_bad("phase", "must be a whole number");
        int32_t phase_ = (int32_t)A[3];
        double v = 0, d = 0;
        s = rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta(l_, m_, (double)A[2], phase_, &v, &d, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        o[0] = (double)v;
        o[1] = (double)d;
        return sp_out(o, 2, &e);
    }
    case 8: {
        if (na != 3) return sp_bad("arguments", "wrong number of arguments");
        if (!sp_whole(A[0], 0, ZMAX)) return sp_bad("lmax", "must be a whole number");
        size_t lmax_ = (size_t)A[0];
        if (!sp_whole(A[2], -2147483648.0, 2147483647.0)) return sp_bad("phase", "must be a whole number");
        int32_t phase_ = (int32_t)A[2];
        if (A[0] > 200.0) return sp_bad("lmax", "at most 200 in this call");
        size_t len = (lmax_ + 1) * (lmax_ + 2) / 2;
        double *t = (double *)R_alloc(len, sizeof(double));
        s = rm_orthopoly_assoc_legendre_p_schmidt_all(lmax_, (double)A[1], phase_, t, len, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        SEXP vo = PROTECT(allocVector(REALSXP, (R_xlen_t)len));
        for (size_t k = 0; k < len; k++) REAL(vo)[k] = (double)t[k];
        SEXP rr = sp_result(0, vo, &e);
        UNPROTECT(1);
        return rr;
    }
    case 9: {
        if (na != 5) return sp_bad("arguments", "wrong number of arguments");
        if (!sp_whole(A[0], 0, ZMAX)) return sp_bad("l", "must be a whole number");
        size_t l_ = (size_t)A[0];
        if (!sp_whole(A[1], -ZMAX, ZMAX)) return sp_bad("m", "must be a whole number");
        ptrdiff_t m_ = (ptrdiff_t)A[1];
        if (!sp_whole(A[4], -2147483648.0, 2147483647.0)) return sp_bad("phase", "must be a whole number");
        int32_t phase_ = (int32_t)A[4];
        double re = 0, im = 0;
        s = rm_orthopoly_complex_spherical_harmonic(l_, m_, (double)A[2], (double)A[3], phase_, &re, &im, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        o[0] = (double)re;
        o[1] = (double)im;
        return sp_out(o, 2, &e);
    }
    case 10: {
        if (na != 5) return sp_bad("arguments", "wrong number of arguments");
        if (!sp_whole(A[0], 0, ZMAX)) return sp_bad("l", "must be a whole number");
        size_t l_ = (size_t)A[0];
        if (!sp_whole(A[1], -ZMAX, ZMAX)) return sp_bad("m", "must be a whole number");
        ptrdiff_t m_ = (ptrdiff_t)A[1];
        if (!sp_whole(A[4], -2147483648.0, 2147483647.0)) return sp_bad("phase", "must be a whole number");
        int32_t phase_ = (int32_t)A[4];
        double v = 0;
        s = rm_orthopoly_real_spherical_harmonic(l_, m_, (double)A[2], (double)A[3], phase_, &v, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        o[0] = (double)v;
        return sp_out(o, 1, &e);
    }
    case 11: {
        if (na != 3) return sp_bad("arguments", "wrong number of arguments");
        if (!sp_whole(A[0], 0, ZMAX)) return sp_bad("n", "must be a whole number");
        size_t n_ = (size_t)A[0];
        if (!sp_whole(A[1], -ZMAX, ZMAX)) return sp_bad("m", "must be a whole number");
        ptrdiff_t m_ = (ptrdiff_t)A[1];
        double v = 0;
        s = rm_orthopoly_zernike_radial(n_, m_, (double)A[2], &v, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        o[0] = (double)v;
        return sp_out(o, 1, &e);
    }
    case 12: {
        if (na != 3) return sp_bad("arguments", "wrong number of arguments");
        if (!sp_whole(A[0], 0, ZMAX)) return sp_bad("n", "must be a whole number");
        size_t n_ = (size_t)A[0];
        if (!sp_whole(A[1], -ZMAX, ZMAX)) return sp_bad("m", "must be a whole number");
        ptrdiff_t m_ = (ptrdiff_t)A[1];
        double v = 0, d = 0;
        s = rm_orthopoly_zernike_radial_with_derivative(n_, m_, (double)A[2], &v, &d, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        o[0] = (double)v;
        o[1] = (double)d;
        return sp_out(o, 2, &e);
    }
    case 13: {
        if (na != 5) return sp_bad("arguments", "wrong number of arguments");
        if (!sp_whole(A[0], 0, ZMAX)) return sp_bad("n", "must be a whole number");
        size_t n_ = (size_t)A[0];
        if (!sp_whole(A[1], -ZMAX, ZMAX)) return sp_bad("m", "must be a whole number");
        ptrdiff_t m_ = (ptrdiff_t)A[1];
        if (!sp_whole(A[4], -2147483648.0, 2147483647.0)) return sp_bad("norm", "must be a whole number");
        int32_t norm_ = (int32_t)A[4];
        double v = 0;
        s = rm_orthopoly_zernike(n_, m_, (double)A[2], (double)A[3], norm_, &v, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        o[0] = (double)v;
        return sp_out(o, 1, &e);
    }
    case 14: {
        if (na != 5) return sp_bad("arguments", "wrong number of arguments");
        if (!sp_whole(A[0], 0, ZMAX)) return sp_bad("n", "must be a whole number");
        size_t n_ = (size_t)A[0];
        if (!sp_whole(A[1], -ZMAX, ZMAX)) return sp_bad("m", "must be a whole number");
        ptrdiff_t m_ = (ptrdiff_t)A[1];
        if (!sp_whole(A[4], -2147483648.0, 2147483647.0)) return sp_bad("norm", "must be a whole number");
        int32_t norm_ = (int32_t)A[4];
        double v = 0, dx = 0, dy = 0;
        s = rm_orthopoly_zernike_with_gradient(n_, m_, (double)A[2], (double)A[3], norm_, &v, &dx, &dy, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        o[0] = (double)v;
        o[1] = (double)dx;
        o[2] = (double)dy;
        return sp_out(o, 3, &e);
    }
    case 15: {
        if (na != 4) return sp_bad("arguments", "wrong number of arguments");
        size_t nc = (size_t)XLENGTH(v1);
        double *cf = (double *)R_alloc(nc + 1, sizeof(double));
        for (size_t k = 0; k < nc; k++) cf[k] = (double)REAL(v1)[k];
        if (!sp_whole(A[0], -2147483648.0, 2147483647.0)) return sp_bad("order", "must be a whole number");
        int32_t order_ = (int32_t)A[0];
        if (!sp_whole(A[1], -2147483648.0, 2147483647.0)) return sp_bad("norm", "must be a whole number");
        int32_t norm_ = (int32_t)A[1];
        double v = 0;
        s = rm_orthopoly_zernike_wavefront(cf, nc, order_, norm_, (double)A[2], (double)A[3], &v, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        o[0] = (double)v;
        return sp_out(o, 1, &e);
    }
    case 16: {
        if (na != 4) return sp_bad("arguments", "wrong number of arguments");
        size_t nc = (size_t)XLENGTH(v1);
        double *cf = (double *)R_alloc(nc + 1, sizeof(double));
        for (size_t k = 0; k < nc; k++) cf[k] = (double)REAL(v1)[k];
        if (!sp_whole(A[0], -2147483648.0, 2147483647.0)) return sp_bad("order", "must be a whole number");
        int32_t order_ = (int32_t)A[0];
        if (!sp_whole(A[1], -2147483648.0, 2147483647.0)) return sp_bad("norm", "must be a whole number");
        int32_t norm_ = (int32_t)A[1];
        double v = 0, dx = 0, dy = 0;
        s = rm_orthopoly_zernike_wavefront_with_gradient(cf, nc, order_, norm_, (double)A[2], (double)A[3], &v, &dx, &dy, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        o[0] = (double)v;
        o[1] = (double)dx;
        o[2] = (double)dy;
        return sp_out(o, 3, &e);
    }
    case 17: {
        if (na != 2) return sp_bad("arguments", "wrong number of arguments");
        size_t nc = (size_t)XLENGTH(v1);
        double *cf = (double *)R_alloc(nc + 1, sizeof(double));
        for (size_t k = 0; k < nc; k++) cf[k] = (double)REAL(v1)[k];
        if (!sp_whole(A[0], -2147483648.0, 2147483647.0)) return sp_bad("order", "must be a whole number");
        int32_t order_ = (int32_t)A[0];
        if (!sp_whole(A[1], -2147483648.0, 2147483647.0)) return sp_bad("norm", "must be a whole number");
        int32_t norm_ = (int32_t)A[1];
        double v = 0;
        s = rm_orthopoly_zernike_rms(cf, nc, order_, norm_, &v, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        o[0] = (double)v;
        return sp_out(o, 1, &e);
    }
    case 18: {
        if (na != 2) return sp_bad("arguments", "wrong number of arguments");
        size_t nc = (size_t)XLENGTH(v1);
        double *cf = (double *)R_alloc(nc + 1, sizeof(double));
        for (size_t k = 0; k < nc; k++) cf[k] = (double)REAL(v1)[k];
        if (!sp_whole(A[0], -2147483648.0, 2147483647.0)) return sp_bad("order", "must be a whole number");
        int32_t order_ = (int32_t)A[0];
        if (!sp_whole(A[1], -2147483648.0, 2147483647.0)) return sp_bad("norm", "must be a whole number");
        int32_t norm_ = (int32_t)A[1];
        double v = 0;
        s = rm_orthopoly_zernike_rms_total(cf, nc, order_, norm_, &v, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        o[0] = (double)v;
        return sp_out(o, 1, &e);
    }
    case 19: {
        if (na != 3) return sp_bad("arguments", "wrong number of arguments");
        if (!sp_whole(A[0], -2147483648.0, 2147483647.0)) return sp_bad("order", "must be a whole number");
        int32_t order_ = (int32_t)A[0];
        if (!sp_whole(A[1], -2147483648.0, 2147483647.0)) return sp_bad("norm", "must be a whole number");
        int32_t norm_ = (int32_t)A[1];
        if (!sp_whole(A[2], 0, ZMAX)) return sp_bad("ncoeffs", "must be a whole number");
        size_t ncoeffs_ = (size_t)A[2];
        size_t np = (size_t)XLENGTH(v1);
        if (XLENGTH(v2) != (R_xlen_t)np || XLENGTH(v3) != (R_xlen_t)np) return sp_bad("points", "xs, ys and values must have the same length");
        if (ncoeffs_ > 5000) return sp_bad("ncoeffs", "at most 5000 in this call");
        size_t nw = rm_orthopoly_zernike_fit_work_len(ncoeffs_);
        double *xs = (double *)R_alloc(np + 1, sizeof(double)), *ys = (double *)R_alloc(np + 1, sizeof(double));
        double *vs = (double *)R_alloc(np + 1, sizeof(double)), *cs = (double *)R_alloc(ncoeffs_ + 1, sizeof(double));
        double *wk = (double *)R_alloc(nw + 1, sizeof(double));
        for (size_t k = 0; k < np; k++) {
            xs[k] = (double)REAL(v1)[k];
            ys[k] = (double)REAL(v2)[k];
            vs[k] = (double)REAL(v3)[k];
        }
        s = rm_orthopoly_zernike_fit(order_, norm_, xs, ys, vs, np, cs, ncoeffs_, wk, nw, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        SEXP vo = PROTECT(allocVector(REALSXP, (R_xlen_t)ncoeffs_));
        for (size_t k = 0; k < ncoeffs_; k++) REAL(vo)[k] = (double)cs[k];
        SEXP rr = sp_result(0, vo, &e);
        UNPROTECT(1);
        return rr;
    }
    case 20: {
        if (na != 4) return sp_bad("arguments", "wrong number of arguments");
        if (!sp_whole(A[0], 0, ZMAX)) return sp_bad("l", "must be a whole number");
        size_t l_ = (size_t)A[0];
        if (!sp_whole(A[1], 0, ZMAX)) return sp_bad("m", "must be a whole number");
        size_t m_ = (size_t)A[1];
        if (!sp_whole(A[3], -2147483648.0, 2147483647.0)) return sp_bad("phase", "must be a whole number");
        int32_t phase_ = (int32_t)A[3];
        float v = 0;
        s = rm_orthopoly_assoc_legendre_p_f32(l_, m_, (float)A[2], phase_, &v, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        o[0] = (double)v;
        return sp_out(o, 1, &e);
    }
    case 21: {
        if (na != 4) return sp_bad("arguments", "wrong number of arguments");
        if (!sp_whole(A[0], 0, ZMAX)) return sp_bad("l", "must be a whole number");
        size_t l_ = (size_t)A[0];
        if (!sp_whole(A[1], 0, ZMAX)) return sp_bad("m", "must be a whole number");
        size_t m_ = (size_t)A[1];
        if (!sp_whole(A[3], -2147483648.0, 2147483647.0)) return sp_bad("phase", "must be a whole number");
        int32_t phase_ = (int32_t)A[3];
        float v = 0, d = 0;
        s = rm_orthopoly_assoc_legendre_p_with_dtheta_f32(l_, m_, (float)A[2], phase_, &v, &d, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        o[0] = (double)v;
        o[1] = (double)d;
        return sp_out(o, 2, &e);
    }
    case 22: {
        if (na != 3) return sp_bad("arguments", "wrong number of arguments");
        if (!sp_whole(A[0], 0, ZMAX)) return sp_bad("lmax", "must be a whole number");
        size_t lmax_ = (size_t)A[0];
        if (!sp_whole(A[2], -2147483648.0, 2147483647.0)) return sp_bad("phase", "must be a whole number");
        int32_t phase_ = (int32_t)A[2];
        if (A[0] > 200.0) return sp_bad("lmax", "at most 200 in this call");
        size_t len = (lmax_ + 1) * (lmax_ + 2) / 2;
        float *t = (float *)R_alloc(len, sizeof(float));
        s = rm_orthopoly_assoc_legendre_p_all_f32(lmax_, (float)A[1], phase_, t, len, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        SEXP vo = PROTECT(allocVector(REALSXP, (R_xlen_t)len));
        for (size_t k = 0; k < len; k++) REAL(vo)[k] = (double)t[k];
        SEXP rr = sp_result(0, vo, &e);
        UNPROTECT(1);
        return rr;
    }
    case 23: {
        if (na != 4) return sp_bad("arguments", "wrong number of arguments");
        if (!sp_whole(A[0], 0, ZMAX)) return sp_bad("l", "must be a whole number");
        size_t l_ = (size_t)A[0];
        if (!sp_whole(A[1], 0, ZMAX)) return sp_bad("m", "must be a whole number");
        size_t m_ = (size_t)A[1];
        if (!sp_whole(A[3], -2147483648.0, 2147483647.0)) return sp_bad("phase", "must be a whole number");
        int32_t phase_ = (int32_t)A[3];
        float v = 0;
        s = rm_orthopoly_assoc_legendre_p_orthonormal_f32(l_, m_, (float)A[2], phase_, &v, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        o[0] = (double)v;
        return sp_out(o, 1, &e);
    }
    case 24: {
        if (na != 4) return sp_bad("arguments", "wrong number of arguments");
        if (!sp_whole(A[0], 0, ZMAX)) return sp_bad("l", "must be a whole number");
        size_t l_ = (size_t)A[0];
        if (!sp_whole(A[1], 0, ZMAX)) return sp_bad("m", "must be a whole number");
        size_t m_ = (size_t)A[1];
        if (!sp_whole(A[3], -2147483648.0, 2147483647.0)) return sp_bad("phase", "must be a whole number");
        int32_t phase_ = (int32_t)A[3];
        float v = 0, d = 0;
        s = rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta_f32(l_, m_, (float)A[2], phase_, &v, &d, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        o[0] = (double)v;
        o[1] = (double)d;
        return sp_out(o, 2, &e);
    }
    case 25: {
        if (na != 3) return sp_bad("arguments", "wrong number of arguments");
        if (!sp_whole(A[0], 0, ZMAX)) return sp_bad("lmax", "must be a whole number");
        size_t lmax_ = (size_t)A[0];
        if (!sp_whole(A[2], -2147483648.0, 2147483647.0)) return sp_bad("phase", "must be a whole number");
        int32_t phase_ = (int32_t)A[2];
        if (A[0] > 200.0) return sp_bad("lmax", "at most 200 in this call");
        size_t len = (lmax_ + 1) * (lmax_ + 2) / 2;
        float *t = (float *)R_alloc(len, sizeof(float));
        s = rm_orthopoly_assoc_legendre_p_orthonormal_all_f32(lmax_, (float)A[1], phase_, t, len, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        SEXP vo = PROTECT(allocVector(REALSXP, (R_xlen_t)len));
        for (size_t k = 0; k < len; k++) REAL(vo)[k] = (double)t[k];
        SEXP rr = sp_result(0, vo, &e);
        UNPROTECT(1);
        return rr;
    }
    case 26: {
        if (na != 4) return sp_bad("arguments", "wrong number of arguments");
        if (!sp_whole(A[0], 0, ZMAX)) return sp_bad("l", "must be a whole number");
        size_t l_ = (size_t)A[0];
        if (!sp_whole(A[1], 0, ZMAX)) return sp_bad("m", "must be a whole number");
        size_t m_ = (size_t)A[1];
        if (!sp_whole(A[3], -2147483648.0, 2147483647.0)) return sp_bad("phase", "must be a whole number");
        int32_t phase_ = (int32_t)A[3];
        float v = 0;
        s = rm_orthopoly_assoc_legendre_p_schmidt_f32(l_, m_, (float)A[2], phase_, &v, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        o[0] = (double)v;
        return sp_out(o, 1, &e);
    }
    case 27: {
        if (na != 4) return sp_bad("arguments", "wrong number of arguments");
        if (!sp_whole(A[0], 0, ZMAX)) return sp_bad("l", "must be a whole number");
        size_t l_ = (size_t)A[0];
        if (!sp_whole(A[1], 0, ZMAX)) return sp_bad("m", "must be a whole number");
        size_t m_ = (size_t)A[1];
        if (!sp_whole(A[3], -2147483648.0, 2147483647.0)) return sp_bad("phase", "must be a whole number");
        int32_t phase_ = (int32_t)A[3];
        float v = 0, d = 0;
        s = rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta_f32(l_, m_, (float)A[2], phase_, &v, &d, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        o[0] = (double)v;
        o[1] = (double)d;
        return sp_out(o, 2, &e);
    }
    case 28: {
        if (na != 3) return sp_bad("arguments", "wrong number of arguments");
        if (!sp_whole(A[0], 0, ZMAX)) return sp_bad("lmax", "must be a whole number");
        size_t lmax_ = (size_t)A[0];
        if (!sp_whole(A[2], -2147483648.0, 2147483647.0)) return sp_bad("phase", "must be a whole number");
        int32_t phase_ = (int32_t)A[2];
        if (A[0] > 200.0) return sp_bad("lmax", "at most 200 in this call");
        size_t len = (lmax_ + 1) * (lmax_ + 2) / 2;
        float *t = (float *)R_alloc(len, sizeof(float));
        s = rm_orthopoly_assoc_legendre_p_schmidt_all_f32(lmax_, (float)A[1], phase_, t, len, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        SEXP vo = PROTECT(allocVector(REALSXP, (R_xlen_t)len));
        for (size_t k = 0; k < len; k++) REAL(vo)[k] = (double)t[k];
        SEXP rr = sp_result(0, vo, &e);
        UNPROTECT(1);
        return rr;
    }
    case 29: {
        if (na != 5) return sp_bad("arguments", "wrong number of arguments");
        if (!sp_whole(A[0], 0, ZMAX)) return sp_bad("l", "must be a whole number");
        size_t l_ = (size_t)A[0];
        if (!sp_whole(A[1], -ZMAX, ZMAX)) return sp_bad("m", "must be a whole number");
        ptrdiff_t m_ = (ptrdiff_t)A[1];
        if (!sp_whole(A[4], -2147483648.0, 2147483647.0)) return sp_bad("phase", "must be a whole number");
        int32_t phase_ = (int32_t)A[4];
        float re = 0, im = 0;
        s = rm_orthopoly_complex_spherical_harmonic_f32(l_, m_, (float)A[2], (float)A[3], phase_, &re, &im, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        o[0] = (double)re;
        o[1] = (double)im;
        return sp_out(o, 2, &e);
    }
    case 30: {
        if (na != 5) return sp_bad("arguments", "wrong number of arguments");
        if (!sp_whole(A[0], 0, ZMAX)) return sp_bad("l", "must be a whole number");
        size_t l_ = (size_t)A[0];
        if (!sp_whole(A[1], -ZMAX, ZMAX)) return sp_bad("m", "must be a whole number");
        ptrdiff_t m_ = (ptrdiff_t)A[1];
        if (!sp_whole(A[4], -2147483648.0, 2147483647.0)) return sp_bad("phase", "must be a whole number");
        int32_t phase_ = (int32_t)A[4];
        float v = 0;
        s = rm_orthopoly_real_spherical_harmonic_f32(l_, m_, (float)A[2], (float)A[3], phase_, &v, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        o[0] = (double)v;
        return sp_out(o, 1, &e);
    }
    case 31: {
        if (na != 3) return sp_bad("arguments", "wrong number of arguments");
        if (!sp_whole(A[0], 0, ZMAX)) return sp_bad("n", "must be a whole number");
        size_t n_ = (size_t)A[0];
        if (!sp_whole(A[1], -ZMAX, ZMAX)) return sp_bad("m", "must be a whole number");
        ptrdiff_t m_ = (ptrdiff_t)A[1];
        float v = 0;
        s = rm_orthopoly_zernike_radial_f32(n_, m_, (float)A[2], &v, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        o[0] = (double)v;
        return sp_out(o, 1, &e);
    }
    case 32: {
        if (na != 3) return sp_bad("arguments", "wrong number of arguments");
        if (!sp_whole(A[0], 0, ZMAX)) return sp_bad("n", "must be a whole number");
        size_t n_ = (size_t)A[0];
        if (!sp_whole(A[1], -ZMAX, ZMAX)) return sp_bad("m", "must be a whole number");
        ptrdiff_t m_ = (ptrdiff_t)A[1];
        float v = 0, d = 0;
        s = rm_orthopoly_zernike_radial_with_derivative_f32(n_, m_, (float)A[2], &v, &d, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        o[0] = (double)v;
        o[1] = (double)d;
        return sp_out(o, 2, &e);
    }
    case 33: {
        if (na != 5) return sp_bad("arguments", "wrong number of arguments");
        if (!sp_whole(A[0], 0, ZMAX)) return sp_bad("n", "must be a whole number");
        size_t n_ = (size_t)A[0];
        if (!sp_whole(A[1], -ZMAX, ZMAX)) return sp_bad("m", "must be a whole number");
        ptrdiff_t m_ = (ptrdiff_t)A[1];
        if (!sp_whole(A[4], -2147483648.0, 2147483647.0)) return sp_bad("norm", "must be a whole number");
        int32_t norm_ = (int32_t)A[4];
        float v = 0;
        s = rm_orthopoly_zernike_f32(n_, m_, (float)A[2], (float)A[3], norm_, &v, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        o[0] = (double)v;
        return sp_out(o, 1, &e);
    }
    case 34: {
        if (na != 5) return sp_bad("arguments", "wrong number of arguments");
        if (!sp_whole(A[0], 0, ZMAX)) return sp_bad("n", "must be a whole number");
        size_t n_ = (size_t)A[0];
        if (!sp_whole(A[1], -ZMAX, ZMAX)) return sp_bad("m", "must be a whole number");
        ptrdiff_t m_ = (ptrdiff_t)A[1];
        if (!sp_whole(A[4], -2147483648.0, 2147483647.0)) return sp_bad("norm", "must be a whole number");
        int32_t norm_ = (int32_t)A[4];
        float v = 0, dx = 0, dy = 0;
        s = rm_orthopoly_zernike_with_gradient_f32(n_, m_, (float)A[2], (float)A[3], norm_, &v, &dx, &dy, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        o[0] = (double)v;
        o[1] = (double)dx;
        o[2] = (double)dy;
        return sp_out(o, 3, &e);
    }
    case 35: {
        if (na != 4) return sp_bad("arguments", "wrong number of arguments");
        size_t nc = (size_t)XLENGTH(v1);
        float *cf = (float *)R_alloc(nc + 1, sizeof(float));
        for (size_t k = 0; k < nc; k++) cf[k] = (float)REAL(v1)[k];
        if (!sp_whole(A[0], -2147483648.0, 2147483647.0)) return sp_bad("order", "must be a whole number");
        int32_t order_ = (int32_t)A[0];
        if (!sp_whole(A[1], -2147483648.0, 2147483647.0)) return sp_bad("norm", "must be a whole number");
        int32_t norm_ = (int32_t)A[1];
        float v = 0;
        s = rm_orthopoly_zernike_wavefront_f32(cf, nc, order_, norm_, (float)A[2], (float)A[3], &v, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        o[0] = (double)v;
        return sp_out(o, 1, &e);
    }
    case 36: {
        if (na != 4) return sp_bad("arguments", "wrong number of arguments");
        size_t nc = (size_t)XLENGTH(v1);
        float *cf = (float *)R_alloc(nc + 1, sizeof(float));
        for (size_t k = 0; k < nc; k++) cf[k] = (float)REAL(v1)[k];
        if (!sp_whole(A[0], -2147483648.0, 2147483647.0)) return sp_bad("order", "must be a whole number");
        int32_t order_ = (int32_t)A[0];
        if (!sp_whole(A[1], -2147483648.0, 2147483647.0)) return sp_bad("norm", "must be a whole number");
        int32_t norm_ = (int32_t)A[1];
        float v = 0, dx = 0, dy = 0;
        s = rm_orthopoly_zernike_wavefront_with_gradient_f32(cf, nc, order_, norm_, (float)A[2], (float)A[3], &v, &dx, &dy, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        o[0] = (double)v;
        o[1] = (double)dx;
        o[2] = (double)dy;
        return sp_out(o, 3, &e);
    }
    case 37: {
        if (na != 2) return sp_bad("arguments", "wrong number of arguments");
        size_t nc = (size_t)XLENGTH(v1);
        float *cf = (float *)R_alloc(nc + 1, sizeof(float));
        for (size_t k = 0; k < nc; k++) cf[k] = (float)REAL(v1)[k];
        if (!sp_whole(A[0], -2147483648.0, 2147483647.0)) return sp_bad("order", "must be a whole number");
        int32_t order_ = (int32_t)A[0];
        if (!sp_whole(A[1], -2147483648.0, 2147483647.0)) return sp_bad("norm", "must be a whole number");
        int32_t norm_ = (int32_t)A[1];
        float v = 0;
        s = rm_orthopoly_zernike_rms_f32(cf, nc, order_, norm_, &v, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        o[0] = (double)v;
        return sp_out(o, 1, &e);
    }
    case 38: {
        if (na != 2) return sp_bad("arguments", "wrong number of arguments");
        size_t nc = (size_t)XLENGTH(v1);
        float *cf = (float *)R_alloc(nc + 1, sizeof(float));
        for (size_t k = 0; k < nc; k++) cf[k] = (float)REAL(v1)[k];
        if (!sp_whole(A[0], -2147483648.0, 2147483647.0)) return sp_bad("order", "must be a whole number");
        int32_t order_ = (int32_t)A[0];
        if (!sp_whole(A[1], -2147483648.0, 2147483647.0)) return sp_bad("norm", "must be a whole number");
        int32_t norm_ = (int32_t)A[1];
        float v = 0;
        s = rm_orthopoly_zernike_rms_total_f32(cf, nc, order_, norm_, &v, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        o[0] = (double)v;
        return sp_out(o, 1, &e);
    }
    case 39: {
        if (na != 3) return sp_bad("arguments", "wrong number of arguments");
        if (!sp_whole(A[0], -2147483648.0, 2147483647.0)) return sp_bad("order", "must be a whole number");
        int32_t order_ = (int32_t)A[0];
        if (!sp_whole(A[1], -2147483648.0, 2147483647.0)) return sp_bad("norm", "must be a whole number");
        int32_t norm_ = (int32_t)A[1];
        if (!sp_whole(A[2], 0, ZMAX)) return sp_bad("ncoeffs", "must be a whole number");
        size_t ncoeffs_ = (size_t)A[2];
        size_t np = (size_t)XLENGTH(v1);
        if (XLENGTH(v2) != (R_xlen_t)np || XLENGTH(v3) != (R_xlen_t)np) return sp_bad("points", "xs, ys and values must have the same length");
        if (ncoeffs_ > 5000) return sp_bad("ncoeffs", "at most 5000 in this call");
        size_t nw = rm_orthopoly_zernike_fit_work_len(ncoeffs_);
        float *xs = (float *)R_alloc(np + 1, sizeof(float)), *ys = (float *)R_alloc(np + 1, sizeof(float));
        float *vs = (float *)R_alloc(np + 1, sizeof(float)), *cs = (float *)R_alloc(ncoeffs_ + 1, sizeof(float));
        float *wk = (float *)R_alloc(nw + 1, sizeof(float));
        for (size_t k = 0; k < np; k++) {
            xs[k] = (float)REAL(v1)[k];
            ys[k] = (float)REAL(v2)[k];
            vs[k] = (float)REAL(v3)[k];
        }
        s = rm_orthopoly_zernike_fit_f32(order_, norm_, xs, ys, vs, np, cs, ncoeffs_, wk, nw, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        SEXP vo = PROTECT(allocVector(REALSXP, (R_xlen_t)ncoeffs_));
        for (size_t k = 0; k < ncoeffs_; k++) REAL(vo)[k] = (double)cs[k];
        SEXP rr = sp_result(0, vo, &e);
        UNPROTECT(1);
        return rr;
    }
    case 40: {
        if (na != 1) return sp_bad("arguments", "wrong number of arguments");
        if (!sp_whole(A[0], 0, ZMAX)) return sp_bad("j", "must be a whole number");
        size_t j_ = (size_t)A[0];
        size_t n = 0;
        ptrdiff_t m = 0;
        s = rm_orthopoly_zernike_osa_to_nm(j_, &n, &m, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        o[0] = (double)n;
        o[1] = (double)m;
        return sp_out(o, 2, &e);
    }
    case 41: {
        if (na != 1) return sp_bad("arguments", "wrong number of arguments");
        if (!sp_whole(A[0], 0, ZMAX)) return sp_bad("j", "must be a whole number");
        size_t j_ = (size_t)A[0];
        size_t n = 0;
        ptrdiff_t m = 0;
        s = rm_orthopoly_zernike_noll_to_nm(j_, &n, &m, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        o[0] = (double)n;
        o[1] = (double)m;
        return sp_out(o, 2, &e);
    }
    case 42: {
        if (na != 2) return sp_bad("arguments", "wrong number of arguments");
        if (!sp_whole(A[0], 0, ZMAX)) return sp_bad("n", "must be a whole number");
        size_t n_ = (size_t)A[0];
        if (!sp_whole(A[1], -ZMAX, ZMAX)) return sp_bad("m", "must be a whole number");
        ptrdiff_t m_ = (ptrdiff_t)A[1];
        size_t j = 0;
        s = rm_orthopoly_zernike_nm_to_osa(n_, m_, &j, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        o[0] = (double)j;
        return sp_out(o, 1, &e);
    }
    case 43: {
        if (na != 2) return sp_bad("arguments", "wrong number of arguments");
        if (!sp_whole(A[0], 0, ZMAX)) return sp_bad("n", "must be a whole number");
        size_t n_ = (size_t)A[0];
        if (!sp_whole(A[1], -ZMAX, ZMAX)) return sp_bad("m", "must be a whole number");
        ptrdiff_t m_ = (ptrdiff_t)A[1];
        size_t j = 0;
        s = rm_orthopoly_zernike_nm_to_noll(n_, m_, &j, &e);
        if (s != 0) return sp_result(s, R_NilValue, &e);
        o[0] = (double)j;
        return sp_out(o, 1, &e);
    }
    case 44: {
        if (na != 1) return sp_bad("arguments", "wrong number of arguments");
        if (!sp_whole(A[0], 0, ZMAX)) return sp_bad("ncoeffs", "must be a whole number");
        size_t ncoeffs_ = (size_t)A[0];
        o[0] = (double)rm_orthopoly_zernike_fit_work_len(ncoeffs_);
        return sp_out(o, 1, &e);
    }
    default:
        return sp_bad("id", "unknown call");
    }
}
