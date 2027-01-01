/* Replay generated inputs through both the C ABI and Excel ABI, with exact output bits. */
static void gap_replay_result(HMODULE dll, const char *name, const char *sig, const double *d, const double *expected, size_t n, int column, int32_t status) {
    char proc[96]; (void)snprintf(proc, sizeof proc, "xll_%s", name);
    FARPROC symbol = GetProcAddress(dll, proc);
    check(symbol != NULL); if (symbol == NULL) { return; }
    XLOPER12 *q[MAXR] = {0}; const XLOPER12 *out = call_udf(symbol, sig, d, q);
    if (status == 0) { check_result(out, expected, n, column); }
    else { check(out != NULL); if (out != NULL) { check(replay_error(out, status)); } }
}
static void gap_assoc_row(HMODULE dll, const char *kind, double *d) {
    static const char *const names[] = {"assoc_legendre_p", "assoc_legendre_p_orthonormal", "assoc_legendre_p_schmidt"};
    static int32_t (*const single[])(size_t, size_t, double, int32_t, double *, rm_orthopoly_error *) = {
        rm_orthopoly_assoc_legendre_p, rm_orthopoly_assoc_legendre_p_orthonormal, rm_orthopoly_assoc_legendre_p_schmidt};
    static int32_t (*const pair[])(size_t, size_t, double, int32_t, double *, double *, rm_orthopoly_error *) = {
        rm_orthopoly_assoc_legendre_p_with_dtheta, rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta, rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta};
    static int32_t (*const all[])(size_t, double, int32_t, double *, size_t, rm_orthopoly_error *) = {
        rm_orthopoly_assoc_legendre_p_all, rm_orthopoly_assoc_legendre_p_orthonormal_all, rm_orthopoly_assoc_legendre_p_schmidt_all};
    for (size_t i = 0; i < 3; ++i) {
        char name[96]; double e[MAXC]; size_t l = (size_t)d[0]; size_t m = (size_t)d[1];
        if (strcmp(kind, "val") == 0) {
            int32_t status = single[i](l, m, d[2], 0, e, NULL);
            gap_replay_result(dll, names[i], "BBBB", d, e, 1, 0, status);
            size_t n = (l + 1) * (l + 2) / 2;
            if (n <= MAXC) {
                (void)snprintf(name, sizeof name, "%s_all", names[i]);
                const double a[MAXR] = {d[0], d[2], 0}; status = all[i](l, d[2], 0, e, n, NULL);
                gap_replay_result(dll, name, "BBB", a, e, n, 1, status);
            }
        } else {
            (void)snprintf(name, sizeof name, "%s_with_dtheta", names[i]);
            int32_t status = pair[i](l, m, d[2], 0, e, e + 1, NULL);
            gap_replay_result(dll, name, "BBBB", d, e, 2, 0, status);
        }
    }
}
static void gap_zernike_row(HMODULE dll, const char *kind, double *d) {
    double e[3]; size_t n = (size_t)d[0]; ptrdiff_t m = (ptrdiff_t)d[1];
    if (strcmp(kind, "rad") == 0) {
        int32_t status = rm_orthopoly_zernike_radial(n, m, d[2], e, NULL);
        gap_replay_result(dll, "zernike_radial", "BBB", d, e, 1, 0, status);
        status = rm_orthopoly_zernike_radial_with_derivative(n, m, d[2], e, e + 1, NULL);
        gap_replay_result(dll, "zernike_radial_with_derivative", "BBB", d, e, 2, 0, status);
    } else if (strcmp(kind, "xy") == 0) {
        for (int32_t norm = 0; norm <= 1; ++norm) {
            d[4] = (double)norm;
            int32_t status = rm_orthopoly_zernike_with_gradient(n, m, d[2], d[3], norm, e, e + 1, e + 2, NULL);
            gap_replay_result(dll, "zernike_with_gradient", "BBBBB", d, e, 3, 0, status);
        }
    }
}
static void gap_fixture(HMODULE dll, const char *path, int assoc) {
    FILE *file = fopen(path, "r"); check(file != NULL); if (file == NULL) { return; }
    char line[2048]; unsigned count = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        char kind[16]; char arg[64]; double d[MAXR] = {0};
        if (sscanf(line, "%15s %lf %lf %63s %lf", kind, &d[0], &d[1], arg, &d[3]) < 4) { continue; }
        char *end = NULL; d[2] = strtod(arg, &end);
        if (end == arg || *end != 0) { continue; }
        if (assoc) { d[3] = 0; gap_assoc_row(dll, kind, d); }
        else { gap_zernike_row(dll, kind, d); }
        ++count;
    }
    (void)fclose(file); check(count > 0);
    (void)printf("XLL fixture replay: %s, %u input rows\n", path, count);
}

/* Replay the existing IEEE-bit support pins from tests/data, including every family. */
static void gap_support_pins(HMODULE dll) {
    FILE *file = fopen("tests/data/plain_api.txt", "r"); check(file != NULL); if (file == NULL) { return; }
    char line[2048]; unsigned count = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        const char *prefix = "bits|Family::support/";
        if (strncmp(line, prefix, strlen(prefix)) != 0 || strstr(line, "/f64") == NULL) { continue; }
        const char *family = line + strlen(prefix); char *end = strchr(family, '/');
        if (end == NULL) { continue; } *end = 0;
        size_t f = 0;
        while (f < sizeof families / sizeof families[0] && strcmp(family, families[f]) != 0) { ++f; }
        if (f == sizeof families / sizeof families[0]) { continue; }
        const char *bits = strstr(end + 1, "\\t");
        if (bits != NULL) { bits += 2; } else { bits = strchr(end + 1, '\t'); if (bits != NULL) { ++bits; } }
        char lo[17]; char hi[17];
        if (bits == NULL || sscanf(bits, "%16[0-9a-f],%16[0-9a-f]", lo, hi) != 2) { check(0); continue; }
        const double d[MAXR] = {(double)f}; XLOPER12 *q[MAXR] = {0};
        FARPROC symbol = GetProcAddress(dll, "xll_family_support");
        check(symbol != NULL); if (symbol == NULL) { continue; }
        const XLOPER12 *out = call_udf(symbol, "BBB", d, q);
        char expected[40]; (void)snprintf(expected, sizeof expected, "x%s x%s", lo, hi);
        check(out != NULL); if (out != NULL) { check(replay_value(out, expected) == 1); } ++count;
    }
    (void)fclose(file); check(count > 0);
    (void)printf("XLL support pins: %u rows\n", count);
}
