/* Exact-bit adapter checks; expected values come from the C library, never typed fixtures. */
#define GAP_CHECK(sig, count, column) check_result(call_udf(symbol, sig, d, q), e, count, column)
#define GAP_BAD(sig, index) d[index] = NAN; check_error(call_udf(symbol, sig, d, q), xlerrNum)
#define TEST_assoc(name) { double e[3]; double d[MAXR] = {2, 1, 0.25, 0}; XLOPER12 *q[MAXR] = {0}; \
    for (int32_t phase = 0; phase <= 1; ++phase) { d[3] = (double)phase; \
        check(rm_orthopoly_##name(2, 1, d[2], phase, e, NULL) == 0); GAP_CHECK("BBBB", 1, 0); } \
    GAP_BAD("BBBB", 0); d[0] = 2; GAP_BAD("BBBB", 1); d[1] = 1; d[3] = 0.5; check_error(call_udf(symbol, "BBBB", d, q), xlerrNum); }
#define TEST_assoc_pair(name) { double e[3]; double d[MAXR] = {2, 1, 0.25, 0}; XLOPER12 *q[MAXR] = {0}; \
    check(rm_orthopoly_##name(2, 1, d[2], 0, e, e + 1, NULL) == 0); GAP_CHECK("BBBB", 2, 0); GAP_BAD("BBBB", 0); }
#define TEST_assoc_all(name) { double e[6]; double d[MAXR] = {2, 0.25, 0}; XLOPER12 *q[MAXR] = {0}; \
    check(rm_orthopoly_##name(2, d[1], 0, e, 6, NULL) == 0); GAP_CHECK("BBB", 6, 1); \
    d[0] = 1000; check_error(call_udf(symbol, "BBB", d, q), xlerrNum); GAP_BAD("BBB", 0); }
#define TEST_sphere(name) { double e[3]; double d[MAXR] = {2, -1, 0.25, 0.5, 0}; XLOPER12 *q[MAXR] = {0}; \
    check(rm_orthopoly_##name(2, -1, d[2], d[3], 0, e, NULL) == 0); GAP_CHECK("BBBBB", 1, 0); GAP_BAD("BBBBB", 1); }
#define TEST_complex(name) { double e[3]; double d[MAXR] = {2, -1, 0.25, 0.5, 0}; XLOPER12 *q[MAXR] = {0}; \
    check(rm_orthopoly_##name(2, -1, d[2], d[3], 0, e, e + 1, NULL) == 0); GAP_CHECK("BBBBB", 2, 0); GAP_BAD("BBBBB", 4); }
#define TEST_radial(name) { double e[3]; double d[MAXR] = {2, 0, 0.25}; XLOPER12 *q[MAXR] = {0}; \
    check(rm_orthopoly_##name(2, 0, d[2], e, NULL) == 0); GAP_CHECK("BBB", 1, 0); GAP_BAD("BBB", 1); }
#define TEST_radial_pair(name) { double e[3]; double d[MAXR] = {2, 0, 0.25}; XLOPER12 *q[MAXR] = {0}; \
    check(rm_orthopoly_##name(2, 0, d[2], e, e + 1, NULL) == 0); GAP_CHECK("BBB", 2, 0); GAP_BAD("BBB", 0); }
#define TEST_zernike(name) { double e[3]; double d[MAXR] = {2, -2, 0.25, 0.5, 0}; XLOPER12 *q[MAXR] = {0}; \
    for (int32_t norm = 0; norm <= 1; ++norm) { d[4] = (double)norm; \
        check(rm_orthopoly_##name(2, -2, d[2], d[3], norm, e, NULL) == 0); GAP_CHECK("BBBBB", 1, 0); } GAP_BAD("BBBBB", 4); }
#define TEST_zgradient(name) { double e[3]; double d[MAXR] = {2, -2, 0.25, 0.5, 1}; XLOPER12 *q[MAXR] = {0}; \
    check(rm_orthopoly_##name(2, -2, d[2], d[3], 1, e, e + 1, e + 2, NULL) == 0); GAP_CHECK("BBBBB", 3, 0); GAP_BAD("BBBBB", 1); }
#define TEST_wave(name) { double e[3]; const double c[] = {1, 2, 3}; const double d[MAXR] = {0, 0, 1, 0.25, 0.5}; XLOPER12 *q[MAXR] = {make_range(0, c, 3)}; \
    check(rm_orthopoly_##name(c, 3, 0, 1, d[3], d[4], e, NULL) == 0); GAP_CHECK("QBBBB", 1, 0); \
    q[0] = make_range(0, c, 0); check_error(call_udf(symbol, "QBBBB", d, q), xlerrValue); }
#define TEST_wave_gradient(name) { double e[3]; const double c[] = {1, 2, 3}; double d[MAXR] = {0, 0, 1, 0.25, 0.5}; XLOPER12 *q[MAXR] = {make_range(0, c, 3)}; \
    check(rm_orthopoly_##name(c, 3, 0, 1, d[3], d[4], e, e + 1, e + 2, NULL) == 0); GAP_CHECK("QBBBB", 3, 0); GAP_BAD("QBBBB", 2); }
#define TEST_rms(name) { double e[3]; const double c[] = {1, 2, 3}; double d[MAXR] = {0, 0, 1}; XLOPER12 *q[MAXR] = {make_range(0, c, 3)}; \
    check(rm_orthopoly_##name(c, 3, 0, 1, e, NULL) == 0); GAP_CHECK("QBB", 1, 0); GAP_BAD("QBB", 1); }
#define TEST_fit(name) { double e[3]; double work[16]; const double xs[] = {0, 0.25, -0.25}; const double ys[] = {0, 0.5, 0.5}; const double zs[] = {1, 2, 3}; \
    double d[MAXR] = {0, 0, 0, 0, 0, 3}; XLOPER12 *q[MAXR] = {0}; q[2] = make_range(0, xs, 3); q[3] = make_range(1, ys, 3); q[4] = make_range(2, zs, 3); \
    check(rm_orthopoly_##name(0, 0, xs, ys, zs, 3, e, 3, work, 16, NULL) == 0); GAP_CHECK("BBQQQB", 3, 1); \
    d[5] = 1000; check_error(call_udf(symbol, "BBQQQB", d, q), xlerrNum); d[5] = 3; \
    q[3] = make_range(1, ys, 2); check_error(call_udf(symbol, "BBQQQB", d, q), xlerrValue); }
#define TEST_worklen(name) { double e[] = {(double)rm_orthopoly_##name(3)}; double d[MAXR] = {3}; XLOPER12 *q[MAXR] = {0}; GAP_CHECK("B", 1, 0); GAP_BAD("B", 0); }
#define TEST_to_nm(name) { double e[2]; double d[MAXR] = {3}; XLOPER12 *q[MAXR] = {0}; size_t n = 0; ptrdiff_t m = 0; \
    check(rm_orthopoly_##name(3, &n, &m, NULL) == 0); e[0] = (double)n; e[1] = (double)m; GAP_CHECK("B", 2, 0); GAP_BAD("B", 0); }
#define TEST_from_nm(name) { double e[1]; double d[MAXR] = {2, -2}; XLOPER12 *q[MAXR] = {0}; size_t j = 0; \
    check(rm_orthopoly_##name(2, -2, &j, NULL) == 0); e[0] = (double)j; GAP_CHECK("BB", 1, 0); GAP_BAD("BB", 1); }
#define TEST_family_check(name) { double e[] = {1}; double d[MAXR] = {7, 0.25, 0.5}; XLOPER12 *q[MAXR] = {0}; \
    check(rm_orthopoly_##name(7, d[1], d[2], NULL) == 0); GAP_CHECK("BBB", 1, 0); d[1] = -2; check_error(call_udf(symbol, "BBB", d, q), xlerrNum); }
#define TEST_family_symmetric(name) { double e[1]; double d[MAXR] = {7, 0.25, 0.5}; XLOPER12 *q[MAXR] = {0}; int32_t out = 0; \
    check(rm_orthopoly_##name(7, d[1], d[2], &out) == 0); e[0] = (double)out; GAP_CHECK("BBB", 1, 0); GAP_BAD("BBB", 0); }
#define TEST_support(name) { double e[2]; double d[MAXR] = {0}; XLOPER12 *q[MAXR] = {0}; \
    check(rm_orthopoly_##name(0, 0, 0, e, e + 1) == 0); GAP_CHECK("BBB", 2, 0); \
    d[0] = 3; const XLOPER12 *out = call_udf(symbol, "BBB", d, q); check(out->xltype == xltypeMulti); \
    check(text_is(out->val.array.lparray, "-Infinity")); check(text_is(out->val.array.lparray + 1, "Infinity")); GAP_BAD("BBB", 0); }
#define TEST_maxorder(name) { double e[] = {(double)rm_orthopoly_##name()}; const double d[MAXR] = {0}; XLOPER12 *q[MAXR] = {0}; GAP_CHECK("", 1, 0); }
#define TEST_version(name) { const double d[MAXR] = {0}; XLOPER12 *q[MAXR] = {0}; check(text_is(call_udf(symbol, "", d, q), rm_orthopoly_##name())); }
