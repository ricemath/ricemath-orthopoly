/* Precision-generic part of the measured C99 harness; included once per precision by measured.c.
 * Needs: T (real type), M (measured), MO (measured out), PO (pair out), SUF (call suffix text
 * macro P(name) building the exported name), EPS (tolerance for std_dev against reference). */

typedef void (*P(vf))(void);
typedef int32_t (*P(prop))(size_t, const T *, const T *, const T *, T *, T *, uint32_t *, T *, rm_orthopoly_error *);

typedef struct P(entry) {
    const char *name;
    int nin;
    P(vf) val_u;
    P(vf) der_u;
    P(prop) val_p;
    P(prop) der_p;
    P(vf) plain_val;
    P(vf) plain_der;
} P(entry);

#define E(nm, n, sfx) E_(nm, n, sfx)
#define E_(nm, n, sfx)                                                                         \
    {#nm, n, (P(vf))rm_orthopoly_##nm##sfx##_u, (P(vf))rm_orthopoly_##nm##_with_derivative##sfx##_u, \
     rm_orthopoly_##nm##_propagate##sfx, rm_orthopoly_##nm##_with_derivative_propagate##sfx,   \
     (P(vf))rm_orthopoly_##nm##sfx, (P(vf))rm_orthopoly_##nm##_with_derivative##sfx}

static const P(entry) P(table)[9] = {
    E(chebyshev_t, 1, SFX), E(chebyshev_u, 1, SFX), E(legendre_p, 1, SFX), E(hermite_h, 1, SFX),
    E(hermite_he, 1, SFX), E(laguerre_l, 1, SFX), E(gegenbauer_c, 2, SFX), E(gen_laguerre_l, 2, SFX),
    E(jacobi_p, 3, SFX),
};
#undef E
#undef E_

/* Calls the measured form of entry e (der selects the pair form); out points to MO or PO. */
static int P(call_u)(const P(entry) *e, int der, size_t n, const T *v, const T *u, void *out, rm_orthopoly_error *d) {
    M m[3];
    int k;
    for (k = 0; k < e->nin; k++) {
        m[k].value = v[k];
        m[k].std_dev = u[k];
    }
    if (der == 0) {
        if (e->nin == 1) { return ((int32_t (*)(size_t, M, MO *, rm_orthopoly_error *))e->val_u)(n, m[0], (MO *)out, d); }
        if (e->nin == 2) { return ((int32_t (*)(size_t, M, M, MO *, rm_orthopoly_error *))e->val_u)(n, m[0], m[1], (MO *)out, d); }
        return ((int32_t (*)(size_t, M, M, M, MO *, rm_orthopoly_error *))e->val_u)(n, m[0], m[1], m[2], (MO *)out, d);
    }
    if (e->nin == 1) { return ((int32_t (*)(size_t, M, PO *, rm_orthopoly_error *))e->der_u)(n, m[0], (PO *)out, d); }
    if (e->nin == 2) { return ((int32_t (*)(size_t, M, M, PO *, rm_orthopoly_error *))e->der_u)(n, m[0], m[1], (PO *)out, d); }
    return ((int32_t (*)(size_t, M, M, M, PO *, rm_orthopoly_error *))e->der_u)(n, m[0], m[1], m[2], (PO *)out, d);
}

static int P(call_plain)(const P(entry) *e, int der, size_t n, const T *v, T *out, rm_orthopoly_error *d) {
    P(vf) f = der != 0 ? e->plain_der : e->plain_val;
    T *o2 = out + 1;
    if (der == 0) {
        if (e->nin == 1) { return ((int32_t (*)(size_t, T, T *, rm_orthopoly_error *))f)(n, v[0], out, d); }
        if (e->nin == 2) { return ((int32_t (*)(size_t, T, T, T *, rm_orthopoly_error *))f)(n, v[0], v[1], out, d); }
        return ((int32_t (*)(size_t, T, T, T, T *, rm_orthopoly_error *))f)(n, v[0], v[1], v[2], out, d);
    }
    if (e->nin == 1) { return ((int32_t (*)(size_t, T, T *, T *, rm_orthopoly_error *))f)(n, v[0], out, o2, d); }
    if (e->nin == 2) { return ((int32_t (*)(size_t, T, T, T *, T *, rm_orthopoly_error *))f)(n, v[0], v[1], out, o2, d); }
    return ((int32_t (*)(size_t, T, T, T, T *, T *, rm_orthopoly_error *))f)(n, v[0], v[1], v[2], out, o2, d);
}

static int P(find)(const char *name) {
    int i = 0;
    while (i < 9 && strcmp(P(table)[i].name, name) != 0) {
        i++;
    }
    return i;
}

static void P(replay_row)(char **fld) {
    double din[3] = {0, 0, 0};
    double want[3] = {0, 0, 0};
    T in[3] = {0, 0, 0};
    T u[3] = {0, 0, 0};
    T pg[6] = {0, 0, 0, 0, 0, 0};
    T pv[2] = {0, 0}, ps[2] = {0, 0}, plainv[2] = {0, 0};
    uint32_t pn[2] = {0, 0};
    PO out;
    rm_orthopoly_error d;
    int i;
    int der = strcmp(fld[1], "deriv") == 0;
    size_t n = order_of(fld[2]);
    int nin, k, st_p, st_u, st_plain;
    const MO *o;
    /* recurrence_* rows replay in Rust only: the C header has no recurrence_coefficients export. */
    if (strncmp(fld[0], "recurrence_", 11) == 0) {
        return;
    }
    i = P(find)(fld[0]);
    if (i == 9) {
        failures++;
        return;
    }
    nin = parse_list(fld[3], din);
    parse_list(fld[4], want);
    for (k = 0; k < nin; k++) {
        in[k] = (T)din[k];
        u[k] = (T)(1e-3 * (k + 1));
    }
    st_p = P(table)[i].der_p(n, in, u, NULL, pv, ps, pn, pg, &d);
    st_u = P(call_u)(&P(table)[i], 1, n, in, u, &out, &d);
    st_plain = P(call_plain)(&P(table)[i], 1, n, in, plainv, &d);
    CHECK(st_u == st_p);
    if (st_p != 0) {
        return; /* overflow or a limit: the error path is covered by the failure scenario */
    }
    CHECK(st_plain == 0);
    o = der != 0 ? &out.derivative : &out.value;
    CHECK(BITS(o->value) == BITS(plainv[der]));
    CHECK(BITS(o->std_dev) == BITS(ps[der]) && o->note == pn[der] && o->reserved == 0);
    CHECK(BITS(out.value.value) == BITS(plainv[0]));
    if (der == 0) {
        T one[2] = {0, 0};
        MO single;
        CHECK(P(call_u)(&P(table)[i], 0, n, in, u, &single, &d) == 0);
        CHECK(P(call_plain)(&P(table)[i], 0, n, in, one, &d) == 0);
        CHECK(BITS(single.value) == BITS(one[0]) && BITS(single.value) == BITS(out.value.value));
        CHECK(BITS(single.std_dev) == BITS(out.value.std_dev) && single.note == out.value.note);
    }
    if (sizeof(T) == sizeof(double)) {
        double var = 0.0;
        for (k = 0; k < nin; k++) {
            CHECK(close_to((double)pg[(der != 0 ? nin : 0) + k], want[k]));
            var += want[k] * want[k] * (double)u[k] * (double)u[k];
        }
        CHECK(fabs((double)o->std_dev - sqrt(var)) <= EPS * fmax(sqrt(var), 1e-3));
    }
}

static long P(replay)(const char *path) {
    FILE *f = fopen(path, "r");
    char line[1024];
    char *fld[5] = {NULL, NULL, NULL, NULL, NULL};
    long rows = 0;
    if (f == NULL) {
        failures++;
        return 0;
    }
    while (fgets(line, sizeof line, f) != NULL) {
        char *nl = strpbrk(line, "\r\n");
        if (nl != NULL) {
            *nl = '\0';
        }
        if (line[0] != '#' && split_tabs(line, fld) >= 5) {
            P(replay_row)(fld);
            rows++;
        }
    }
    fclose(f);
    return rows;
}

static void P(warnings)(void) {
    const T v[2] = {(T)-0.995, (T)0.3};
    T u[2] = {(T)3e-3, (T)1e-3};
    const T ex[2] = {(T)0, (T)0};
    MO o;
    PO po;
    rm_orthopoly_error d;
    /* a valid range crossing warns with status zero and the note names input 1 */
    CHECK(GEN_LAG_U((size_t)3, (M){v[0], u[0]}, (M){v[1], u[1]}, &o, &d) == 0);
    CHECK(o.note == (RM_ORTHOPOLY_NOTE_NEAR_LIMIT | (1u << 8)));
    CHECK(strstr(rm_orthopoly_note_text(o.note), "near_limit") != NULL);
    CHECK(o.std_dev > 0 && o.reserved == 0);
    /* exact inputs: zero deviation, no note */
    CHECK(GEN_LAG_U((size_t)3, (M){(T)0.5, ex[0]}, (M){(T)0.3, ex[1]}, &o, &d) == 0);
    CHECK(o.std_dev == 0 && o.note == 0);
    CHECK(HERMITE_DER_U((size_t)5, (M){(T)0.3, (T)0}, &po, &d) == 0);
    CHECK(po.value.std_dev == 0 && po.derivative.std_dev == 0 && po.value.note == 0 && po.derivative.note == 0);
    /* a second-input position is encoded as 256 times its one-based index */
    CHECK(JACOBI_U((size_t)3, (M){(T)-0.995, (T)3e-3}, (M){(T)0.5, u[1]}, (M){(T)0.3, (T)0.01}, &o, &d) == 0);
    CHECK(o.note == (RM_ORTHOPOLY_NOTE_NEAR_LIMIT | (1u << 8)));
}

static void P(partial_and_failures)(void) {
    rm_orthopoly_error d;
    PO po, keep;
    MO o, okeep;
    M ok = {(T)0.3, (T)1e-3};
    M bad[3];
    int k, found = 0;
    size_t n;
    /* search for a partly unavailable pair: status zero, NaN in one field only */
    for (n = 4; n < 2000 && found == 0; n++) {
        T xs = (T)(n % 4 == 0 ? 2.0 : n % 4 == 1 ? 6.0 : n % 4 == 2 ? 20.0 : 60.0);
        if (HERMITE_DER_U(n, (M){xs, (T)1e-3}, &po, &d) == 0) {
            int a = (po.value.note & 0xff) == RM_ORTHOPOLY_NOTE_UNAVAILABLE;
            int b = (po.derivative.note & 0xff) == RM_ORTHOPOLY_NOTE_UNAVAILABLE;
            if (a != b) {
                found = 1;
                CHECK(a != 0 ? (po.value.value != po.value.value && po.value.std_dev != po.value.std_dev)
                             : (po.derivative.value != po.derivative.value && po.derivative.std_dev != po.derivative.std_dev));
                CHECK(a != 0 ? (po.derivative.std_dev == po.derivative.std_dev) : (po.value.std_dev == po.value.std_dev));
            }
        }
    }
    CHECK(found == 1 || sizeof(T) == sizeof(float));
    /* sentinel outputs stay byte-for-byte unchanged on every failure */
    memset(&okeep, 0xA5, sizeof okeep);
    memset(&keep, 0xA5, sizeof keep);
    o = okeep;
    po = keep;
    CHECK(HERMITE_U((size_t)3, ok, NULL, &d) == RM_ORTHOPOLY_NULL_POINTER);
    bad[0].value = bad[1].value = bad[2].value = (T)0.3;
    bad[0].std_dev = (T)-1.0;
    bad[1].std_dev = (T)INFINITY;
    bad[2].std_dev = (T)NAN;
    for (k = 0; k < 3; k++) {
        CHECK(HERMITE_U((size_t)3, bad[k], &o, &d) == RM_ORTHOPOLY_BAD_STD_DEV);
        CHECK(strcmp(d.name, "std_dev") == 0 && d.status == RM_ORTHOPOLY_BAD_STD_DEV);
        CHECK(HERMITE_DER_U((size_t)3, bad[k], &po, &d) == RM_ORTHOPOLY_BAD_STD_DEV);
    }
    CHECK(GEN_LAG_U((size_t)3, (M){(T)-1.0, (T)1e-3}, ok, &o, &d) == RM_ORTHOPOLY_INVALID_INPUT);
    CHECK(HERMITE_U((size_t)-1, ok, &o, &d) == RM_ORTHOPOLY_ORDER_TOO_LARGE);
    CHECK(HERMITE_DER_U((size_t)100, (M){(T)1e30, (T)1.0}, &po, &d) == RM_ORTHOPOLY_UNAVAILABLE);
    CHECK(memcmp(&o, &okeep, sizeof o) == 0);
    CHECK(memcmp(&po, &keep, sizeof po) == 0);
}

typedef struct P(job) { int id; int bad; long fails; } P(job);

static void *P(worker)(void *arg) {
    P(job) *j = (P(job) *)arg;
    int r;
    for (r = 0; r < 300; r++) {
        rm_orthopoly_error d;
        MO o, ref;
        PO po;
        M x = {(T)(0.1 * (j->id + 1)), (T)1e-3};
        int st = HERMITE_U((size_t)(5 + j->id), x, &o, &d);
        if (j->bad != 0) {
            M b = x;
            b.std_dev = (T)-1.0;
            if (HERMITE_U((size_t)(5 + j->id), b, &o, &d) != RM_ORTHOPOLY_BAD_STD_DEV || strcmp(d.name, "std_dev") != 0) {
                j->fails++;
            }
        }
        if (st != 0 || HERMITE_DER_U((size_t)(5 + j->id), x, &po, &d) != 0) {
            j->fails++;
            continue;
        }
        if (BITS(po.value.value) != BITS(o.value) || BITS(po.value.std_dev) != BITS(o.std_dev)) {
            j->fails++;
        }
        if (r == 0) {
            ref = o;
        } else if (memcmp(&ref, &o, sizeof o) != 0) {
            j->fails++;
        }
        if (strstr(rm_orthopoly_note_text(RM_ORTHOPOLY_NOTE_NEAR_LIMIT | (((unsigned)j->id % 3 + 1) << 8)), "near_limit: input") == NULL) {
            j->fails++;
        }
    }
    return NULL;
}

static void P(threads)(void) {
    pthread_t th[4];
    P(job) jobs[4];
    int k;
    for (k = 0; k < 4; k++) {
        jobs[k].id = k;
        jobs[k].bad = k % 2;
        jobs[k].fails = 0;
        CHECK(pthread_create(&th[k], NULL, P(worker), &jobs[k]) == 0);
    }
    for (k = 0; k < 4; k++) {
        pthread_join(th[k], NULL);
        CHECK(jobs[k].fails == 0);
    }
}
