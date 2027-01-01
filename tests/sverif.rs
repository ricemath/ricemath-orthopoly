//! SVERIF checks: fresh oracle points (`tests/sverif/generated/fresh_points.tsv`, made by
//! `tools/sverif/fresh_points.py`) and edge, error and property checks of the dod statements.
mod common;

use common::{eps, finish, num, opt, within};
use ricemath_orthopoly::{Error, Float, MAX_ORDER, *};

type R<T> = Result<T, Error>;

fn value<T: Float>(f: &str, n: usize, a: T, b: T, x: T) -> R<(T, T)> {
    let v = match f {
        "legendre_p" => (legendre_p(n, x)?, legendre_p_with_derivative(n, x)?.1),
        "chebyshev_t" => (chebyshev_t(n, x)?, chebyshev_t_with_derivative(n, x)?.1),
        "chebyshev_u" => (chebyshev_u(n, x)?, chebyshev_u_with_derivative(n, x)?.1),
        "hermite_h" => (hermite_h(n, x)?, hermite_h_with_derivative(n, x)?.1),
        "hermite_he" => (hermite_he(n, x)?, hermite_he_with_derivative(n, x)?.1),
        "laguerre_l" => (laguerre_l(n, x)?, laguerre_l_with_derivative(n, x)?.1),
        "gen_laguerre_l" => (
            gen_laguerre_l(n, a, x)?,
            gen_laguerre_l_with_derivative(n, a, x)?.1,
        ),
        "gegenbauer_c" => (
            gegenbauer_c(n, a, x)?,
            gegenbauer_c_with_derivative(n, a, x)?.1,
        ),
        "jacobi_p" => (
            jacobi_p(n, a, b, x)?,
            jacobi_p_with_derivative(n, a, b, x)?.1,
        ),
        _ => panic!("unknown function {f}"),
    };
    Ok(v)
}

/// Largest k of the fixture rows of `f` for the type (the route tolerance factor).
/// The fixture file is parsed once per (function, precision); the tests call this per row.
fn kmax<T: Float>(f: &str) -> f64 {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    static CACHE: OnceLock<Mutex<HashMap<(String, u32), f64>>> = OnceLock::new();
    let key = (f.to_owned(), T::MANTISSA_DIGITS);
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(k) = cache.lock().unwrap().get(&key) {
        return *k;
    }
    let k = common::eval::rows::<T>(f)
        .1
        .iter()
        .map(|r| r.k)
        .fold(32.0, f64::max);
    cache.lock().unwrap().insert(key, k);
    k
}

fn fill<T: Float>(f: &str, a: T, b: T, x: T, out: &mut [T]) -> R<()> {
    match f {
        "legendre_p" => legendre_p_all(x, out),
        "chebyshev_t" => chebyshev_t_all(x, out),
        "chebyshev_u" => chebyshev_u_all(x, out),
        "hermite_h" => hermite_h_all(x, out),
        "hermite_he" => hermite_he_all(x, out),
        "laguerre_l" => laguerre_l_all(x, out),
        "gen_laguerre_l" => gen_laguerre_l_all(a, x, out),
        "gegenbauer_c" => gegenbauer_c_all(a, x, out),
        "jacobi_p" => jacobi_p_all(a, b, x, out),
        _ => panic!("unknown function {f}"),
    }
}

fn fresh<T: Float>() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let text = std::fs::read_to_string(path).unwrap();
    let mut lines = text.lines();
    assert!(
        lines
            .next()
            .unwrap()
            .starts_with("# generator: tools/sverif/fresh_points.py")
    );
    lines.next();
    let e = eps::<T>();
    let mut failures = Vec::new();
    let mut count = 0;
    for l in lines {
        let f: Vec<&str> = l.split('\t').collect();
        let (n, x) = (f[1].parse::<usize>().unwrap(), num(f[4]));
        let a = opt(f[2]).unwrap_or(0.0);
        let b = opt(f[3]).unwrap_or(0.0);
        let (o, d, mag, dmag) = (num(f[5]), num(f[6]), num(f[7]), num(f[8]));
        let k = kmax::<T>(f[0]);
        let (y, dy) = value::<T>(f[0], n, T::from_f64(a), T::from_f64(b), T::from_f64(x)).unwrap();
        let (y, dy) = (y.to_f64(), dy.to_f64());
        count += 1;
        let at = format!("{} n={n} a={a} b={b} x={x}", f[0]);
        if !within((y - o).abs(), k * e * mag) {
            failures.push(format!("{at}: value {y} oracle {o}"));
        }
        if !within((dy - d).abs(), k * e * dmag) {
            failures.push(format!("{at}: derivative {dy} oracle {d}"));
        }
        // Given fresh oracle inputs, when all nine fill forms run, then their
        // terminal values meet the same independent O6 bound as scalar values.
        let mut out = vec![T::ZERO; n + 1];
        fill(
            f[0],
            T::from_f64(a),
            T::from_f64(b),
            T::from_f64(x),
            &mut out,
        )
        .unwrap();
        if !within((out[n].to_f64() - o).abs(), k * e * mag) {
            failures.push(format!("{at}: fill {} oracle {o}", out[n]));
        }
        if let Some(r) = opt(f[9]) {
            if !within((y - r).abs(), k * e * mag + (r - o).abs()) {
                failures.push(format!("{at}: value {y} upstream {r}"));
            }
        }
    }
    assert!(count >= 50, "too few fresh rows: {count}");
    finish("fresh_points.tsv", &failures);
}

#[test]
fn fresh_points_f64() {
    fresh::<f64>();
}

#[test]
fn fresh_points_f32() {
    fresh::<f32>();
}

fn names(r: &R<f64>) -> Option<&'static str> {
    r.as_ref().err().and_then(common::error_name)
}

#[test]
fn order_too_large_names_n() {
    let n = MAX_ORDER + 1;
    assert_eq!(names(&legendre_p(n, 0.5)), Some("n"));
    assert_eq!(names(&hermite_he(n, 0.5)), Some("n"));
    assert_eq!(names(&jacobi_p(n, 0.5, 0.5, 0.5)), Some("n"));
    assert!(legendre_p(MAX_ORDER, 0.5f64).is_ok());
}

#[test]
fn non_finite_and_domain_errors() {
    assert_eq!(names(&chebyshev_t(3, f64::NAN)), Some("x"));
    assert_eq!(names(&chebyshev_u(3, f64::INFINITY)), Some("x"));
    assert_eq!(names(&gen_laguerre_l(3, -1.0, 0.5)), Some("alpha"));
    assert_eq!(names(&gegenbauer_c(3, -0.5, 0.5)), Some("lambda"));
    assert_eq!(names(&jacobi_p(3, -1.0, 0.5, 0.5)), Some("alpha"));
    assert_eq!(names(&jacobi_p(3, 0.5, -1.0, 0.5)), Some("beta"));
}

#[test]
fn fill_forms_reject_empty_slice_and_match_values() {
    let mut empty: [f64; 0] = [];
    assert!(matches!(
        legendre_p_all(0.3, &mut empty),
        Err(Error::EmptySlice { .. })
    ));
    let mut out = [0.0f64; 8];
    hermite_h_all(0.7, &mut out).unwrap();
    for (n, v) in out.iter().enumerate() {
        let w = hermite_h(n, 0.7f64).unwrap();
        assert!((v - w).abs() <= 1e-12 * w.abs().max(1.0), "n={n}");
    }
}

#[test]
fn special_values() {
    for n in [0usize, 1, 5, 20] {
        assert_eq!(legendre_p(n, 1.0f64).unwrap(), 1.0);
        assert_eq!(chebyshev_t(n, 1.0f64).unwrap(), 1.0);
        assert_eq!(
            chebyshev_u(n, 1.0f64).unwrap(),
            f64::from(u32::try_from(n + 1).unwrap())
        );
        assert_eq!(laguerre_l(n, 0.0f64).unwrap(), 1.0);
        let (p, d) = legendre_p_with_derivative(n, 0.25f64).unwrap();
        assert!(p.is_finite() && (n > 0 || d == 0.0));
    }
}

#[test]
fn parity_symmetry() {
    for n in 0..12usize {
        let s = if n % 2 == 0 { 1.0 } else { -1.0 };
        for x in [0.3f64, 0.77] {
            let (p, q) = (legendre_p(n, x).unwrap(), legendre_p(n, -x).unwrap());
            assert!(
                (q - s * p).abs() <= 64.0 * f64::EPSILON * 12.0,
                "legendre n={n}"
            );
        }
    }
}

// Given generated reference tables, when replayed through the public API, then
// recurrence, series and discrete outputs satisfy their declared O/X/P bounds.
fn skipped_tables<T: Float>() {
    type Discrete<T> = fn(&[T], &[T], &mut [T], &mut [T], &mut [T]) -> R<()>;
    assert!(common::tables::replay_recurrence::<T, _>(recurrence_coefficients) > 0);
    assert!(common::tables::replay_recurrence_table::<T, _>(recurrence_table) > 0);
    let series: fn(&[T], T) -> R<T> = chebyshev_series::<T>;
    for (name, method) in [
        ("chebyshev_series", series),
        ("legendre_series", legendre_series::<T>),
    ] {
        assert!(common::tables::replay_series::<T, _>(name, method) > 0);
    }
    let discrete: Discrete<T> = stieltjes::<T>;
    for (name, method) in [("stieltjes", discrete), ("lanczos", lanczos::<T>)] {
        assert!(
            common::tables::replay_discrete::<T, _>(name, |x, w, a, b| {
                let mut work = vec![T::ZERO; 2 * x.len()];
                method(x, w, a, b, &mut work)
            }) > 0
        );
    }
}

#[test]
fn skipped_tables_both_precisions() {
    skipped_tables::<f64>();
    skipped_tables::<f32>();
}

fn error_details<T: Float>() {
    let errors = [
        (
            legendre_p(0, T::from_f64(f64::NAN)).unwrap_err(),
            Error::InvalidInput {
                name: "x",
                reason: "must be finite",
            },
            "invalid input x: must be finite".to_owned(),
        ),
        (
            legendre_p(MAX_ORDER + 1, T::ZERO).unwrap_err(),
            Error::OrderTooLarge {
                name: "n",
                value: MAX_ORDER + 1,
                max: MAX_ORDER,
            },
            format!("n = {} is above the limit {MAX_ORDER}", MAX_ORDER + 1),
        ),
        (
            gauss_legendre(&mut [T::ZERO; 2], &mut [T::ZERO; 1]).unwrap_err(),
            Error::LengthMismatch {
                name: "weights",
                expected: 2,
                found: 1,
            },
            "slice weights has length 1, it must have length 2".to_owned(),
        ),
        (
            legendre_series::<T>(&[], T::ZERO).unwrap_err(),
            Error::EmptySlice { name: "coeffs" },
            "slice coeffs is empty".to_owned(),
        ),
        (
            stieltjes(
                &[T::ZERO; 2],
                &[T::ONE; 2],
                &mut [T::ZERO; 2],
                &mut [T::ZERO; 2],
                &mut [T::ZERO; 4],
            )
            .unwrap_err(),
            Error::NoConvergence {
                reason: "discrete Stieltjes residual has no positive finite norm",
            },
            "no convergence: discrete Stieltjes residual has no positive finite norm".to_owned(),
        ),
    ];
    for (actual, expected, display) in errors {
        assert_eq!(actual, expected);
        assert_eq!(common::error_name(&actual), common::error_name(&expected));
        assert_eq!(actual.to_string(), display);
        let error: &dyn core::error::Error = &actual;
        assert!(error.source().is_none());
    }
}

// Given reachable public failures, when inspected, then all five variants retain
// their exact payloads and Display text (NoConvergence has no name field).
#[test]
fn all_error_variants_payload_and_display() {
    error_details::<f64>();
    error_details::<f32>();
}

fn rule_call<T: Float>(name: &str, a: T, b: T, x: &mut [T], w: &mut [T]) -> R<()> {
    let mut work = vec![T::ZERO; x.len()];
    match name {
        "gauss_legendre" => gauss_legendre(x, w),
        "gauss_chebyshev_t" => gauss_chebyshev_t(x, w),
        "gauss_chebyshev_u" => gauss_chebyshev_u(x, w),
        "gauss_lobatto_legendre" => gauss_lobatto_legendre(x, w),
        "gauss_radau_legendre" => gauss_radau_legendre(x, w),
        "gauss_hermite" => gauss_hermite(x, w, &mut work),
        "gauss_hermite_e" => gauss_hermite_e(x, w, &mut work),
        "gauss_laguerre" => gauss_laguerre(x, w, &mut work),
        "gauss_gen_laguerre" => gauss_gen_laguerre(a, x, w, &mut work),
        "gauss_gegenbauer" => gauss_gegenbauer(a, x, w, &mut work),
        "gauss_jacobi" => gauss_jacobi(a, b, x, w, &mut work),
        _ => panic!("unknown rule {name}"),
    }
}

fn skipped_gauss<T: Float>() {
    for name in [
        "gauss_legendre",
        "gauss_chebyshev_t",
        "gauss_chebyshev_u",
        "gauss_lobatto_legendre",
        "gauss_radau_legendre",
        "gauss_hermite",
        "gauss_hermite_e",
        "gauss_laguerre",
        "gauss_gen_laguerre",
        "gauss_gegenbauer",
        "gauss_jacobi",
    ] {
        let report = common::gauss::replay::<T, _>(name, |a, b, x, w| rule_call(name, a, b, x, w));
        assert!(report.rules > 0 && report.nodes > 0 && report.moments > 0);
        if name.contains("lobatto") || name.contains("radau") {
            continue;
        }
        // Solver inputs come from oracle recurrence rows, never recurrence_table.
        let solver = common::gauss::replay_values::<T, _>(name, |a, b, x, w| {
            let family = common::rule_family(name);
            let pa = match name {
                "gauss_laguerre" => Some(0.0),
                "gauss_gen_laguerre" | "gauss_gegenbauer" | "gauss_jacobi" => Some(a.to_f64()),
                _ => None,
            };
            let pb = (name == "gauss_jacobi").then(|| b.to_f64());
            let (alpha, beta) = common::tables::coefficients::<T>(family, pa, pb, x.len());
            let mut work = vec![T::ZERO; x.len()];
            gauss_from_recurrence(&alpha, &beta, x, w, &mut work)
        });
        assert_eq!(solver.nodes, report.nodes);
    }
}

#[test]
fn skipped_gauss_both_precisions() {
    skipped_gauss::<f64>();
    skipped_gauss::<f32>();
}

// Generated by tools/oracle/gen_fixtures.py functions gauss_oracle, numpy_gauss
// and gauss_tolerances, with tools/oracle/families.py; generator 1.0.
// Python 3.14.4, mpmath 1.3.0, numpy 2.3.5; 2026-12-06; 60 digits.
// Only scipy-independent functions were loaded; route X is absent for these rows.
// Both precisions have identical oracle values and tolerance factors.
const FRESH_GAUSS: &str = r"gauss_legendre	6	0	-0.932469514203152	0.17132449237917036	0.932469514203152	64	256
gauss_legendre	6	1	-0.6612093864662645	0.3607615730481386	0.932469514203152	128	128
gauss_legendre	6	2	-0.2386191860831969	0.46791393457269104	0.932469514203152	128	64
gauss_legendre	6	3	0.2386191860831969	0.46791393457269104	0.932469514203152	128	64
gauss_legendre	6	4	0.6612093864662645	0.3607615730481386	0.932469514203152	128	128
gauss_legendre	6	5	0.932469514203152	0.17132449237917036	0.932469514203152	64	256
gauss_chebyshev_t	6	0	-0.9659258262890683	0.5235987755982989	0.9659258262890683	64	256
gauss_chebyshev_t	6	1	-0.7071067811865476	0.5235987755982989	0.9659258262890683	64	64
gauss_chebyshev_t	6	2	-0.25881904510252074	0.5235987755982989	0.9659258262890683	64	64
gauss_chebyshev_t	6	3	0.25881904510252074	0.5235987755982989	0.9659258262890683	64	64
gauss_chebyshev_t	6	4	0.7071067811865476	0.5235987755982989	0.9659258262890683	64	64
gauss_chebyshev_t	6	5	0.9659258262890683	0.5235987755982989	0.9659258262890683	64	256
gauss_chebyshev_u	6	0	-0.9009688679024191	0.08448869089158859	0.9009688679024191	64	256
gauss_chebyshev_u	6	1	-0.6234898018587335	0.27433305606977787	0.9009688679024191	64	128
gauss_chebyshev_u	6	2	-0.2225209339563144	0.42657641643608185	0.9009688679024191	64	64
gauss_chebyshev_u	6	3	0.2225209339563144	0.42657641643608185	0.9009688679024191	64	64
gauss_chebyshev_u	6	4	0.6234898018587335	0.27433305606977787	0.9009688679024191	64	128
gauss_chebyshev_u	6	5	0.9009688679024191	0.08448869089158859	0.9009688679024191	64	256
gauss_hermite	6	0	-2.3506049736744923	0.004530009905508846	2.3506049736744923	64	256
gauss_hermite	6	1	-1.335849074013697	0.15706732032285664	2.3506049736744923	64	128
gauss_hermite	6	2	-0.4360774119276165	0.7246295952243925	2.3506049736744923	64	128
gauss_hermite	6	3	0.4360774119276165	0.7246295952243925	2.3506049736744923	64	128
gauss_hermite	6	4	1.335849074013697	0.15706732032285664	2.3506049736744923	64	128
gauss_hermite	6	5	2.3506049736744923	0.004530009905508846	2.3506049736744923	64	256
gauss_hermite_e	6	0	-3.324257433552119	0.006406401446055072	3.324257433552119	64	256
gauss_hermite_e	6	1	-1.8891758777537107	0.22212673460618312	3.324257433552119	64	128
gauss_hermite_e	6	2	-0.6167065901925941	1.024781001263262	3.324257433552119	64	128
gauss_hermite_e	6	3	0.6167065901925941	1.024781001263262	3.324257433552119	64	128
gauss_hermite_e	6	4	1.8891758777537107	0.22212673460618312	3.324257433552119	64	128
gauss_hermite_e	6	5	3.324257433552119	0.006406401446055072	3.324257433552119	64	256";

/// Freshness of an order is a property of the fixture grid, not of the code: a denser
/// grid may hold the same order. When a fixture rule of the same parameters holds order
/// `n`, its node `i` and weight `i` must agree with the independent oracle row; otherwise
/// the row is fresh and the caller's own checks carry it.
fn fresh_or_agrees<T: Float>(
    name: &str,
    (pa, pb): (Option<f64>, Option<f64>),
    (n, i): (usize, usize),
    (ox, ow): (f64, f64),
    (tol_x, tol_w): (f64, f64),
) {
    let (_, fixtures) = common::gauss::rules::<T>(name);
    for rule in fixtures
        .iter()
        .filter(|rule| rule.n() == n && rule.a == pa && rule.b == pb)
    {
        assert!(
            within((rule.x[i] - ox).abs(), tol_x),
            "{name} n={n} i={i}: fixture node {} disagrees with oracle {ox}",
            rule.x[i]
        );
        assert!(
            within((rule.w[i] - ow).abs(), tol_w),
            "{name} n={n} i={i}: fixture weight {} disagrees with oracle {ow}",
            rule.w[i]
        );
    }
}

fn fresh_gauss<T: Float>() {
    let precision = if T::MANTISSA_DIGITS == 53 {
        "f64"
    } else {
        "f32"
    };
    let mut rules = 0;
    let mut nodes = 0;
    for line in FRESH_GAUSS.lines() {
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), 8);
        let name = fields[0];
        let n: usize = fields[1].parse().unwrap();
        let i: usize = fields[2].parse().unwrap();
        let mut x = vec![T::ZERO; n];
        let mut w = vec![T::ZERO; n];
        rule_call(name, T::ZERO, T::ZERO, &mut x, &mut w).unwrap();
        let (oracle_x, oracle_w, scale, kx, kw) = (
            num(fields[3]),
            num(fields[4]),
            num(fields[5]),
            num(fields[6]),
            num(fields[7]),
        );
        fresh_or_agrees::<T>(
            name,
            (None, None),
            (n, i),
            (oracle_x, oracle_w),
            (kx * eps::<T>() * scale, kw * eps::<T>() * oracle_w),
        );
        assert!(
            within((x[i].to_f64() - oracle_x).abs(), kx * eps::<T>() * scale),
            "{precision} {name} n={n} i={i}: O7 node"
        );
        assert!(
            within((w[i].to_f64() - oracle_w).abs(), kw * eps::<T>() * oracle_w),
            "{precision} {name} n={n} i={i}: O7 weight"
        );
        assert!(w[i] > T::ZERO);
        assert!(x.windows(2).all(|pair| pair[0] < pair[1]));
        rules += usize::from(i == 0);
        nodes += 1;
    }
    assert_eq!(rules, 5);
    assert_eq!(nodes, 30);
}

// Given a fresh row whose order a denser fixture grid also holds (gauss_legendre and
// gauss_lobatto_legendre at the fixtures' own orders), when the freshness guard runs, then
// it accepts the agreeing fixture rule and rejects one moved by more than the tolerance.
#[test]
fn fresh_guard_accepts_overlapping_fixture_orders() {
    for name in ["gauss_legendre", "gauss_lobatto_legendre"] {
        let (_, fixtures) = common::gauss::rules::<f64>(name);
        let rule = &fixtures[0];
        let (n, ox, ow) = (rule.n(), rule.x[0], rule.w[0]);
        let (pa, pb) = (rule.a, rule.b);
        fresh_or_agrees::<f64>(name, (pa, pb), (n, 0), (ox, ow), (0.0, 0.0));
        let moved = ox + 1.0;
        let rejected = std::panic::catch_unwind(|| {
            fresh_or_agrees::<f64>(name, (pa, pb), (n, 0), (moved, ow), (0.5, 0.0));
        });
        assert!(rejected.is_err(), "{name} n={n}: moved node accepted");
    }
}

// Given generator-produced orders absent from fixtures, when each public rule is
// evaluated in both types, then its nodes and relative weights meet route O/O7.
#[test]
fn fresh_gauss_orders_both_precisions() {
    fresh_gauss::<f64>();
    fresh_gauss::<f32>();
}

fn binding_report_marker(name: &str, header: &str) -> String {
    if let Some(suffix) = ["_ratio", "_i64"]
        .into_iter()
        .find(|suffix| name.ends_with(suffix))
    {
        let plain = name.strip_suffix(suffix).unwrap();
        assert!(
            header.contains(&format!("int32_t {plain}(")),
            "{name}: number form has no plain C declaration"
        );
        format!("`*{suffix}`")
    } else {
        format!("`{}`", name.strip_suffix("_f32").unwrap_or(name))
    }
}

// Given number forms, when matched to the audit, then only declared plain
// functions can use a form row, and other suffixes retain their own name.
#[test]
fn number_form_audit_requires_plain_declaration() {
    let header = "int32_t rm_orthopoly_legendre_p(size_t n, double x);";
    for suffix in ["_ratio", "_i64"] {
        let name = format!("rm_orthopoly_legendre_p{suffix}");
        assert_eq!(binding_report_marker(&name, header), format!("`*{suffix}`"));
        assert!(std::panic::catch_unwind(|| binding_report_marker(&name, "")).is_err());
    }
    for (name, expected) in [
        ("rm_orthopoly_legendre_p_f32", "`rm_orthopoly_legendre_p`"),
        ("rm_orthopoly_unknown", "`rm_orthopoly_unknown`"),
        (
            "rm_orthopoly_legendre_p_exact",
            "`rm_orthopoly_legendre_p_exact`",
        ),
    ] {
        assert_eq!(binding_report_marker(name, header), expected);
    }
}

// Check one report row against the ten binding dispositions and the Excel exports.
fn check_binding_row(name: &str, base: &str, row: &str, functions: &str, udfs: &str) {
    let cells: Vec<_> = row.split('|').map(str::trim).collect();
    assert_eq!(
        cells.len(),
        13,
        "{name}: expected ten binding dispositions (both precisions)"
    );
    assert!(
        cells[2..12]
            .iter()
            .all(|cell| ["R", "N", "U"].contains(cell)),
        "{name}: unknown binding disposition"
    );
    // Each Excel column must agree with its own add-in exports.
    let short = base.strip_prefix("rm_orthopoly_").unwrap();
    let office = functions.contains(&format!("export function {short}("));
    let xll = udfs.contains(&format!("UDF({short},"));
    for (column, exported, binding) in [(10, office, "Excel Office.js"), (11, xll, "Excel XLL")] {
        let expected = if exported { "R" } else { "N" };
        assert_eq!(
            cells[column], expected,
            "{name}: wrong {binding} disposition"
        );
    }
}

// Given each binding's replay source, when its inventory guard is inspected,
// then the report accounts for every C declaration and status, including gaps.
#[test]
fn binding_replays_have_inventory_guards_and_named_gaps() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let read = |path: &str| std::fs::read_to_string(root.join(path)).unwrap();
    let report = read("docs/sverif/report.md");
    let header = read("capi/include/ricemath_orthopoly.h");
    let functions = format!(
        "{}\n{}",
        read("excel/src/functions.ts"),
        read("excel/src/legendre_zernike.ts")
    );
    let udfs = read("excel-xll/src/udf_list.h");
    assert!(report.contains("| MATLAB | Excel Office.js | Excel XLL |"));
    let mut declarations = 0;
    for line in header.lines().filter(|line| !line.starts_with("/*")) {
        if let Some(start) = line.find("rm_orthopoly_") {
            let tail = &line[start..];
            if let Some((name, _)) = tail.split_once('(') {
                let base = name.strip_suffix("_f32").unwrap_or(name);
                let marker = binding_report_marker(name, &header);
                let row = report
                    .lines()
                    .find(|row| row.starts_with("| ") && row.contains(&marker))
                    .unwrap_or_else(|| panic!("unaccounted binding function {name}"));
                check_binding_row(name, base, row, &functions, &udfs);
                declarations += 1;
            }
        }
        if line.starts_with("#define RM_ORTHOPOLY_") && !line.contains("FAMILY_") {
            let status = line.split_whitespace().nth(1).unwrap();
            assert!(
                report.contains(&format!("| `{status}` |")),
                "unaccounted status {status}"
            );
        }
    }
    assert!(declarations >= 96);
    for (path, guard) in [
        ("capi/tests/replay.rs", "for function in c::EXPORTS"),
        ("wasm/tests/replay.mjs", "if (!seen[type].has(member))"),
        ("go/cgo/orthopolycgo_test.go", "func TestAgreement"),
        ("python/tests/test_replay.py", "set(ADAPTERS)"),
        (
            "python/pyo3/tests/test_replay.py",
            "set(transcript.ADAPTERS)",
        ),
        ("perl/t/02-part2.t", "keys %public"),
        ("perl/t/03-part3.t", "keys %public"),
        (
            "matlab/tests/test_replay.m",
            "missing = setdiff(bound, seen)",
        ),
        ("excel/tests/replay.test.ts", "no replayed line for"),
        ("excel-xll/tests/replay.c", "unsigned run_replay("),
    ] {
        assert!(
            read(path).contains(guard),
            "{path}: inventory guard removed"
        );
        assert!(report.contains(path), "{path}: missing audit evidence");
    }
    for path in [
        "go/eval_test.go",
        "go/recurrence_test.go",
        "go/rules_test.go",
        "go/gauss_classical_test.go",
        "go/golub_welsch_test.go",
        "go/discrete_test.go",
    ] {
        assert!(
            read(path).contains("func "),
            "{path}: missing Go replay helper or test"
        );
        assert!(report.contains(path));
    }
    assert!(report.contains("RM_ORTHOPOLY_NO_CONVERGENCE` | Publicly reachable"));
    assert!(report.contains("GAP: utility functions"));
}

// Given PLAN.md, README.md and the report, when the binding scope is read, then
// each present binding folder is in scope and in the readme, and not later work.
#[test]
fn binding_folders_are_named_in_plan_and_readme() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let read = |path: &str| std::fs::read_to_string(root.join(path)).unwrap();
    let (plan, readme) = (read("PLAN.md"), read("README.md"));
    let section = |from: &str, to: &str| {
        let tail = plan.split_once(from).expect(from).1;
        tail.split_once(to).expect(to).0
    };
    let scope = section("## Scope of release 0.1", "Later, not in 0.1:");
    let later = section("Later, not in 0.1:", "## Design points");
    for folder in [
        "capi/",
        "wasm/",
        "go/",
        "python/",
        "perl/",
        "matlab/",
        "excel/",
        "excel-xll/",
    ] {
        assert!(root.join(folder).is_dir(), "{folder}: absent");
        let name = format!("`{folder}`");
        assert!(scope.contains(&name), "PLAN.md scope lacks {folder}");
        assert!(!later.contains(folder), "PLAN.md defers {folder}");
        // The README links to a page of each binding with an absolute link.
        let page = match folder {
            "capi/" => "main/docs/c-api.md",
            "wasm/" => "main/wasm/js/README.md",
            "go/" => "main/go/README.md",
            "python/" => "main/python/README.md",
            "perl/" => "main/docs/perl.md",
            "matlab/" => "main/docs/matlab.md",
            _ => "main/docs/excel.md",
        };
        assert!(readme.contains(page), "README.md lacks {folder}");
    }
    for word in ["Python", "other\nlanguages", "other languages"] {
        assert!(!later.contains(word), "PLAN.md still defers {word}");
    }
    let report = read("docs/sverif/report.md");
    assert!(report.contains("| D6.6 | yes |"));
}

// Given the D5 contract matrix, when its named proving tests are inspected,
// then each exists in its file and unreachable fallbacks are recorded separately.
#[test]
fn binding_contract_matrix_names_existing_tests() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let read = |path: &str| std::fs::read_to_string(root.join(path)).unwrap();
    let report = read("docs/sverif/report.md");
    // Each contract test the D5 matrix names exists in the named file.
    for (path, test) in [
        (
            "capi/tests/sverif_contracts.rs",
            "fn utility_shapes_status_names_version_and_max_order",
        ),
        (
            "capi/tests/sverif_contracts.rs",
            "fn independent_calls_refill_detail_and_null_detail_is_allowed",
        ),
        (
            "capi/tests/sverif_contracts.rs",
            "RM_ORTHOPOLY_NULL_POINTER",
        ),
        (
            "capi/tests/sverif_contracts.rs",
            "RM_ORTHOPOLY_UNKNOWN_FAMILY",
        ),
        (
            "python/pyo3/tests/test_replay.py",
            "def test_batch_selectors_agree_with_scalars",
        ),
        (
            "python/pyo3/tests/test_replay.py",
            "def test_batch_selector_and_payload_errors",
        ),
        ("python/pyo3/tests/test_batch.py", "def test_batch_errors"),
        ("python/tests/test_contracts.py", "def test_error_payloads"),
        (
            "python/pyo3/tests/test_contracts.py",
            "def test_pyo3_error_payloads",
        ),
        ("go/contracts_test.go", "func TestBindingErrorContracts"),
        ("go/contracts_test.go", "func TestFamilyContracts"),
        (
            "go/cgo/orthopolycgo_test.go",
            "func TestBindingErrorContracts",
        ),
        ("wasm/tests/smoke.mjs", "code: 'no_convergence'"),
        ("perl/t/02-part2.t", "Error::NoConvergence"),
        ("matlab/tests/test_errors.m", "'no_convergence'"),
    ] {
        assert!(read(path).contains(test), "{path}: {test} removed");
        assert!(report.contains(path), "{path}: missing D5 evidence");
    }
    for status in ["PANIC", "UNKNOWN_ERROR"] {
        assert!(
            report.contains(&format!("RM_ORTHOPOLY_{status}` | Unreachable fallback")),
            "{status}: fallback must be recorded separately"
        );
    }
}

// ---- D4.1 to D4.5: evaluation identities at fresh oracle inputs ----

/// One fresh row: function, order, parameters, x and the oracle magnitudes.
struct Fresh {
    f: String,
    n: usize,
    a: f64,
    b: f64,
    x: f64,
    mag: f64,
    dmag: f64,
}

fn fresh_rows() -> Vec<Fresh> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let text = std::fs::read_to_string(path).unwrap();
    text.lines()
        .skip(2)
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            Fresh {
                f: f[0].to_string(),
                n: f[1].parse().unwrap(),
                a: opt(f[2]).unwrap_or(0.0),
                b: opt(f[3]).unwrap_or(0.0),
                x: num(f[4]),
                mag: num(f[7]),
                dmag: num(f[8]),
            }
        })
        .collect()
}

fn val<T: Float>(f: &str, n: usize, a: f64, b: f64, x: f64) -> (f64, f64) {
    let (v, d) = value::<T>(f, n, T::from_f64(a), T::from_f64(b), T::from_f64(x)).unwrap();
    (v.to_f64(), d.to_f64())
}

fn fl(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap())
}

fn sign(n: usize) -> f64 {
    if n % 2 == 0 { 1.0 } else { -1.0 }
}

fn dvalue<T: Float>(f: &str, n: usize, a: f64, b: f64, x: f64) -> f64 {
    let (a, b, x) = (T::from_f64(a), T::from_f64(b), T::from_f64(x));
    let v = match f {
        "legendre_p" => legendre_p_with_derivative(n, x),
        "chebyshev_t" => chebyshev_t_with_derivative(n, x),
        "chebyshev_u" => chebyshev_u_with_derivative(n, x),
        "hermite_h" => hermite_h_with_derivative(n, x),
        "hermite_he" => hermite_he_with_derivative(n, x),
        "laguerre_l" => laguerre_l_with_derivative(n, x),
        "gen_laguerre_l" => gen_laguerre_l_with_derivative(n, a, x),
        "gegenbauer_c" => gegenbauer_c_with_derivative(n, a, x),
        _ => jacobi_p_with_derivative(n, a, b, x),
    };
    v.unwrap().0.to_f64()
}

// Given all nine families at fresh inputs, when scalar, derivative-value and every fill
// prefix run, then D4.1 holds: all agree for each k <= n within a bound from the largest
// prefix magnitude.
fn prefix_and_derivative_value<T: Float>() {
    let e = eps::<T>();
    let mut failures = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for r in fresh_rows() {
        seen.insert(r.f.clone());
        let k = kmax::<T>(&r.f);
        let mut out = vec![T::ZERO; r.n + 1];
        let (a, b, x) = (T::from_f64(r.a), T::from_f64(r.b), T::from_f64(r.x));
        fill(&r.f, a, b, x, &mut out).unwrap();
        let mut scale = 1.0f64;
        for (j, o) in out.iter().enumerate() {
            let s = val::<T>(&r.f, j, r.a, r.b, r.x).0;
            scale = scale.max(s.abs());
            let v = dvalue::<T>(&r.f, j, r.a, r.b, r.x);
            let tol = k * e * (fl(r.n) + 1.0) * scale.max(r.mag);
            if !within((o.to_f64() - s).abs(), tol) {
                failures.push(format!("{} n={} j={j}: fill {o} scalar {s}", r.f, r.n));
            }
            if !within((v - s).abs(), tol) {
                failures.push(format!(
                    "{} n={} j={j}: derivative-form value {v} scalar {s}",
                    r.f, r.n
                ));
            }
        }
    }
    assert_eq!(seen.len(), 9, "all nine families");
    finish("d4.1 prefixes", &failures);
}

#[test]
fn d4_1_prefix_and_derivative_value_both_precisions() {
    prefix_and_derivative_value::<f64>();
    prefix_and_derivative_value::<f32>();
}

// Given reversed x, when values and derivatives run, then D4.2 holds: the derivative parity
// is (-1)^(n+1) for the symmetric families; Jacobi swaps its two parameters.
fn derivative_parity<T: Float>() {
    let e = eps::<T>();
    let mut failures = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for r in fresh_rows() {
        if r.f == "laguerre_l" || r.f == "gen_laguerre_l" {
            continue;
        }
        seen.insert(r.f.clone());
        let k = kmax::<T>(&r.f);
        let (a2, b2) = if r.f == "jacobi_p" {
            (r.b, r.a)
        } else {
            (r.a, r.b)
        };
        for n in [0usize, 1, 2, r.n] {
            let (v, d) = val::<T>(&r.f, n, r.a, r.b, r.x);
            let (vr, dr) = val::<T>(&r.f, n, a2, b2, -r.x);
            let nf = fl(n) + 1.0;
            let tv = 8.0 * k * e * nf * (v.abs().max(vr.abs()) + 1.0);
            let mut td = 8.0 * k * e * nf * (d.abs().max(dr.abs()) + 1.0);
            if n == r.n {
                td = td.max(8.0 * k * e * r.dmag);
            }
            if !within((vr - sign(n) * v).abs(), tv) {
                failures.push(format!("{} n={n} x={}: value parity {vr} vs {v}", r.f, r.x));
            }
            if !within((dr + sign(n) * d).abs(), td) {
                failures.push(format!(
                    "{} n={n} x={}: derivative parity {dr} vs {d}",
                    r.f, r.x
                ));
            }
        }
    }
    assert_eq!(seen.len(), 7, "seven symmetric families");
    finish("d4.2 parity", &failures);
}

#[test]
fn d4_2_reversed_derivative_parity_both_precisions() {
    derivative_parity::<f64>();
    derivative_parity::<f32>();
}

/// Left side, right side and magnitude of the three-term recurrence that makes p(n+1).
fn recurrence_sides<T: Float>(r: &Fresh, n: usize) -> (f64, f64, f64) {
    let (a, b, x) = (r.a, r.b, r.x);
    let nf = fl(n);
    let at = |m: usize| val::<T>(&r.f, m, a, b, x).0;
    let (p1, p0) = (at(n + 1), at(n));
    let pm = if n == 0 { 0.0 } else { at(n - 1) };
    if r.f == "jacobi_p" && n == 0 {
        // Degree one written directly: (a+1) + (a+b+2)(x-1)/2.
        let direct = (a + 1.0) + (a + b + 2.0) * (x - 1.0) / 2.0;
        return (p1, direct, direct.abs() + p1.abs());
    }
    let (lhs, c0, c1) = match r.f.as_str() {
        "legendre_p" => ((nf + 1.0) * p1, (2.0 * nf + 1.0) * x, nf),
        // T(1) = x T(0) is the only start that differs from the general step.
        "chebyshev_t" if n == 0 => (p1, x, 0.0),
        "chebyshev_t" | "chebyshev_u" => (p1, 2.0 * x, 1.0),
        "hermite_h" => (p1, 2.0 * x, 2.0 * nf),
        "hermite_he" => (p1, x, nf),
        "laguerre_l" => ((nf + 1.0) * p1, 2.0 * nf + 1.0 - x, nf),
        "gen_laguerre_l" => ((nf + 1.0) * p1, 2.0 * nf + 1.0 + a - x, nf + a),
        "gegenbauer_c" => ((nf + 1.0) * p1, 2.0 * (nf + a) * x, nf + 2.0 * a - 1.0),
        _ => {
            let s = 2.0 * nf + a + b;
            (
                2.0 * (nf + 1.0) * (nf + a + b + 1.0) * s * p1,
                (s + 1.0) * ((s + 2.0) * s * x + a * a - b * b),
                2.0 * (nf + a) * (nf + b) * (s + 2.0),
            )
        }
    };
    let rhs = c0 * p0 - c1 * pm;
    (lhs, rhs, (c0 * p0).abs() + (c1 * pm).abs() + lhs.abs())
}

/// Right side of the derivative identity with shifted parameter or order (n >= 1).
fn shifted_rhs<T: Float>(r: &Fresh, n: usize) -> f64 {
    let nf = fl(n);
    let g = |f: &str, a: f64, b: f64| val::<T>(f, n - 1, a, b, r.x).0;
    match r.f.as_str() {
        "legendre_p" => nf.midpoint(1.0) * g("jacobi_p", 1.0, 1.0),
        "chebyshev_t" => nf * g("chebyshev_u", 0.0, 0.0),
        "chebyshev_u" => 2.0 * g("gegenbauer_c", 2.0, 0.0),
        "hermite_h" => 2.0 * nf * g("hermite_h", 0.0, 0.0),
        "hermite_he" => nf * g("hermite_he", 0.0, 0.0),
        "laguerre_l" => -g("gen_laguerre_l", 1.0, 0.0),
        "gen_laguerre_l" => -g("gen_laguerre_l", r.a + 1.0, 0.0),
        "gegenbauer_c" => 2.0 * r.a * g("gegenbauer_c", r.a + 1.0, 0.0),
        _ => (nf + r.a + r.b + 1.0) / 2.0 * g("jacobi_p", r.a + 1.0, r.b + 1.0),
    }
}

// Given fresh orders including zero and one, when recurrence and shifted-parameter
// derivative identities are compared, then D4.3 holds for every family.
fn recurrence_and_shift<T: Float>() {
    let e = eps::<T>();
    let mut failures = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for r in fresh_rows() {
        seen.insert(r.f.clone());
        let k = kmax::<T>(&r.f);
        for n in [0usize, 1, 2, 5, 9] {
            let (l, rh, sc) = recurrence_sides::<T>(&r, n);
            let tol = 16.0 * k * e * (fl(n) + 2.0) * (sc + 1.0);
            if !within((l - rh).abs(), tol) {
                failures.push(format!("{} n={n} x={}: recurrence {l} vs {rh}", r.f, r.x));
            }
            let d = val::<T>(&r.f, n, r.a, r.b, r.x).1;
            if n == 0 {
                if d != 0.0 {
                    failures.push(format!("{} n=0 x={}: derivative {d} not zero", r.f, r.x));
                }
                continue;
            }
            let s = shifted_rhs::<T>(&r, n);
            let tol = 16.0 * k * e * (fl(n) + 2.0).powi(2) * (d.abs().max(s.abs()) + 1.0);
            if !within((d - s).abs(), tol) {
                failures.push(format!(
                    "{} n={n} x={}: shifted derivative {d} vs {s}",
                    r.f, r.x
                ));
            }
        }
    }
    assert_eq!(seen.len(), 9, "all nine families");
    finish("d4.3 identities", &failures);
}

#[test]
fn d4_3_recurrence_and_shifted_parameter_identities_both_precisions() {
    recurrence_and_shift::<f64>();
    recurrence_and_shift::<f32>();
}

fn poch_ratio(c: f64, d: f64, n: usize) -> f64 {
    (0..n).map(|j| (c + fl(j)) / (d + fl(j))).product()
}

/// Collects the failed comparisons of D4.4 and D4.5 for one float type at the current (n, x).
struct Cmp {
    e: f64,
    n: usize,
    x: f64,
    failures: Vec<String>,
}

type P = (f64, f64);

impl Cmp {
    fn chk(&mut self, what: &str, l: P, r: P) {
        self.chk_s(what, l, r, 0.0);
    }

    fn chk_s(&mut self, what: &str, l: P, r: P, slack: f64) {
        let tol = 32.0 * self.e * (fl(self.n) + 2.0).powi(2);
        for (name, p, q) in [("value", l.0, r.0), ("derivative", l.1, r.1)] {
            if !within((p - q).abs(), tol * (p.abs().max(q.abs()) + 1.0) + slack) {
                let (n, x) = (self.n, self.x);
                self.failures
                    .push(format!("{what} n={n} x={x}: {name} {p} vs {q}"));
            }
        }
    }
}

// Given the reductions of D4.4, when all evaluation forms run, then values and derivatives agree.
fn reduce_identities<T: Float>(c: &mut Cmp) {
    let (n, x) = (c.n, c.x);
    let v = |f: &str, a: f64, b: f64| val::<T>(f, n, a, b, x);
    let sc = |s: f64, p: P| (s * p.0, s * p.1);
    c.chk(
        "jacobi(0,0)=legendre",
        v("jacobi_p", 0.0, 0.0),
        v("legendre_p", 0.0, 0.0),
    );
    c.chk(
        "gen_laguerre(0)=laguerre",
        v("gen_laguerre_l", 0.0, 0.0),
        v("laguerre_l", 0.0, 0.0),
    );
    c.chk(
        "gegenbauer(1/2)=legendre",
        v("gegenbauer_c", 0.5, 0.0),
        v("legendre_p", 0.0, 0.0),
    );
    c.chk(
        "gegenbauer(1)=u",
        v("gegenbauer_c", 1.0, 0.0),
        v("chebyshev_u", 0.0, 0.0),
    );
    let t = sc(poch_ratio(0.5, 1.0, n), v("chebyshev_t", 0.0, 0.0));
    c.chk("jacobi(-1/2)=t", v("jacobi_p", -0.5, -0.5), t);
    let u = sc(poch_ratio(1.5, 2.0, n), v("chebyshev_u", 0.0, 0.0));
    c.chk("jacobi(1/2)=u", v("jacobi_p", 0.5, 0.5), u);
    for a in [-0.25f64, 0.5, 1.5] {
        let g = sc(
            poch_ratio(a + 1.0, 2.0 * a + 1.0, n),
            v("gegenbauer_c", a + 0.5, 0.0),
        );
        c.chk("jacobi(a,a)=gegenbauer", v("jacobi_p", a, a), g);
    }
}

// Given the Jacobi reflection and Hermite scaling of D4.5, when run, then they agree.
fn reduce_reflection_scaling<T: Float>(c: &mut Cmp) {
    let (n, x, e) = (c.n, c.x, c.e);
    // Jacobi reflection: P(a,b)(-x) = (-1)^n P(b,a)(x); the derivative flips the sign.
    for (a, b) in [(0.5f64, -0.5f64), (1.5, 0.75), (-0.25, 2.5)] {
        let l = val::<T>("jacobi_p", n, b, a, x);
        let rv = val::<T>("jacobi_p", n, a, b, -x);
        c.chk("jacobi reflection", rv, (sign(n) * l.0, -sign(n) * l.1));
    }
    // Hermite scaling: He_n(x) = 2^(-n/2) H_n(x/sqrt 2); y is rounded, so the
    // rounding of y times the derivative is added as slack.
    let y = T::from_f64(x * core::f64::consts::FRAC_1_SQRT_2).to_f64();
    let h = val::<T>("hermite_h", n, 0.0, 0.0, y);
    let s = 2f64.powf(-fl(n) / 2.0);
    let rhs = (s * h.0, s * h.1 * core::f64::consts::FRAC_1_SQRT_2);
    let slack = 4.0 * e * y.abs().max(1.0) * h.1.abs() * s;
    c.chk_s(
        "hermite scaling",
        val::<T>("hermite_he", n, 0.0, 0.0, x),
        rhs,
        slack,
    );
}

// Given end points, when evaluated, then normalization and derivative values match formulas.
fn reduce_normalization<T: Float>(c: &mut Cmp) {
    let n = c.n;
    let nf = fl(n);
    let at = |f: &str, a: f64, x: f64| val::<T>(f, n, a, 0.0, x);
    c.x = 1.0;
    let pj = poch_ratio(1.75, 1.0, n);
    c.chk(
        "jacobi p(1)",
        (val::<T>("jacobi_p", n, 0.75, -0.5, 1.0).0, 0.0),
        (pj, 0.0),
    );
    c.chk(
        "legendre p'(1)",
        (0.0, at("legendre_p", 0.0, 1.0).1),
        (0.0, nf * (nf + 1.0) / 2.0),
    );
    c.chk(
        "chebyshev t'(1)",
        (0.0, at("chebyshev_t", 0.0, 1.0).1),
        (0.0, nf * nf),
    );
    c.x = 0.0;
    let pl = poch_ratio(2.25, 1.0, n);
    c.chk(
        "gen laguerre l(0)",
        (at("gen_laguerre_l", 1.25, 0.0).0, 0.0),
        (pl, 0.0),
    );
}

fn reductions<T: Float>() {
    let mut c = Cmp {
        e: eps::<T>(),
        n: 0,
        x: 0.0,
        failures: Vec::new(),
    };
    for x in [-0.8125f64, -0.3125, 0.1875, 0.6875, 0.96875] {
        for n in [0usize, 1, 2, 3, 6, 11] {
            (c.n, c.x) = (n, x);
            reduce_identities::<T>(&mut c);
            reduce_reflection_scaling::<T>(&mut c);
            reduce_normalization::<T>(&mut c);
        }
    }
    finish("d4.4 d4.5 reductions", &c.failures);
}

#[test]
fn d4_4_d4_5_reductions_scaling_and_reflection_both_precisions() {
    reductions::<f64>();
    reductions::<f32>();
}

// ---- R2 core boundary proofs (D3.1-D3.8, D3.10-D3.14) ----

/// Adjacent representable values, per type.
trait Edge: Float {
    fn up(self) -> Self;
    fn down(self) -> Self;
}
macro_rules! edge {
    ($t:ty, $next:path) => {
        impl Edge for $t {
            fn up(self) -> Self {
                $next(self, <$t>::INFINITY)
            }
            fn down(self) -> Self {
                $next(self, <$t>::NEG_INFINITY)
            }
        }
    };
}
edge!(f64, libm::nextafter);
edge!(f32, libm::nextafterf);

fn bad(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}
fn ls(name: &'static str, expected: usize, found: usize) -> Error {
    Error::LengthMismatch {
        name,
        expected,
        found,
    }
}
/// `a` with entry `i` set to `v`.
fn at<T: Copy>(mut a: [T; 3], i: usize, v: T) -> [T; 3] {
    a[i] = v;
    a
}
fn empty(name: &'static str) -> Error {
    Error::EmptySlice { name }
}
fn big(name: &'static str, value: usize) -> Error {
    Error::OrderTooLarge {
        name,
        value,
        max: MAX_ORDER,
    }
}
/// The call failed with exactly `e`.
#[track_caller]
fn ck<V: core::fmt::Debug>(r: R<V>, e: Error) {
    assert_eq!(r.unwrap_err(), e);
}
/// The call failed and the error names argument `name`.
#[track_caller]
fn ckn<V: core::fmt::Debug>(r: R<V>, name: &str) {
    assert_eq!(common::error_name(&r.unwrap_err()), Some(name));
}

const FAMILIES: &str = "legendre_p chebyshev_t chebyshev_u hermite_h hermite_he laguerre_l \
                        gen_laguerre_l gegenbauer_c jacobi_p";

fn d31<T: Edge>() {
    let (nan, inf) = (T::from_f64(f64::NAN), T::from_f64(f64::INFINITY));
    let (sub, tiny) = (T::MIN_POSITIVE.down(), T::MIN_POSITIVE);
    let finite = [
        T::ZERO,
        -T::ZERO,
        sub,
        -sub,
        T::MAX,
        -T::MAX,
        tiny,
        -tiny,
        T::EPSILON,
    ];
    let (h, mut out) = (T::from_f64(0.5), [T::ZERO; 3]);
    for f in FAMILIES.split_whitespace() {
        for x in [nan, inf, -inf] {
            ck(value::<T>(f, 2, h, h, x), bad("x", "must be finite"));
            ck(fill::<T>(f, h, h, x, &mut out), bad("x", "must be finite"));
        }
        for x in finite {
            // a finite x is never an input error (the value may overflow to infinity)
            value::<T>(f, 3, h, h, x).unwrap();
            fill::<T>(f, h, h, x, &mut out).unwrap();
        }
    }
    let pbad = || bad("alpha", "must be finite and greater than -1");
    for p in [nan, inf, -inf] {
        ck(gen_laguerre_l(2, p, h), pbad());
        ck(gen_laguerre_l_with_derivative(2, p, h), pbad());
        ckn(jacobi_p(2, p, h, h), "alpha");
        ckn(jacobi_p(2, h, p, h), "beta");
        ckn(gegenbauer_c(2, p, h), "lambda");
        ckn(jacobi_p(2, p, h, p), "alpha"); // parameters are checked before x
    }
}

fn order_errors<T: Edge>() {
    let (h, n, nan) = (T::from_f64(0.5), MAX_ORDER + 1, T::from_f64(f64::NAN));
    for f in FAMILIES.split_whitespace() {
        ck(value::<T>(f, n, h, h, h), big("n", n));
        ck(value::<T>(f, n, nan, h, nan), big("n", n)); // the order is checked first
        ck(value::<T>(f, usize::MAX, h, h, h), big("n", usize::MAX));
        value::<T>(f, MAX_ORDER, h, h, T::ZERO).unwrap();
    }
    let rc = |k| recurrence_coefficients::<T>(Family::Legendre, k);
    ck(rc(n), big("k", n));
    ck(rc(usize::MAX), big("k", usize::MAX));
    rc(MAX_ORDER).unwrap();
}

fn slice_limits<T: Edge>() {
    let h = T::from_f64(0.5);
    for f in FAMILIES.split_whitespace() {
        ck(fill::<T>(f, h, h, h, &mut []), empty("out"));
        let mut over = vec![T::ONE; MAX_ORDER + 2];
        ck(fill::<T>(f, h, h, h, &mut over), big("out", MAX_ORDER + 1));
        assert!(over.iter().all(|&v| v == T::ONE), "{f} untouched on error");
    }
    // a full MAX_ORDER + 1 slice is accepted; one family keeps the debug run short
    let mut out = vec![T::ZERO; MAX_ORDER + 1];
    fill::<T>("legendre_p", h, h, h, &mut out).unwrap();
    let (last, _) = value::<T>("legendre_p", MAX_ORDER, h, h, h).unwrap();
    assert_eq!(out[MAX_ORDER].to_f64().to_bits(), last.to_f64().to_bits());
}

fn param_thresholds<T: Edge>() {
    let (m1, h, x) = (-T::ONE, T::from_f64(0.5), T::from_f64(0.25));
    let (above, mut o) = (m1.up(), [T::ZERO; 3]);
    gen_laguerre_l(2, above, x).unwrap();
    gen_laguerre_l_with_derivative(2, above, x).unwrap();
    gen_laguerre_l_all(above, x, &mut o).unwrap();
    jacobi_p(2, above, h, x).unwrap();
    jacobi_p(2, h, above, x).unwrap();
    jacobi_p_with_derivative(2, h, above, x).unwrap();
    jacobi_p_all(above, above, x, &mut o).unwrap();
    for p in [m1, m1.down(), -T::MAX] {
        ckn(gen_laguerre_l(2, p, x), "alpha");
        ckn(gen_laguerre_l_with_derivative(2, p, x), "alpha");
        ckn(gen_laguerre_l_all(p, x, &mut o), "alpha");
        ckn(jacobi_p(2, p, h, x), "alpha");
        ckn(jacobi_p(2, h, p, x), "beta");
        ckn(jacobi_p_with_derivative(2, h, p, x), "beta");
        ckn(jacobi_p_all(p, h, x, &mut o), "alpha");
        ckn(jacobi_p_all(h, p, x, &mut o), "beta");
        let [a, b, c] = &mut [[T::ZERO; 2]; 3];
        ckn(gauss_gen_laguerre(p, a, b, c), "alpha");
    }
    let mh = -h;
    gegenbauer_c(2, mh.up(), x).unwrap();
    gegenbauer_c_with_derivative(2, mh.up(), x).unwrap();
    gegenbauer_c_all(mh.up(), x, &mut o).unwrap();
    for p in [mh, mh.down(), m1] {
        ckn(gegenbauer_c(2, p, x), "lambda");
        ckn(gegenbauer_c_with_derivative(2, p, x), "lambda");
        ckn(gegenbauer_c_all(p, x, &mut o), "lambda");
    }
    // signed zero is the same parameter as zero
    let j3 = |a: T| jacobi_p(3, a, a, x).unwrap().to_f64().to_bits();
    assert_eq!(j3(-T::ZERO), j3(T::ZERO));
}

fn jacobi_singular<T: Edge>() {
    // alpha = beta = -1/2 (alpha + beta = -1): P_n = T_n * binom(2n, n) / 4^n.
    let (m, tol) = (T::from_f64(-0.5), 16.0 * eps::<T>());
    for x in [-0.75, -0.25, 0.0, 0.3, 0.9] {
        let xt = T::from_f64(x);
        for (n, s) in [1.0, 0.5, 0.375, 0.3125, 0.273_437_5].iter().enumerate() {
            let got = jacobi_p(n, m, m, xt).unwrap().to_f64();
            let want = s * chebyshev_t(n, xt).unwrap().to_f64();
            assert!(
                (got - want).abs() <= tol * (1.0 + want.abs()),
                "n={n} x={x}"
            );
        }
    }
    // k = 0..2 coefficients are finite on and next to the singular sum.
    let q = T::from_f64(-0.25);
    for (alpha, beta) in [(m, m), (m.up(), m), (m.down(), m), (m, m.up()), (q, q + m)] {
        for k in 0..3 {
            let (a, b) = recurrence_coefficients(Family::Jacobi { alpha, beta }, k).unwrap();
            assert!(a.is_finite() && b.is_finite(), "k={k}");
        }
    }
    // limiting formula at k = 0: alpha_0 = (beta - alpha)/(alpha + beta + 2).
    let (alpha, beta) = (T::from_f64(0.25), T::from_f64(0.75));
    let (a0, _) = recurrence_coefficients(Family::Jacobi { alpha, beta }, 0).unwrap();
    assert!((a0.to_f64() - 0.5 / 3.0).abs() <= tol);
}

/// -1 or +1 for a signed infinity, 0 for a finite value.
fn sign_of<T: Float>(v: T) -> i8 {
    let x = v.to_f64();
    i8::from(x.is_infinite() && x > 0.0) - i8::from(x.is_infinite() && x < 0.0)
}

fn overflow<T: Edge>() {
    let (big, z) = (T::MAX, T::ZERO);
    for n in [3usize, 4, 5] {
        let neg = if n % 2 == 1 { -1 } else { 1 };
        for f in "hermite_h hermite_he chebyshev_t chebyshev_u legendre_p".split(' ') {
            let (p, d) = value::<T>(f, n, z, z, big).unwrap();
            assert_eq!(sign_of(p), 1, "{f} {n} +");
            let (m, _) = value::<T>(f, n, z, z, -big).unwrap();
            assert_eq!(sign_of(m), neg, "{f} {n} -");
            assert!(!d.is_nan() || f == "hermite_h", "{f} derivative");
        }
    }
    // Laguerre: (-x)^n / n! dominates for large |x|.
    let lag = |n, x| sign_of(laguerre_l(n, x).unwrap());
    assert_eq!((lag(3, big), lag(3, -big), lag(4, -big)), (-1, 1, 1));
    assert_eq!(hermite_he(1, big).unwrap(), big);
    assert_eq!(sign_of(hermite_h(2, big).unwrap()), 1);
}

fn solver_validation<T: Edge>() {
    let (z, o) = (T::ZERO, T::ONE);
    let (nan, inf) = (T::from_f64(f64::NAN), T::from_f64(f64::INFINITY));
    // gauss_from_recurrence: spec order nodes, weights, work, alpha, beta
    let r = |a: &[T], b: &[T], n: usize, w: usize, k: usize| {
        gauss_from_recurrence(a, b, &mut vec![z; n], &mut vec![z; w], &mut vec![z; k])
    };
    ck(r(&[z; 3], &[o; 3], 0, 3, 3), empty("nodes"));
    ck(r(&[z; 3], &[o; 3], 3, 2, 3), ls("weights", 3, 2));
    ck(r(&[z; 3], &[o; 3], 3, 3, 4), ls("work", 3, 4));
    ck(r(&[z; 2], &[o; 3], 3, 3, 3), ls("alpha", 3, 2));
    ck(r(&[z; 3], &[o; 4], 3, 3, 3), ls("beta", 3, 4));
    // multiple faults: the first in spec order wins
    ck(r(&[z; 1], &[o; 1], 3, 2, 5), ls("weights", 3, 2));
    ck(r(&[z; 1], &[o; 1], 3, 3, 5), ls("work", 3, 5));
    // invalid coefficient at first / middle / last position
    let abad = || bad("alpha", "must be finite");
    for pos in 0..3 {
        for v in [nan, inf, -inf] {
            ck(r(&at([z; 3], pos, v), &[o; 3], 3, 3, 3), abad());
        }
        for v in [nan, inf, z, -o, -inf] {
            ckn(r(&[z; 3], &at([o; 3], pos, v), 3, 3, 3), "beta");
        }
    }
    ck(r(&[nan; 3], &[nan; 3], 3, 3, 3), abad()); // alpha before beta
    // recurrence_table: empty alpha, then beta length, then family
    let (alpha, beta) = (-o, -o);
    let (fam, leg) = (Family::Jacobi { alpha, beta }, Family::Legendre);
    ck(recurrence_table::<T>(leg, &mut [], &mut []), empty("alpha"));
    let (mut a, mut b) = ([o; 2], [z; 3]);
    ck(recurrence_table(fam, &mut a, &mut b), ls("beta", 2, 3));
    ckn(recurrence_table(fam, &mut a, &mut [z; 2]), "alpha");
    assert_eq!(a, [o; 2], "no write on error");
}

type DiscreteFn<T> = fn(&[T], &[T], &mut [T], &mut [T], &mut [T]) -> R<()>;
type SeriesFn<T> = fn(&[T], T) -> R<T>;

fn discrete_validation<T: Edge>() {
    let (z, o) = (T::ZERO, T::ONE);
    let (nan, inf) = (T::from_f64(f64::NAN), T::from_f64(f64::INFINITY));
    let wbad = || bad("weights", "must be finite and positive");
    let xbad = || bad("nodes", "must be finite");
    let methods: [DiscreteFn<T>; 2] = [stieltjes::<T>, lanczos::<T>];
    for m in methods {
        let run = |x: &[T], w: &[T], na: usize, nb: usize, nw: usize| {
            m(x, w, &mut vec![z; na], &mut vec![z; nb], &mut vec![z; nw])
        };
        let x3 = [z, o, o + o];
        ck(run(&[], &[], 1, 1, 0), empty("nodes"));
        ck(run(&x3, &[o; 2], 2, 2, 6), ls("weights", 3, 2));
        ck(run(&x3, &[o; 3], 2, 3, 6), ls("beta", 2, 3));
        ck(run(&x3, &[o; 3], 4, 4, 6), ls("alpha", 3, 4));
        ck(run(&x3, &[o; 3], 0, 0, 6), ls("alpha", 3, 0));
        ck(run(&x3, &[o; 3], 2, 2, 5), ls("work", 6, 5));
        // multiple faults: lengths before values, weights before nodes
        ck(run(&[nan; 3], &[nan; 2], 2, 2, 6), ls("weights", 3, 2));
        ck(run(&[nan; 3], &[nan; 3], 2, 2, 6), wbad());
        ck(run(&[nan; 3], &[o; 3], 2, 2, 6), xbad());
        for pos in 0..3 {
            for w in [nan, inf, z, -o] {
                ck(run(&x3, &at([o; 3], pos, w), 2, 2, 6), wbad());
            }
            for v in [nan, inf, -inf] {
                ck(run(&at(x3, pos, v), &[o; 3], 2, 2, 6), xbad());
            }
        }
        run(&x3, &[o; 3], 3, 3, 6).unwrap(); // maximal alpha length equals the node count
    }
    // Stieltjes exhausted support: more coefficients than distinct nodes
    let h = T::from_f64(0.5);
    let r = stieltjes(&[o, o], &[h; 2], &mut [z; 2], &mut [z; 2], &mut [z; 4]);
    let reason = "discrete Stieltjes residual has no positive finite norm";
    ck(r, Error::NoConvergence { reason });
}

fn series_validation<T: Edge>() {
    let (z, o, h) = (T::ZERO, T::ONE, T::from_f64(0.5));
    let (nan, inf) = (T::from_f64(f64::NAN), T::from_f64(f64::INFINITY));
    let cbad = || bad("coeffs", "must be finite");
    let fs: [SeriesFn<T>; 2] = [chebyshev_series::<T>, legendre_series::<T>];
    for s in fs {
        ck(s(&[], z), empty("coeffs"));
        for pos in 0..3 {
            for v in [nan, inf, -inf] {
                let c = at([o; 3], pos, v);
                ck(s(&c, z), cbad());
                ck(s(&c, nan), cbad()); // coefficients before x
            }
        }
        ck(s(&[o; 3], nan), bad("x", "must be finite"));
        ck(s(&[o; 3], -inf), bad("x", "must be finite"));
        // cancellation: T_k(1) = P_k(1) = 1, so these sums are exactly zero
        assert_eq!(s(&[o, -o], o).unwrap(), z);
        assert_eq!(s(&[o, o, -o - o], o).unwrap(), z);
    }
    assert_eq!(chebyshev_series(&[z, z, o], h).unwrap().to_f64(), -0.5);
    assert_eq!(legendre_series(&[z, z, o], h).unwrap().to_f64(), -0.125);
}

fn fault_order<T: Edge>() {
    let (nan, z, h) = (T::from_f64(f64::NAN), T::ZERO, T::from_f64(0.5));
    let n = MAX_ORDER + 1;
    // evaluation: n, then parameters (alpha before beta), then x
    ckn(jacobi_p(n, nan, nan, nan), "n");
    ckn(jacobi_p(1, nan, nan, nan), "alpha");
    ckn(jacobi_p(1, z, nan, nan), "beta");
    ckn(jacobi_p(1, z, z, nan), "x");
    ckn(gen_laguerre_l(n, nan, nan), "n");
    ckn(gen_laguerre_l(1, nan, nan), "alpha");
    ckn(gegenbauer_c(n, -T::ONE, nan), "n");
    ckn(gegenbauer_c(1, -T::ONE, nan), "lambda");
    ckn(gegenbauer_c(1, h, nan), "x");
    // fill: empty or oversized slice reported before a bad parameter or x
    ck(legendre_p_all(nan, &mut []), empty("out"));
    let mut over = vec![z; n + 1];
    ck(legendre_p_all(nan, &mut over), big("out", n));
    ck(jacobi_p_all(nan, nan, nan, &mut []), empty("out"));
    ckn(jacobi_p_all(nan, nan, nan, &mut [z; 2]), "alpha");
    // rule: nodes, then weights length, then work length, then family parameter
    ck(gauss_legendre::<T>(&mut [], &mut [z; 2]), empty("nodes"));
    ck(
        gauss_legendre(&mut [z; 3], &mut [z; 2]),
        ls("weights", 3, 2),
    );
    let g = |a: T, b: T, n: usize, w: usize, k: usize| {
        gauss_jacobi(a, b, &mut vec![z; n], &mut vec![z; w], &mut vec![z; k])
    };
    ck(g(nan, nan, 0, 1, 1), empty("nodes"));
    ck(g(nan, nan, 3, 2, 1), ls("weights", 3, 2));
    ck(g(nan, nan, 3, 3, 1), ls("work", 3, 1));
    ckn(g(nan, nan, 3, 3, 3), "alpha");
    ckn(g(z, nan, 3, 3, 3), "beta");
    let [a, b] = &mut [[z; 2]; 2];
    ck(gauss_gegenbauer(nan, a, b, &mut [z; 1]), ls("work", 2, 1));
}

/// Each listed test runs its body in f64 and then in f32.
macro_rules! both_types {
    ($($(#[doc = $d:literal])* $name:ident => $body:ident;)*) => {
        $($(#[doc = $d])* #[test] fn $name() { $body::<f64>(); $body::<f32>(); })*
    };
}

both_types! {
    /// Given every float position and signed extreme, then payloads are exact (D3.1).
    d3_1_float_positions_both_types => d31;
    /// Given `MAX_ORDER` and one above, then n/k payloads are exact (D3.2).
    d3_2_order_limits_all_families => order_errors;
    /// Given empty, maximum and oversized output slices, then errors are exact (D3.3).
    d3_3_output_slice_limits => slice_limits;
    /// Given parameters at and next to their thresholds, then accept/reject is exact (D3.4).
    d3_4_parameter_thresholds => param_thresholds;
    /// Given Jacobi singular parameter sums, then limiting formulas hold (D3.5).
    d3_5_jacobi_singular_sums => jacobi_singular;
    /// Given signed overflow regimes, then infinities carry the correct sign (D3.6-D3.8).
    d3_6_to_8_signed_overflow => overflow;
    /// Given bad solver slices and coefficients, then the first failure is exact (D3.10-D3.11).
    d3_10_11_solver_validation => solver_validation;
    /// Given invalid discrete inputs at each position, then payloads are exact (D3.12).
    d3_12_discrete_validation => discrete_validation;
    /// Given invalid series coefficients and exact cancellation, then results are exact (D3.13).
    d3_13_series_validation => series_validation;
    /// Given multiple simultaneous faults, then the first documented fault is reported (D3.14).
    d3_14_multiple_fault_order => fault_order;
}

// generator: tools/sverif/fresh_points.py --tables; mpmath 1.3.0; numpy 2.3.5; 60 digits; 2026-12-07
// Pasted output of `python3 -I tools/sverif/fresh_points.py --tables` (no value typed).
// Tags: R recurrence (O9), G remaining Gauss rules (O7), M Jacobi matrices, S series (O10),
// D discrete measures (O11).
const FRESH_TABLES: &str = r"R	legendre	-	-	0	0.0	2.0
R	legendre	-	-	1	0.0	0.33333333333333333
R	legendre	-	-	2	0.0	0.26666666666666667
R	legendre	-	-	1095	0.0	0.25000005212569632
R	legendre	-	-	1381	0.0	0.25000003277122812
R	legendre	-	-	3503	0.0	0.2500000050933058
R	chebyshev_t	-	-	0	0.0	3.1415926535897932
R	chebyshev_t	-	-	1	0.0	0.5
R	chebyshev_t	-	-	2	0.0	0.25
R	chebyshev_t	-	-	1414	0.0	0.25
R	chebyshev_t	-	-	2195	0.0	0.25
R	chebyshev_t	-	-	2301	0.0	0.25
R	hermite_he	-	-	0	0.0	2.5066282746310005
R	hermite_he	-	-	1	0.0	1.0
R	hermite_he	-	-	2	0.0	2.0
R	hermite_he	-	-	1068	0.0	1068.0
R	hermite_he	-	-	2536	0.0	2536.0
R	laguerre	2.625	-	0	3.625	3.8244496633664258
R	laguerre	2.625	-	1	5.625	3.625
R	laguerre	2.625	-	2	7.625	9.25
R	laguerre	2.625	-	1574	3151.625	2481607.75
R	laguerre	2.625	-	1849	3701.625	3423654.625
R	laguerre	2.625	-	3653	7309.625	13353998.125
R	gegenbauer	-0.375	-	0	0.0	9.308740569746155
R	gegenbauer	-0.375	-	1	0.0	0.8
R	gegenbauer	-0.375	-	2	0.0	0.12307692307692308
R	gegenbauer	-0.375	-	224	0.0	0.24999741071599509
R	gegenbauer	-0.375	-	1678	0.0	0.24999995417070805
R	gegenbauer	-0.375	-	3402	0.0	0.24999998885631579
R	gegenbauer	4.125	-	0	0.0	0.84670905190810676
R	gegenbauer	4.125	-	1	0.0	0.097560975609756098
R	gegenbauer	4.125	-	2	0.0	0.14733698357391737
R	gegenbauer	4.125	-	2038	0.0	0.24999922685302834
R	gegenbauer	4.125	-	3731	0.0	0.24999976894254215
R	gegenbauer	4.125	-	3904	0.0	0.24999978894860288
R	jacobi	0.625	-0.375	0	-0.44444444444444444	2.6999077953037963
R	jacobi	0.625	-0.375	1	-0.026143790849673203	0.24691358024691358
R	jacobi	0.625	-0.375	2	-0.0094117647058823529	0.24913494809688581
R	jacobi	0.625	-0.375	572	-1.9060739189761333e-7	0.2499999880662157
R	jacobi	0.625	-0.375	744	-1.1272103997107804e-7	0.24999999294546742
R	jacobi	0.625	-0.375	1645	-2.3079070007410516e-8	0.24999999855668133
R	jacobi	1.75	1.75	0	0.0	1.1182642190865527
R	jacobi	1.75	1.75	1	0.0	0.15384615384615385
R	jacobi	1.75	1.75	2	0.0	0.19909502262443439
R	jacobi	1.75	1.75	1276	0.0	0.24999956933376163
R	jacobi	1.75	1.75	2880	0.0	0.24999991533187365
R	jacobi	1.75	1.75	3188	0.0	0.24999993089344268
R	jacobi	-0.875	3.5	0	0.94594594594594595	77.987190711079265
R	jacobi	-0.875	3.5	1	0.37480877103518613	0.018699780861943024
R	jacobi	-0.875	3.5	2	0.20098441345365053	0.12161378239732943
R	jacobi	-0.875	3.5	1851	8.3634306747567736e-7	0.24999954403248271
R	jacobi	-0.875	3.5	2154	6.1776802455146291e-7	0.24999966322335977
R	jacobi	-0.875	3.5	2339	5.239793088911814e-7	0.24999971436280082
G	gauss_lobatto_legendre	-	-	7	0	-1.0	0.047619047619047619	1.0	64	256	11	-1.2001367608463887e-99	0.18181818181818182	2.0
G	gauss_lobatto_legendre	-	-	7	1	-0.83022389627856693	0.27682604736156595	1.0	64	256	11	-1.2001367608463887e-99	0.18181818181818182	2.0
G	gauss_lobatto_legendre	-	-	7	2	-0.46884879347071421	0.43174538120986262	1.0	128	256	11	-1.2001367608463887e-99	0.18181818181818182	2.0
G	gauss_lobatto_legendre	-	-	7	3	0.0	0.48761904761904762	1.0	128	256	11	-1.2001367608463887e-99	0.18181818181818182	2.0
G	gauss_lobatto_legendre	-	-	7	4	0.46884879347071421	0.43174538120986262	1.0	128	256	11	-1.2001367608463887e-99	0.18181818181818182	2.0
G	gauss_lobatto_legendre	-	-	7	5	0.83022389627856693	0.27682604736156595	1.0	64	256	11	-1.2001367608463887e-99	0.18181818181818182	2.0
G	gauss_lobatto_legendre	-	-	7	6	1.0	0.047619047619047619	1.0	64	256	11	-1.2001367608463887e-99	0.18181818181818182	2.0
G	gauss_radau_legendre	-	-	7	0	-1.0	0.040816326530612245	1.0	64	256	12	0.15384615384615385	-1.2001367608463887e-99	2.0
G	gauss_radau_legendre	-	-	7	1	-0.85389134263948223	0.23922748922531241	1.0	64	256	12	0.15384615384615385	-1.2001367608463887e-99	2.0
G	gauss_radau_legendre	-	-	7	2	-0.538467724060109	0.38094987364423115	1.0	128	256	12	0.15384615384615385	-1.2001367608463887e-99	2.0
G	gauss_radau_legendre	-	-	7	3	-0.11734303754310026	0.44710982901456647	1.0	128	256	12	0.15384615384615385	-1.2001367608463887e-99	2.0
G	gauss_radau_legendre	-	-	7	4	0.3260306194376914	0.42470377900595561	1.0	128	256	12	0.15384615384615385	-1.2001367608463887e-99	2.0
G	gauss_radau_legendre	-	-	7	5	0.70384280066303142	0.31820423146730148	1.0	128	256	12	0.15384615384615385	-1.2001367608463887e-99	2.0
G	gauss_radau_legendre	-	-	7	6	0.94136714568043022	0.14898847111202064	1.0	64	256	12	0.15384615384615385	-1.2001367608463887e-99	2.0
G	gauss_hermite_e	-	-	9	0	-4.5127458633997827	5.60127244103113e-5	4.5127458633997827	128	256	17	0.0	5080998.1783839038	2.5066282746310005
G	gauss_hermite_e	-	-	9	1	-3.2054290028564699	0.0069913404977412173	4.5127458633997827	128	256	17	0.0	5080998.1783839038	2.5066282746310005
G	gauss_hermite_e	-	-	9	2	-2.0768479786778301	0.12512187656567728	4.5127458633997827	128	256	17	0.0	5080998.1783839038	2.5066282746310005
G	gauss_hermite_e	-	-	9	3	-1.0232556637891325	0.61186170252327769	4.5127458633997827	128	128	17	0.0	5080998.1783839038	2.5066282746310005
G	gauss_hermite_e	-	-	9	4	0.0	1.0185664100087875	4.5127458633997827	128	128	17	0.0	5080998.1783839038	2.5066282746310005
G	gauss_hermite_e	-	-	9	5	1.0232556637891325	0.61186170252327769	4.5127458633997827	128	128	17	0.0	5080998.1783839038	2.5066282746310005
G	gauss_hermite_e	-	-	9	6	2.0768479786778301	0.12512187656567728	4.5127458633997827	128	256	17	0.0	5080998.1783839038	2.5066282746310005
G	gauss_hermite_e	-	-	9	7	3.2054290028564699	0.0069913404977412173	4.5127458633997827	128	256	17	0.0	5080998.1783839038	2.5066282746310005
G	gauss_hermite_e	-	-	9	8	4.5127458633997827	5.60127244103113e-5	4.5127458633997827	128	256	17	0.0	5080998.1783839038	2.5066282746310005
G	gauss_laguerre	-	-	7	0	0.19304367656036241	0.4093189517012739	19.39572786226254	64	1024	13	6227020800.0	479001600.0	1.0
G	gauss_laguerre	-	-	7	1	1.026664895339192	0.42183127786171978	19.39572786226254	64	64	13	6227020800.0	479001600.0	1.0
G	gauss_laguerre	-	-	7	2	2.5678767449507462	0.14712634865750528	19.39572786226254	64	256	13	6227020800.0	479001600.0	1.0
G	gauss_laguerre	-	-	7	3	4.9003530845264846	0.02063351446871694	19.39572786226254	64	256	13	6227020800.0	479001600.0	1.0
G	gauss_laguerre	-	-	7	4	8.1821534445628608	0.0010740101432807455	19.39572786226254	64	256	13	6227020800.0	479001600.0	1.0
G	gauss_laguerre	-	-	7	5	12.734180291797814	1.5865464348564201e-5	19.39572786226254	64	256	13	6227020800.0	479001600.0	1.0
G	gauss_laguerre	-	-	7	6	19.39572786226254	3.1703154789955806e-8	19.39572786226254	128	256	13	6227020800.0	479001600.0	1.0
G	gauss_gen_laguerre	1.375	-	7	0	0.57620179597449714	0.23107523102140128	21.716727789104881	64	1024	13	238803572297.76671	16612422420.714206	1.2222561575898098
G	gauss_gen_laguerre	1.375	-	7	1	1.7734406735185407	0.56922776349109865	21.716727789104881	64	128	13	238803572297.76671	16612422420.714206	1.2222561575898098
G	gauss_gen_laguerre	1.375	-	7	2	3.6493142019771859	0.34567462490760524	21.716727789104881	64	128	13	238803572297.76671	16612422420.714206	1.2222561575898098
G	gauss_gen_laguerre	1.375	-	7	3	6.2960175883030421	0.071243363233237558	21.716727789104881	64	256	13	238803572297.76671	16612422420.714206	1.2222561575898098
G	gauss_gen_laguerre	1.375	-	7	4	9.8800815265269574	0.0049431810604352116	21.716727789104881	64	256	13	238803572297.76671	16612422420.714206	1.2222561575898098
G	gauss_gen_laguerre	1.375	-	7	5	14.733216424594896	9.1770576137137191e-5	21.716727789104881	64	256	13	238803572297.76671	16612422420.714206	1.2222561575898098
G	gauss_gen_laguerre	1.375	-	7	6	21.716727789104881	2.2329989476909769e-7	21.716727789104881	64	256	13	238803572297.76671	16612422420.714206	1.2222561575898098
G	gauss_gegenbauer	-0.375	-	7	0	-0.99393731142476245	3.164792941384524	0.99393731142476245	128	256	13	5.3095653830909396e-102	6.013543839852072	9.308740569746155
G	gauss_gegenbauer	-0.375	-	7	1	-0.81718934415158658	0.72899667292281005	0.99393731142476245	256	64	13	5.3095653830909396e-102	6.013543839852072	9.308740569746155
G	gauss_gegenbauer	-0.375	-	7	2	-0.45930040652004787	0.52208986036439774	0.99393731142476245	256	64	13	5.3095653830909396e-102	6.013543839852072	9.308740569746155
G	gauss_gegenbauer	-0.375	-	7	3	0.0	0.47698162040269152	0.99393731142476245	256	64	13	5.3095653830909396e-102	6.013543839852072	9.308740569746155
G	gauss_gegenbauer	-0.375	-	7	4	0.45930040652004787	0.52208986036439774	0.99393731142476245	256	64	13	5.3095653830909396e-102	6.013543839852072	9.308740569746155
G	gauss_gegenbauer	-0.375	-	7	5	0.81718934415158658	0.72899667292281005	0.99393731142476245	256	64	13	5.3095653830909396e-102	6.013543839852072	9.308740569746155
G	gauss_gegenbauer	-0.375	-	7	6	0.99393731142476245	3.164792941384524	0.99393731142476245	128	256	13	5.3095653830909396e-102	6.013543839852072	9.308740569746155
G	gauss_gegenbauer	2.625	-	9	0	-0.8970107417655104	0.0040393194090881523	0.8970107417655104	128	512	17	-1.211504935154021e-110	0.0019661292309358231	1.0433972946308877
G	gauss_gegenbauer	2.625	-	9	1	-0.73655772485565977	0.03593202289099181	0.8970107417655104	128	256	17	-1.211504935154021e-110	0.0019661292309358231	1.0433972946308877
G	gauss_gegenbauer	2.625	-	9	2	-0.52286275877975174	0.11946598492424367	0.8970107417655104	128	128	17	-1.211504935154021e-110	0.0019661292309358231	1.0433972946308877
G	gauss_gegenbauer	2.625	-	9	3	-0.2712685563289518	0.22496310021504271	0.8970107417655104	128	128	17	-1.211504935154021e-110	0.0019661292309358231	1.0433972946308877
G	gauss_gegenbauer	2.625	-	9	4	-1.0350527006597619e-171	0.27459643975215502	0.8970107417655104	128	128	17	-1.211504935154021e-110	0.0019661292309358231	1.0433972946308877
G	gauss_gegenbauer	2.625	-	9	5	0.2712685563289518	0.22496310021504271	0.8970107417655104	128	128	17	-1.211504935154021e-110	0.0019661292309358231	1.0433972946308877
G	gauss_gegenbauer	2.625	-	9	6	0.52286275877975174	0.11946598492424367	0.8970107417655104	128	128	17	-1.211504935154021e-110	0.0019661292309358231	1.0433972946308877
G	gauss_gegenbauer	2.625	-	9	7	0.73655772485565977	0.03593202289099181	0.8970107417655104	128	256	17	-1.211504935154021e-110	0.0019661292309358231	1.0433972946308877
G	gauss_gegenbauer	2.625	-	9	8	0.8970107417655104	0.0040393194090881523	0.8970107417655104	128	512	17	-1.211504935154021e-110	0.0019661292309358231	1.0433972946308877
G	gauss_jacobi	0.625	-0.375	7	0	-0.97241764649145988	0.55764003393921942	0.97241764649145988	64	256	13	-0.4135581141788087	0.45332331746523261	2.6999077953037963
G	gauss_jacobi	0.625	-0.375	7	1	-0.79888929201616057	0.65148169141735307	0.97241764649145988	128	128	13	-0.4135581141788087	0.45332331746523261	2.6999077953037963
G	gauss_jacobi	0.625	-0.375	7	2	-0.49154598680319599	0.59335459020591807	0.97241764649145988	128	64	13	-0.4135581141788087	0.45332331746523261	2.6999077953037963
G	gauss_jacobi	0.625	-0.375	7	3	-0.10176420647325246	0.45336188596080293	0.97241764649145988	128	64	13	-0.4135581141788087	0.45332331746523261	2.6999077953037963
G	gauss_jacobi	0.625	-0.375	7	4	0.30522529194614402	0.28291926361391672	0.97241764649145988	128	128	13	-0.4135581141788087	0.45332331746523261	2.6999077953037963
G	gauss_jacobi	0.625	-0.375	7	5	0.66130451735509127	0.13005640535273689	0.97241764649145988	128	128	13	-0.4135581141788087	0.45332331746523261	2.6999077953037963
G	gauss_jacobi	0.625	-0.375	7	6	0.90685925230739502	0.0310939248138492	0.97241764649145988	64	256	13	-0.4135581141788087	0.45332331746523261	2.6999077953037963
G	gauss_jacobi	1.75	1.75	9	0	-0.90906657351432354	0.0057916740267641492	0.90906657351432354	128	512	17	-3.5136177450031754e-110	0.003445041070404807	1.1182642190865527
G	gauss_jacobi	1.75	1.75	9	1	-0.75154503100061809	0.04407139942479766	0.90906657351432354	128	256	17	-3.5136177450031754e-110	0.003445041070404807	1.1182642190865527
G	gauss_jacobi	1.75	1.75	9	2	-0.53589125236293537	0.13243988276333444	0.90906657351432354	128	128	17	-3.5136177450031754e-110	0.003445041070404807	1.1182642190865527
G	gauss_jacobi	1.75	1.75	9	3	-0.27874030550622111	0.23563144328085761	0.90906657351432354	128	128	17	-3.5136177450031754e-110	0.003445041070404807	1.1182642190865527
G	gauss_jacobi	1.75	1.75	9	4	0.0	0.28239542009504501	0.90906657351432354	128	128	17	-3.5136177450031754e-110	0.003445041070404807	1.1182642190865527
G	gauss_jacobi	1.75	1.75	9	5	0.27874030550622111	0.23563144328085761	0.90906657351432354	128	128	17	-3.5136177450031754e-110	0.003445041070404807	1.1182642190865527
G	gauss_jacobi	1.75	1.75	9	6	0.53589125236293537	0.13243988276333444	0.90906657351432354	128	128	17	-3.5136177450031754e-110	0.003445041070404807	1.1182642190865527
G	gauss_jacobi	1.75	1.75	9	7	0.75154503100061809	0.04407139942479766	0.90906657351432354	128	256	17	-3.5136177450031754e-110	0.003445041070404807	1.1182642190865527
G	gauss_jacobi	1.75	1.75	9	8	0.90906657351432354	0.0057916740267641492	0.90906657351432354	128	512	17	-3.5136177450031754e-110	0.003445041070404807	1.1182642190865527
M	0	A	0.671875	0.21875	0.890625	-0.4375	-0.984375
M	0	B	0.75	0.359375	0.671875	0.375	0.484375
M	0	X	-1.5238698862815743	-0.60564685800778687	-0.033811138245685391	0.83591918896423813	1.6867836935708084
M	0	W	0.00051252861557936033	0.082438967235464504	0.078906738368338927	0.51099068374174657	0.077151082038870643
M	0	K	64	64
M	1	A	-0.546875	0.8125	0.65625	0.1875	-0.40625	-0.78125	-0.828125	-0.78125
M	1	B	1.953125	0.640625	0.5625	0.8125	0.984375	0.96875	0.296875	0.796875
M	1	X	-2.0787534411613345	-1.5889232421069383	-1.0196416623180574	-0.6229375679617991	0.067261072283224936	0.44158474183782138	1.1695085566569284	1.9444015427701546
M	1	W	0.00039223503534122333	0.0050663274806822472	1.1892571462545201	0.32595010344891258	0.090236759128504924	0.13237235702249319	0.14988264198837703	0.059967429641168752
M	1	K	64	64
S	0	C	-0.46875	1.921875	1.578125
S	0	V	-0.5625	-1.589874267578125	-2.1292724609375
S	0	V	0.421875	-0.025712966918945313	-0.67433929443359375
S	0	V	0.953125	2.7244396209716797	2.6521987915039063
S	1	C	-0.578125	1.078125	-1.4375	0.1875	-0.46875	-1.765625	0.890625
S	1	V	0.71875	0.48274601367211289	1.7500829068012536
S	1	V	-0.734375	-2.5441389425539143	-2.5806342680516536
S	1	V	0.609375	0.56860353828641053	1.5464400493729045
S	2	C	1.296875	-1.875	-0.59375	0.59375	0.9375	-1.5	0.390625	1.09375	-1.796875	0.0625	1.296875	-0.484375
S	2	V	0.59375	-0.37318598332019051	-1.2252529788646052
S	2	V	-0.421875	3.3919290802538832	7.2276131633158891
S	2	V	-0.75	1.5307792911044089	-0.71908950805664063
D	0	X	-0.84375	-0.390625	0.5	0.6875	0.9375	1.515625
D	0	W	1.046875	1.21875	1.359375	0.328125	0.15625	1.78125
D	0	A	0.4060842175066313	0.36440131198872177	0.35598717607357454	-0.19592184211901437	0.73661022511413995	0.73908891143594682
D	0	B	5.890625	0.79513943703871131	0.43282123274058828	0.25789308285609974	0.10309010493902461	0.01682194510782721
D	0	K	64
D	1	X	-1.953125	-1.234375	-0.71875	-0.609375	-0.5625	-0.484375	1.265625	1.671875	2.1875
D	1	W	0.3125	0.796875	1.171875	0.4375	0.96875	0.296875	1.546875	0.234375	0.28125
D	1	A	-0.070574935400516796	0.46744477783145335	-0.4583456719219557	0.81296769770919482	-0.83720645936723901
D	1	B	6.046875	1.3228186576598795	0.90051784886111906	2.0710975853785545	0.5899509594791402
D	1	K	64
D	2	X	-1.5625	-1.546875	-1.484375	-0.4375	-0.015625	0.3125	1.234375	1.421875	1.71875	2.109375	2.59375	2.671875
D	2	W	0.859375	1.703125	1.5625	0.25	1.1875	1.140625	1.875	0.28125	0.640625	0.875	0.5625	1.125
D	2	A	0.33640301165803109	0.41207751824600942	0.89658945675982569	0.98298192111073784	0.87790588314883148	0.061670561630037871	0.03210835398275368	1.2755252962618614	0.92761963034189119	1.2562292806917748	-0.97898973181747665	0.93550381798572217
D	2	B	12.0625	2.4404032225192654	1.3092587213260045	0.83521155918887647	0.45920588929834372	1.3846823495935711	0.99832923930492934	1.1877723384416612	0.68291985231178368	0.98879468228171461	0.17406881512872134	1.2466217343570168
D	2	K	256";

/// Rows of `FRESH_TABLES` with the given tag, split into fields (tag dropped).
fn table(tag: &str) -> Vec<Vec<&'static str>> {
    FRESH_TABLES
        .lines()
        .filter(|l| l.split('\t').next() == Some(tag))
        .map(|l| l.split('\t').skip(1).collect())
        .collect()
}

fn count(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap())
}

fn floats<T: Float>(fields: &[&str]) -> Vec<T> {
    fields.iter().map(|f| T::from_f64(num(f))).collect()
}

fn family_of<T: Float>(name: &str, a: &str, b: &str) -> Family<T> {
    let (a, b) = (
        T::from_f64(opt(a).unwrap_or(0.0)),
        T::from_f64(opt(b).unwrap_or(0.0)),
    );
    match name {
        "legendre" => Family::Legendre,
        "chebyshev_t" => Family::ChebyshevT,
        "hermite_he" => Family::HermiteHe,
        "laguerre" => Family::Laguerre { alpha: a },
        "gegenbauer" => Family::Gegenbauer { lambda: a },
        "jacobi" => Family::Jacobi { alpha: a, beta: b },
        _ => panic!("unknown family {name}"),
    }
}

fn fresh_recurrence<T: Float>() {
    let e = eps::<T>();
    let rows = table("R");
    assert!(rows.len() >= 40, "too few fresh recurrence rows");
    let mut failures = Vec::new();
    for r in &rows {
        let family = family_of::<T>(r[0], r[1], r[2]);
        let k: usize = r[3].parse().unwrap();
        let (oa, ob) = (num(r[4]), num(r[5]));
        let factor = if matches!(r[0], "gegenbauer" | "jacobi") {
            64.0
        } else {
            16.0
        };
        let (ya, yb) = recurrence_coefficients(family, k).unwrap();
        let mut ta = vec![T::ZERO; k + 1];
        let mut tb = vec![T::ZERO; k + 1];
        recurrence_table(family, &mut ta, &mut tb).unwrap();
        let at = format!("{} a={} b={} k={k}", r[0], r[1], r[2]);
        for (src, a, b) in [("scalar", ya, yb), ("table", ta[k], tb[k])] {
            let (a, b) = (a.to_f64(), b.to_f64());
            if !within((a - oa).abs(), factor * e * (oa.abs() + ob.sqrt())) {
                failures.push(format!("{at}: {src} alpha {a} oracle {oa} (O9)"));
            }
            if !within((b - ob).abs(), factor * e * ob) {
                failures.push(format!("{at}: {src} beta {b} oracle {ob} (O9)"));
            }
        }
        // D4.6: positive beta for every admissible parameter, exact zero alpha when symmetric.
        assert!(
            yb > T::ZERO && tb.iter().all(|&b| b > T::ZERO),
            "{at}: beta not positive"
        );
        if family.is_symmetric() {
            assert!(
                ta.iter().all(|&a| a == T::ZERO),
                "{at}: symmetric alpha not zero"
            );
            assert_eq!(ya, T::ZERO, "{at}: symmetric scalar alpha not zero");
        }
    }
    finish("FRESH_TABLES recurrence", &failures);
}

// Given fresh coefficient indices and parameters (negative admissible lambda, equal and
// unequal Jacobi parameters), when the scalar and table forms run, then they meet the
// independent O9 bound, beta is positive and alpha is exactly zero for symmetric families
// (D2.3, D4.6).
#[test]
fn fresh_recurrence_both_precisions() {
    fresh_recurrence::<f64>();
    fresh_recurrence::<f32>();
}

fn fresh_rules<T: Float>() {
    let e = eps::<T>();
    let rows = table("G");
    let mut rules = 0;
    let mut start = 0;
    while start < rows.len() {
        let head = &rows[start];
        let (name, pa, pb) = (head[0], head[1], head[2]);
        let n: usize = head[3].parse().unwrap();
        let group = &rows[start..start + n];
        start += n;
        rules += 1;
        let a = T::from_f64(opt(pa).unwrap_or(0.0));
        let b = T::from_f64(opt(pb).unwrap_or(0.0));
        let mut x = vec![T::ZERO; n];
        let mut w = vec![T::ZERO; n];
        rule_call(name, a, b, &mut x, &mut w).unwrap();
        let at = format!("{name} a={pa} b={pb} n={n}");
        let s = num(group[0][7]);
        let mass = num(group[0][13]);
        let (mut cum_y, mut cum_o, mut kwmax) = (0.0, 0.0, 0.0f64);
        for (i, r) in group.iter().enumerate() {
            let (ox, ow, kx, kw) = (num(r[5]), num(r[6]), num(r[8]), num(r[9]));
            let (yx, yw) = (x[i].to_f64(), w[i].to_f64());
            fresh_or_agrees::<T>(
                name,
                (opt(pa), opt(pb)),
                (n, i),
                (ox, ow),
                (kx * e * s, kw * e * ow),
            );
            // D2.6/D2.8/D4.7: O7 nodes and relative weights, also for the small weights.
            assert!(
                within((yx - ox).abs(), kx * e * s),
                "{at} i={i}: O7 node {yx} oracle {ox}"
            );
            assert!(
                within((yw - ow).abs(), kw * e * ow),
                "{at} i={i}: O7 weight {yw} oracle {ow}"
            );
            assert!(w[i] > T::ZERO, "{at} i={i}: weight not positive");
            kwmax = kwmax.max(kw);
            // D4.10: normalized cumulative mass follows the oracle partial sums.
            cum_y += yw / mass;
            cum_o += ow / mass;
            assert!(
                within((cum_y - cum_o).abs(), kw * e * (count(i) + 1.0) * cum_o),
                "{at} i={i}: cumulative mass {cum_y} oracle {cum_o}"
            );
            assert!(cum_y > 0.0 && cum_y <= 1.0 + kwmax * e * count(n));
        }
        assert!(
            within((cum_y - 1.0).abs(), kwmax * e * count(n)),
            "{at}: total mass"
        );
        assert!(x.windows(2).all(|p| p[0] < p[1]), "{at}: nodes not rising");
        rule_shape(name, (pa, pb), group, (&x, &w), (s, kwmax));
    }
    assert_eq!(rules, 9);
}

/// Support, symmetry and top-degree moment checks of one fresh rule (D4.7-D4.9).
fn rule_shape<T: Float>(
    name: &str,
    (pa, pb): (&str, &str),
    group: &[Vec<&str>],
    (x, w): (&[T], &[T]),
    (s, kwmax): (f64, f64),
) {
    let e = eps::<T>();
    let n = x.len();
    let at = format!("{name} a={pa} b={pb} n={n}");
    // D4.7: support of the weight.
    let (lo, hi) = if name.contains("laguerre") {
        (0.0, f64::INFINITY)
    } else if name.contains("hermite") {
        (f64::NEG_INFINITY, f64::INFINITY)
    } else {
        (-1.0, 1.0)
    };
    assert!(
        x.iter().all(|v| v.to_f64() >= lo && v.to_f64() <= hi),
        "{at}: support"
    );
    if name.contains("lobatto") {
        assert!(x[0] == -T::ONE && x[n - 1] == T::ONE, "{at}: Lobatto ends");
    }
    if name.contains("radau") {
        assert!(x[0] == -T::ONE, "{at}: Radau end");
    }
    // D4.8: symmetric weights give mirrored nodes and equal mirrored weights.
    let symmetric = name.contains("lobatto")
        || name.contains("hermite")
        || name == "gauss_gegenbauer"
        || (name == "gauss_jacobi" && pa == pb);
    if symmetric {
        for i in 0..n {
            let (kx, kw) = (num(group[i][8]), num(group[i][9]));
            let (u, v) = (x[i].to_f64(), x[n - 1 - i].to_f64());
            assert!(
                within((u + v).abs(), 2.0 * kx * e * s),
                "{at} i={i}: node symmetry"
            );
            let (p, q) = (w[i].to_f64(), w[n - 1 - i].to_f64());
            assert!(
                within((p - q).abs(), 2.0 * kw * e * p),
                "{at} i={i}: weight symmetry"
            );
        }
    }
    // D4.9: the top two promised degrees integrate exactly (to rounding).
    let deg: i32 = group[0][10].parse().unwrap();
    for (j, mu) in [(deg, num(group[0][11])), (deg - 1, num(group[0][12]))] {
        let got: f64 = (0..n).map(|i| w[i].to_f64() * x[i].to_f64().powi(j)).sum();
        let size: f64 = (0..n)
            .map(|i| w[i].to_f64() * x[i].to_f64().abs().powi(j))
            .sum();
        let k = kwmax.max(num(group[0][8])) * (f64::from(j) + count(n));
        assert!(
            within((got - mu).abs(), k * e * size),
            "{at} j={j}: moment {got} oracle {mu}"
        );
    }
}

// Given fresh orders and parameters of the remaining rules, when every Gauss rule runs in
// both types, then nodes, relative small weights, support, symmetry, the top two moments and
// the normalized cumulative mass meet O7 (D2.6, D2.8, D4.7-D4.10).
#[test]
fn fresh_remaining_rules_both_precisions() {
    fresh_rules::<f64>();
    fresh_rules::<f32>();
}

fn fresh_matrices<T: Float>() {
    let e = eps::<T>();
    let rows = table("M");
    assert_eq!(rows.len(), 10);
    for m in rows.chunks(5) {
        let (alpha, beta) = (floats::<T>(&m[0][2..]), floats::<T>(&m[1][2..]));
        let (ox, ow) = (floats::<f64>(&m[2][2..]), floats::<f64>(&m[3][2..]));
        let (kx, kw) = (num(m[4][2]), num(m[4][3]));
        let n = alpha.len();
        let (mut x, mut w, mut work) = (vec![T::ZERO; n], vec![T::ZERO; n], vec![T::ZERO; n]);
        gauss_from_recurrence(&alpha, &beta, &mut x, &mut w, &mut work).unwrap();
        let s = ox.iter().fold(0.0f64, |a, v| a.max(v.abs()));
        for i in 0..n {
            let (yx, yw) = (x[i].to_f64(), w[i].to_f64());
            assert!(
                within((yx - ox[i]).abs(), kx * e * s),
                "matrix n={n} i={i}: node {yx} oracle {}",
                ox[i]
            );
            assert!(
                within((yw - ow[i]).abs(), kw * e * ow[i]),
                "matrix n={n} i={i}: weight {yw} oracle {}",
                ow[i]
            );
            assert!(w[i] > T::ZERO);
        }
    }
}

// Given fresh arbitrary Jacobi matrices with positive beta, when gauss_from_recurrence runs,
// then eigenvalues and first-component weights meet an independent 60-digit eigensolver at
// the O7 form (D2.7).
#[test]
fn fresh_jacobi_matrices_both_precisions() {
    fresh_matrices::<f64>();
    fresh_matrices::<f32>();
}

fn fresh_series<T: Float>() {
    let e = eps::<T>();
    let rows = table("S");
    let mut cases = 0;
    let mut coeffs: Vec<T> = Vec::new();
    for r in &rows {
        if r[1] == "C" {
            coeffs = floats::<T>(&r[2..]);
            continue;
        }
        cases += 1;
        let x = T::from_f64(num(r[2]));
        let size: f64 = coeffs.iter().map(|c| c.to_f64().abs()).sum();
        let bound = 16.0 * e * size;
        let leg = legendre_series(&coeffs, x).unwrap().to_f64();
        let che = chebyshev_series(&coeffs, x).unwrap().to_f64();
        // D2.9: independent O10 comparison.
        assert!(
            within((leg - num(r[3])).abs(), bound),
            "legendre series x={x}: {leg} oracle {}",
            r[3]
        );
        assert!(
            within((che - num(r[4])).abs(), bound),
            "chebyshev series x={x}: {che} oracle {}",
            r[4]
        );
        // D4.13: cancellation is exact (Clenshaw is odd in the coefficients).
        let neg: Vec<T> = coeffs.iter().map(|&c| -c).collect();
        assert_eq!(
            legendre_series(&neg, x).unwrap(),
            -legendre_series(&coeffs, x).unwrap()
        );
        assert_eq!(
            chebyshev_series(&neg, x).unwrap(),
            -chebyshev_series(&coeffs, x).unwrap()
        );
        // D4.13: additivity of c and its reverse.
        let rev: Vec<T> = coeffs.iter().rev().copied().collect();
        let sum: Vec<T> = coeffs.iter().zip(&rev).map(|(&p, &q)| p + q).collect();
        for f in [legendre_series::<T>, chebyshev_series::<T>] {
            let lhs = f(&sum, x).unwrap().to_f64();
            let rhs = f(&coeffs, x).unwrap().to_f64() + f(&rev, x).unwrap().to_f64();
            assert!(
                within((lhs - rhs).abs(), 3.0 * 2.0 * bound),
                "additivity x={x}"
            );
        }
        // D4.13: each one-hot vector reproduces the single polynomial.
        for k in 0..coeffs.len() {
            let mut hot = vec![T::ZERO; coeffs.len()];
            hot[k] = T::ONE;
            let p = legendre_p(k, x).unwrap().to_f64();
            let t = chebyshev_t(k, x).unwrap().to_f64();
            let lp = legendre_series(&hot, x).unwrap().to_f64();
            let lt = chebyshev_series(&hot, x).unwrap().to_f64();
            assert!(
                within((lp - p).abs(), 2.0 * 16.0 * e),
                "one-hot legendre k={k} x={x}"
            );
            assert!(
                within((lt - t).abs(), 2.0 * 16.0 * e),
                "one-hot chebyshev k={k} x={x}"
            );
        }
    }
    assert_eq!(cases, 9);
}

// Given fresh coefficient vectors and points, when both series run, then they meet O10 against
// 60-digit direct sums, and one-hot, additivity and exact cancellation hold (D2.9, D4.13).
#[test]
fn fresh_series_both_precisions() {
    fresh_series::<f64>();
    fresh_series::<f32>();
}

type Method<T> = fn(&[T], &[T], &mut [T], &mut [T], &mut [T]) -> R<()>;

fn discrete_run<T: Float>(method: Method<T>, x: &[T], w: &[T], n: usize) -> (Vec<T>, Vec<T>) {
    let (mut a, mut b, mut work) = (
        vec![T::ZERO; n],
        vec![T::ZERO; n],
        vec![T::ZERO; 2 * x.len()],
    );
    method(x, w, &mut a, &mut b, &mut work).unwrap();
    (a, b)
}

fn o11<T: Float>(
    at: &str,
    y: (&[T], &[T]),
    o: (&[f64], &[f64]),
    k: f64,
    failures: &mut Vec<String>,
) {
    let e = eps::<T>();
    for i in 0..o.0.len() {
        let (ya, yb) = (y.0[i].to_f64(), y.1[i].to_f64());
        let (oa, ob) = (o.0[i], o.1[i]);
        if !within((ya - oa).abs(), k * e * (oa.abs() + ob.sqrt())) {
            failures.push(format!("{at} i={i}: alpha {ya} reference {oa}"));
        }
        if !within((yb - ob).abs(), k * e * ob) {
            failures.push(format!("{at} i={i}: beta {yb} reference {ob}"));
        }
    }
}

fn fresh_discrete<T: Float>() {
    let e = eps::<T>();
    let rows = table("D");
    assert_eq!(rows.len(), 15);
    let mut failures = Vec::new();
    for d in rows.chunks(5) {
        let (x, w) = (floats::<T>(&d[0][2..]), floats::<T>(&d[1][2..]));
        let (oa, ob) = (floats::<f64>(&d[2][2..]), floats::<f64>(&d[3][2..]));
        let k = num(d[4][2]);
        let (m, n) = (x.len(), oa.len());
        let methods: [(&str, Method<T>); 2] =
            [("stieltjes", stieltjes::<T>), ("lanczos", lanczos::<T>)];
        for (name, method) in methods {
            let at = format!("{name} m={m} n={n}");
            // D2.10: independent O11 comparison.
            let (a, b) = discrete_run(method, &x, &w, n);
            o11::<T>(&at, (&a, &b), (&oa, &ob), k, &mut failures);
            // D4.12: a permutation of the measure gives the same coefficients.
            let order: Vec<usize> = (0..m).map(|i| (i * 5 + 3) % m).collect();
            let mut seen = order.clone();
            seen.sort_unstable();
            seen.dedup();
            let order = if seen.len() == m {
                order
            } else {
                (0..m).rev().collect()
            };
            let px: Vec<T> = order.iter().map(|&i| x[i]).collect();
            let pw: Vec<T> = order.iter().map(|&i| w[i]).collect();
            let (pa, pb) = discrete_run(method, &px, &pw, n);
            o11::<T>(
                &format!("{at} permuted"),
                (&pa, &pb),
                (&oa, &ob),
                k,
                &mut failures,
            );
            // D4.12: positive mass scaling multiplies beta_0 only.
            for c in [4.0, 3.0] {
                let sw: Vec<T> = w.iter().map(|&v| v * T::from_f64(c)).collect();
                let (sa, sb) = discrete_run(method, &x, &sw, n);
                let mut scaled = ob.clone();
                scaled[0] *= c;
                o11::<T>(
                    &format!("{at} scaled {c}"),
                    (&sa, &sb),
                    (&oa, &scaled),
                    2.0 * k,
                    &mut failures,
                );
            }
            // D4.11: with n = m the full measure is reconstructed by the Gauss solver.
            if n == m {
                let (mut gx, mut gw, mut work) =
                    (vec![T::ZERO; m], vec![T::ZERO; m], vec![T::ZERO; m]);
                gauss_from_recurrence(&a, &b, &mut gx, &mut gw, &mut work).unwrap();
                let s = x.iter().fold(0.0f64, |acc, v| acc.max(v.to_f64().abs()));
                let mass: f64 = w.iter().map(|v| v.to_f64()).sum();
                for i in 0..m {
                    let (dx, dw) = ((gx[i] - x[i]).to_f64().abs(), (gw[i] - w[i]).to_f64().abs());
                    if !within(dx, k * count(m) * e * s) || !within(dw, k * count(m) * e * mass) {
                        failures.push(format!(
                            "{at} i={i}: reconstruction {} {} of {} {}",
                            gx[i], gw[i], x[i], w[i]
                        ));
                    }
                }
            }
        }
    }
    finish("FRESH_TABLES discrete", &failures);
}

// Given fresh distinct positive measures, when both discrete methods run, then they meet O11
// against a 60-digit Stieltjes procedure, are invariant under permutation, scale only beta_0
// with the mass, and n = m reconstructs the measure (D2.10, D4.11, D4.12).
#[test]
fn fresh_discrete_measures_both_precisions() {
    fresh_discrete::<f64>();
    fresh_discrete::<f32>();
}

fn source(path: &str) -> String {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(root.join(path)).unwrap()
}

// Given the latest finding and citation tables, when offline follow-ups are read,
// then every finding has evidence or a blocker, and every unread DLMF citation
// names the page and comparison needed to finish the independent source read.
#[test]
fn open_findings_have_actionable_offline_dispositions() {
    let followups = source("docs/sverif/followups.md");
    let report = source("docs/sverif/report.md");
    for finding in ["F1", "F2", "F3", "F4 / D6.2", "F5", "F6", "Binding GAPs"] {
        let marker = format!("| {finding} |");
        let row = followups
            .lines()
            .find(|line| line.starts_with(&marker))
            .unwrap_or_else(|| panic!("{finding}: missing disposition"));
        let cells: Vec<_> = row.split('|').map(str::trim).collect();
        assert_eq!(cells.len(), 5, "{finding}: malformed disposition");
        assert!(!cells[3].is_empty(), "{finding}: missing proof or reason");
        if finding == "F4 / D6.2" {
            assert!(cells[2].contains("cannot be closed"));
        } else {
            assert!(cells[2].contains("repaired"));
        }
    }
    let citations = report
        .split("| Citation in item docs | Files under src/ | Read in this audit |")
        .nth(1)
        .unwrap();
    let mut count = 0;
    for row in citations
        .lines()
        .skip(2)
        .take_while(|line| line.starts_with('|'))
    {
        let cells: Vec<_> = row.split('|').map(str::trim).collect();
        let label = cells[1];
        let marker = format!("| {label} |");
        let disposition = followups
            .lines()
            .find(|line| line.starts_with(&marker))
            .unwrap_or_else(|| panic!("{label}: missing citation blocker"));
        assert!(cells[3].contains("unread"), "{label}: source read changed");
        assert!(
            disposition.contains("unread:"),
            "{label}: missing unread reason"
        );
        let section = if label.starts_with("3.5.") {
            Some("3.5")
        } else if label.starts_with("18.9.") || label == "Table 18.9.1" {
            Some("18.9")
        } else if label == "Table 18.3.1" {
            Some("18.3")
        } else {
            None
        };
        if let Some(section) = section {
            assert!(
                disposition.contains(&format!("https://dlmf.nist.gov/{section}")),
                "{label}: missing DLMF page address"
            );
            assert!(
                disposition.contains("compare"),
                "{label}: missing comparison"
            );
        }
        count += 1;
    }
    assert!(count > 0, "citation audit table is empty");
    assert!(!followups.contains("NEEDS_INPUT.json"));
    assert!(!followups.contains("requested."));
}

fn core_files() -> Vec<String> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    for dir in ["src", "src/batch"] {
        for entry in std::fs::read_dir(root.join(dir)).unwrap() {
            let name = entry.unwrap().file_name().into_string().unwrap();
            if std::path::Path::new(&name)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("rs"))
            {
                files.push(format!("{dir}/{name}"));
            }
        }
    }
    files.sort();
    files
}

/// The text of a source file before its unit-test module.
fn without_tests(text: &str) -> &str {
    text.find("mod tests").map_or(text, |cut| &text[..cut])
}

// Given each core module, when its source is scanned, then it holds no
// allocation, no unsafe outside src/simd/, and the crate metadata keeps
// libm only and forbid(unsafe_code) (D1.30).
#[test]
fn core_sources_allocate_nothing_and_confine_unsafe() {
    let cargo = source("Cargo.toml");
    let deps = cargo.split("[dependencies]").nth(1).unwrap();
    let deps = deps.split("\n[").next().unwrap();
    let names: Vec<_> = deps
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();
    // Owner exception 2026-12-25: the shared number crate, alias `num_core`.
    assert_eq!(
        names,
        [
            "libm = \"=0.2.16\"",
            "num_core = { package = \"ricemath-core\", version = \"0.1.3\" }"
        ]
    );
    assert!(
        source("src/lib.rs").contains("#![cfg_attr(not(feature = \"simd\"), forbid(unsafe_code))]")
    );
    for file in core_files() {
        let text = source(&file);
        let body = without_tests(&text);
        for token in ["Vec<", "Box<", "vec!", "String", "format!", "alloc::"] {
            assert!(!body.contains(token), "{file}: allocation token {token}");
        }
        for token in ["unsafe {", "unsafe fn", "unsafe impl", "unsafe extern"] {
            assert!(!body.contains(token), "{file}: {token} outside src/simd/");
        }
    }
    for file in [
        "src/simd/mod.rs",
        "src/simd/x86_64.rs",
        "src/simd/aarch64.rs",
    ] {
        let text = source(file);
        let lines: Vec<_> = text.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            if !line.contains("unsafe") {
                continue;
            }
            let ok = if line.contains("unsafe fn") {
                lines[..i]
                    .iter()
                    .rev()
                    .take(12)
                    .any(|l| l.contains("# Safety"))
            } else {
                lines[i.saturating_sub(3)..=i]
                    .iter()
                    .any(|l| l.contains("SAFETY"))
            };
            assert!(ok, "{file}:{}: unsafe without a safety note", i + 1);
        }
    }
    let report = source("docs/sverif/report.md");
    assert!(report.contains("| D1.30 | yes |"));
    assert!(report.contains("core_sources_allocate_nothing_and_confine_unsafe"));
}

// The cells of one D6 table row that must be "y": example for every item, f32
// policy for every function, `# Errors` for batch_kernel.
fn assert_complete_doc(name: &str, is_fn: bool, cells: &[&str]) {
    assert_eq!(cells[5], "y", "{name}: own doc needs an example");
    if is_fn {
        assert_eq!(cells[6], "y", "{name}: own doc needs its f32 policy");
    }
    if name == "batch_kernel" {
        assert_eq!(cells[4], "y", "{name}: own doc needs `# Errors`");
    }
}

fn assert_d6_rows_pass(report: &str) {
    for id in ["D6.1", "D6.3", "D6.4"] {
        let marker = format!("| {id} | yes |");
        let row = report.lines().find(|r| r.starts_with(&marker));
        assert!(
            row.is_some_and(|r| r.contains("public_item_docs_match_audit")),
            "{id}: not yes with this test as evidence"
        );
    }
}

// Given every public core item, when its own doc comment is scanned, then
// the D6 item table of the report records its errors, example and f32
// cells exactly, and names its PLAN row (D1.28 crate side, D6.1-D6.4).
// Every item has an example, every function names its f32 policy, and
// batch_kernel has an `# Errors` section.
#[test]
fn public_item_docs_match_audit() {
    let report = source("docs/sverif/report.md");
    let kinds = ["fn ", "const ", "struct ", "enum ", "trait ", "type "];
    let mut items = 0;
    // The uncertain forms have their own documentation checks (tests/uncertain.rs).
    // The module `assoc_legendre` is documented by tools/lint/check_fn_docs.py, tests/assoc_legendre.rs
    // and docs/expansion/associated-legendre-rs.md; the later binding task adds its report rows.
    for file in core_files().into_iter().filter(|f| {
        f != "src/uncertain.rs"
            && f != "src/uncertain_zernike.rs"
            && f != "src/assoc_legendre.rs"
            && f != "src/zernike.rs"
    }) {
        let text = source(&file);
        let lines: Vec<_> = without_tests(&text).lines().collect();
        for (i, line) in lines.iter().enumerate() {
            let Some(rest) = line.trim_start().strip_prefix("pub ") else {
                continue;
            };
            let Some(kind) = kinds.iter().find(|k| rest.starts_with(**k)) else {
                continue;
            };
            let name: String = rest[kind.len()..]
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            if name == "Sealed" {
                continue;
            }
            let mut doc = Vec::new();
            for prev in lines[..i].iter().rev() {
                let t = prev.trim_start();
                if t.starts_with("///") || t.starts_with("#[") {
                    doc.push(t);
                } else {
                    break;
                }
            }
            let doc = doc.join("\n");
            let marker = format!("| `{name}` |");
            let row = report
                .lines()
                .find(|r| r.contains(&marker))
                .unwrap_or_else(|| panic!("{file}: {name} missing from the D6 item table"));
            let cells: Vec<_> = row.split('|').map(str::trim).collect();
            assert_eq!(cells.len(), 8, "{name}: malformed row");
            assert!(!cells[3].is_empty(), "{name}: no PLAN row");
            let yn = |b: bool| if b { "y" } else { "n" };
            if *kind == "fn " {
                if doc.contains("# Errors") {
                    assert_eq!(cells[4], "y", "{name}: errors cell");
                } else {
                    assert!(["n", "-"].contains(&cells[4]), "{name}: errors cell");
                }
            } else {
                assert_eq!(cells[4], "-", "{name}: errors cell");
            }
            assert_eq!(cells[5], yn(doc.contains("```")), "{name}: example cell");
            assert_eq!(cells[6], yn(doc.contains("f32")), "{name}: f32 cell");
            assert_complete_doc(&name, *kind == "fn ", &cells);
            items += 1;
        }
    }
    assert_eq!(
        items, 60,
        "public core item count changed; update the D6 table"
    );
    for finding in ["F2 (D1.28)", "F3 (D6.1, D6.4)", "F5 (D6.3)", "F6 (D6.6)"] {
        assert!(report.contains(finding), "missing finding {finding}");
    }
    assert_d6_rows_pass(&report);
}

// D7.3: each bound category of the shared helpers rejects a result just outside its bound
// (1.5 times the declared bound) and accepts one just inside it (0.5 times). The perturbed
// results come from the fixture oracle values, so the declared bounds are used unchanged.

const OUTSIDE: f64 = 1.5;
const INSIDE: f64 = 0.5;

const EVAL_FUNCTIONS: [&str; 9] = [
    "legendre_p",
    "chebyshev_t",
    "chebyshev_u",
    "hermite_h",
    "hermite_he",
    "laguerre_l",
    "gen_laguerre_l",
    "gegenbauer_c",
    "jacobi_p",
];

/// The panic text of `f`, which must panic.
fn rejection(f: impl FnOnce()) -> String {
    match std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)) {
        Ok(()) => panic!("a result outside the bound was accepted"),
        Err(p) => p
            .downcast_ref::<String>()
            .cloned()
            .unwrap_or_else(|| p.downcast_ref::<&str>().unwrap_or(&"").to_string()),
    }
}

fn lines_with(text: &str, part: &str) -> usize {
    text.lines().filter(|l| l.contains(part)).count()
}

type Key = (usize, u64, u64, u64);

fn key<T: Float>(n: usize, a: T, b: T, x: T) -> Key {
    (
        n,
        a.to_f64().to_bits(),
        b.to_f64().to_bits(),
        x.to_f64().to_bits(),
    )
}

/// Oracle value, value bound, oracle derivative and derivative bound of each finite row.
fn eval_bounds<T: Float>(f: &str) -> std::collections::HashMap<Key, (f64, f64, f64, f64)> {
    let e = eps::<T>();
    let mut m = std::collections::HashMap::new();
    for r in common::eval::rows::<T>(f).1 {
        let (Some(o), Some(d), None) = (r.o, r.d, &r.error) else {
            continue;
        };
        if !o.is_finite() || !d.is_finite() {
            continue;
        }
        let t = |v: Option<f64>| T::from_f64(v.unwrap_or(0.0));
        m.entry(key(r.n, t(r.a), t(r.b), T::from_f64(r.x)))
            .or_insert((o, r.k * e * r.mag, d, r.k * e * r.dmag));
    }
    m
}

fn eval_value_bound<T: Float>() {
    for f in EVAL_FUNCTIONS {
        let m = eval_bounds::<T>(f);
        let shifted = |s: f64| {
            let m = &m;
            move |n, a: T, b: T, x: T| match m.get(&key(n, a, b, x)) {
                Some(&(o, ob, _, _)) => Ok(T::from_f64(o + s * ob)),
                None => value::<T>(f, n, a, b, x).map(|v| v.0),
            }
        };
        common::eval::replay::<T, _>(f, shifted(INSIDE));
        let text = rejection(|| {
            common::eval::replay::<T, _>(f, shifted(OUTSIDE));
        });
        let keys = m.values().filter(|v| v.1 > 0.0).count();
        assert!(keys > 0, "{f}: no row with a positive bound");
        assert!(
            lines_with(&text, ": O: ") >= keys,
            "{f}: {} of {keys} rows outside the value bound rejected",
            lines_with(&text, ": O: ")
        );
    }
}

#[test]
fn eval_value_bound_rejects_just_outside_both_precisions() {
    eval_value_bound::<f64>();
    eval_value_bound::<f32>();
}

fn eval_derivative_bound<T: Float>() {
    for f in EVAL_FUNCTIONS {
        let m = eval_bounds::<T>(f);
        let shifted = |s: f64| {
            let m = &m;
            move |n, a: T, b: T, x: T| match m.get(&key(n, a, b, x)) {
                Some(&(o, _, d, db)) => Ok((T::from_f64(o), T::from_f64(d + s * db))),
                None => value::<T>(f, n, a, b, x),
            }
        };
        common::eval::replay_with_derivative::<T, _>(f, shifted(INSIDE));
        let text = rejection(|| {
            common::eval::replay_with_derivative::<T, _>(f, shifted(OUTSIDE));
        });
        let keys = m.values().filter(|v| v.3 > 0.0).count();
        assert!(keys > 0, "{f}: no row with a positive derivative bound");
        let got = lines_with(&text, "derivative: O: ");
        assert!(
            got >= keys,
            "{f}: {got} of {keys} rows outside the derivative scale bound rejected"
        );
        assert_eq!(
            lines_with(&text, "derivative: O: "),
            lines_with(&text, ": O: "),
            "{f}: a value bound failed while only derivatives were shifted"
        );
    }
}

#[test]
fn eval_derivative_scale_bound_rejects_just_outside_both_precisions() {
    eval_derivative_bound::<f64>();
    eval_derivative_bound::<f32>();
}

const BOUND_RULES: [&str; 5] = [
    "gauss_legendre",
    "gauss_hermite",
    "gauss_laguerre",
    "gauss_gen_laguerre",
    "gauss_jacobi",
];

/// Runs `check_rule` on the fixture rule `g` with the changed nodes, weights and moments.
fn rule_failures(g: &common::gauss::Rule, x: &[f64], w: &[f64], e: f64) -> Vec<String> {
    let mut report = common::gauss::Report::default();
    let mut failures = Vec::new();
    common::gauss::check_rule(g, x, w, e, &mut report, &mut failures);
    failures
}

fn gauss_bounds<T: Float>() {
    let e = eps::<T>();
    for rule in BOUND_RULES {
        let (_, groups) = common::gauss::rules::<T>(rule);
        assert!(!groups.is_empty(), "{rule}: no rules");
        for g in &groups {
            let at = format!("{rule} a={:?} b={:?} n={}", g.a, g.b, g.n());
            assert!(rule_failures(g, &g.x, &g.w, e).is_empty(), "{at}: oracle");
            // The smallest weight: the bound is relative to that weight, not absolute.
            let i = (0..g.n())
                .min_by(|&p, &q| g.w[p].total_cmp(&g.w[q]))
                .unwrap();
            for (s, rejected) in [(INSIDE, false), (OUTSIDE, true)] {
                let mut w = g.w.clone();
                w[i] *= 1.0 + s * g.kw[i] * e;
                let f = rule_failures(g, &g.x, &w, e);
                assert_eq!(
                    f.iter().any(|l| l.contains("O: weight")),
                    rejected,
                    "{at} i={i} weight {s}: {f:?}"
                );
                let mut x = g.x.clone();
                x[i] += s * g.kx[i] * e * g.s;
                let f = rule_failures(g, &x, &g.w, e);
                assert_eq!(
                    f.iter().any(|l| l.contains("O: node")),
                    rejected,
                    "{at} i={i} node {s}: {f:?}"
                );
                if g.moments.is_empty() {
                    continue;
                }
                let mut h = g.clone();
                for m in &mut h.moments {
                    let sum: f64 = (0..g.n()).map(|j| g.w[j] * g.x[j].powi(m.0)).sum();
                    m.1 = sum + s * m.2 * e;
                }
                let f = rule_failures(&h, &g.x, &g.w, e);
                assert_eq!(
                    f.iter().filter(|l| l.contains("P: moment")).count(),
                    if rejected { g.moments.len() } else { 0 },
                    "{at} moments {s}: {f:?}"
                );
            }
            // An absolute change of one epsilon passes an absolute bound of the weight sum,
            // but the relative bound of a small weight rejects it.
            if g.w[i] * g.kw[i] < 0.5 {
                let mut w = g.w.clone();
                w[i] += e;
                let f = rule_failures(g, &g.x, &w, e);
                assert!(
                    f.iter().any(|l| l.contains("O: weight")),
                    "{at} i={i}: absolute change accepted"
                );
            }
        }
    }
}

#[test]
fn gauss_node_weight_moment_bounds_reject_just_outside_both_precisions() {
    gauss_bounds::<f64>();
    gauss_bounds::<f32>();
}

fn recurrence_bounds<T: Float>() {
    let e = eps::<T>();
    let (_, rows) = common::tables::rec_rows::<T>();
    for (which, s, inside) in [
        ("alpha", INSIDE, true),
        ("beta", INSIDE, true),
        ("alpha", OUTSIDE, false),
        ("beta", OUTSIDE, false),
    ] {
        let next = core::cell::Cell::new(0);
        let mut changed = 0;
        for r in &rows {
            let sym =
                common::family::<T>(&r.family, r.a.unwrap_or(f64::NAN), r.b.unwrap_or(f64::NAN))
                    .is_symmetric();
            if r.error.is_none() && (which == "beta" || !sym) {
                changed += 1;
            }
        }
        let f = |fam: Family<T>, k: usize| {
            let r = &rows[next.get()];
            next.set(next.get() + 1);
            if r.error.is_some() {
                return recurrence_coefficients(fam, k);
            }
            let (mut a, mut b) = (r.alpha.unwrap(), r.beta.unwrap());
            if which == "beta" {
                b *= 1.0 + s * r.k_tol * e;
            } else if !fam.is_symmetric() {
                a += s * r.k_tol * e * r.scale;
            }
            Ok((T::from_f64(a), T::from_f64(b)))
        };
        if inside {
            common::tables::replay_recurrence::<T, _>(f);
            continue;
        }
        let text = rejection(|| {
            common::tables::replay_recurrence::<T, _>(f);
        });
        let got = lines_with(&text, &format!("O: {which}"));
        assert!(
            got >= changed && changed > 0,
            "{which}: {got} of {changed} rows rejected"
        );
    }
}

#[test]
fn recurrence_alpha_beta_bounds_reject_just_outside_both_precisions() {
    recurrence_bounds::<f64>();
    recurrence_bounds::<f32>();
}

fn series_bounds<T: Float>() {
    let e = eps::<T>();
    let t = common::Table::read::<T>("series");
    let c = t.index();
    for function in ["chebyshev_series", "legendre_series"] {
        let rows: Vec<(f64, f64)> = t
            .rows
            .iter()
            .filter(|r| r[c["function"]] == function)
            .map(|r| (num(&r[c["o"]]), num(&r[c["k"]]) * e * num(&r[c["mag"]])))
            .collect();
        for (s, inside) in [(INSIDE, true), (OUTSIDE, false)] {
            let next = core::cell::Cell::new(0);
            let f = |coeffs: &[T], x: T| {
                let i = next.get();
                next.set(i + 1);
                match rows.get(i) {
                    Some(&(o, b)) => Ok(T::from_f64(o + s * b)),
                    None if function == "chebyshev_series" => chebyshev_series(coeffs, x),
                    None => legendre_series(coeffs, x),
                }
            };
            if inside {
                common::tables::replay_series::<T, _>(function, f);
                continue;
            }
            let text = rejection(|| {
                common::tables::replay_series::<T, _>(function, f);
            });
            let want = rows.iter().filter(|r| r.1 > 0.0).count();
            let got = lines_with(&text, ": O: ");
            assert!(
                got >= want && want > 0,
                "{function}: {got} of {want} rejected"
            );
        }
    }
}

#[test]
fn series_bound_rejects_just_outside_both_precisions() {
    series_bounds::<f64>();
    series_bounds::<f32>();
}

// D6.5: each edge text added to a rule, solver, discrete or series doc is checked here
// through the public calls, in f64 and in f32 (table in docs/sverif/report.md, R3-2).
macro_rules! d6_5_edges {
    ($t:ty, $bounded:ident, $f32_orders:ident, $overflow:ident, $big:expr) => {
        fn $bounded() {
            type Rule = fn(&mut [$t], &mut [$t]) -> Result<(), Error>;
            let rules: [(&str, Rule); 5] = [
                ("gauss_legendre", gauss_legendre),
                ("gauss_chebyshev_t", gauss_chebyshev_t),
                ("gauss_chebyshev_u", gauss_chebyshev_u),
                ("gauss_lobatto_legendre", gauss_lobatto_legendre),
                ("gauss_radau_legendre", gauss_radau_legendre),
            ];
            for (name, rule) in rules {
                for n in [1usize, 2, 5, 20, 50] {
                    let (mut x, mut w) = (vec![<$t>::default(); n], vec![<$t>::default(); n]);
                    let r = rule(&mut x, &mut w);
                    if name == "gauss_lobatto_legendre" && n == 1 {
                        assert!(matches!(r, Err(Error::InvalidInput { .. })), "{name} n=1");
                        continue;
                    }
                    r.unwrap_or_else(|e| panic!("{name} n={n}: {e}"));
                    assert!(
                        x.iter().all(|v| v.is_finite() && v.abs() <= 1.0),
                        "{name} n={n}"
                    );
                    assert!(w.iter().all(|v| v.is_finite() && *v > 0.0), "{name} n={n}");
                }
            }
            let (mut x, mut w) = ([1.0], [<$t>::default()]);
            gauss_legendre(&mut x, &mut w).unwrap();
            assert_eq!((x[0], w[0]), (0.0, 2.0));
            gauss_radau_legendre(&mut x, &mut w).unwrap();
            assert_eq!((x[0], w[0]), (-1.0, 2.0));
        }

        /// f32 rules through order 20 agree with the f64 rules (the documented f32 range).
        fn $f32_orders() {
            type Rule3 = fn(&mut [$t], &mut [$t], &mut [$t]) -> Result<(), Error>;
            type Rule3d = fn(&mut [f64], &mut [f64], &mut [f64]) -> Result<(), Error>;
            type Rule2 = fn(&mut [$t], &mut [$t]) -> Result<(), Error>;
            type Rule2d = fn(&mut [f64], &mut [f64]) -> Result<(), Error>;
            let n = 20;
            let tol = 4096.0 * f64::from(f32::EPSILON);
            let pairs: [(&str, Rule3, Rule3d); 7] = [
                ("hermite", gauss_hermite, gauss_hermite),
                ("hermite_e", gauss_hermite_e, gauss_hermite_e),
                ("laguerre", gauss_laguerre, gauss_laguerre),
                (
                    "gen_laguerre",
                    |x, w, k| gauss_gen_laguerre(0.75, x, w, k),
                    |x, w, k| gauss_gen_laguerre(0.75, x, w, k),
                ),
                (
                    "gegenbauer",
                    |x, w, k| gauss_gegenbauer(0.5, x, w, k),
                    |x, w, k| gauss_gegenbauer(0.5, x, w, k),
                ),
                (
                    "jacobi",
                    |x, w, k| gauss_jacobi(0.5, -0.5, x, w, k),
                    |x, w, k| gauss_jacobi(0.5, -0.5, x, w, k),
                ),
                (
                    "from_recurrence",
                    |x, w, k| {
                        let (mut a, mut b) = ([<$t>::default(); 20], [<$t>::default(); 20]);
                        recurrence_table(Family::Legendre, &mut a, &mut b)?;
                        gauss_from_recurrence(&a, &b, x, w, k)
                    },
                    |x, w, k| {
                        let (mut a, mut b) = ([0.0; 20], [0.0; 20]);
                        recurrence_table(Family::Legendre, &mut a, &mut b)?;
                        gauss_from_recurrence(&a, &b, x, w, k)
                    },
                ),
            ];
            let mut checks: Vec<(&str, Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>)> = Vec::new();
            for (name, rule, rule64) in pairs {
                let (mut x, mut w, mut k) = (
                    vec![<$t>::default(); n],
                    vec![<$t>::default(); n],
                    vec![<$t>::default(); n],
                );
                rule(&mut x, &mut w, &mut k).unwrap_or_else(|e| panic!("{name}: {e}"));
                let (mut x6, mut w6, mut k6) = (vec![0.0; n], vec![0.0; n], vec![0.0; n]);
                rule64(&mut x6, &mut w6, &mut k6).unwrap();
                let xs = x.iter().map(|v| f64::from(*v)).collect();
                let ws = w.iter().map(|v| f64::from(*v)).collect();
                checks.push((name, xs, ws, x6, w6));
            }
            let two: [(&str, Rule2, Rule2d); 2] = [
                ("lobatto", gauss_lobatto_legendre, gauss_lobatto_legendre),
                ("radau", gauss_radau_legendre, gauss_radau_legendre),
            ];
            for (name, rule, rule64) in two {
                let (mut x, mut w) = (vec![<$t>::default(); n], vec![<$t>::default(); n]);
                rule(&mut x, &mut w).unwrap();
                let (mut x6, mut w6) = (vec![0.0; n], vec![0.0; n]);
                rule64(&mut x6, &mut w6).unwrap();
                let xs = x.iter().map(|v| f64::from(*v)).collect();
                let ws = w.iter().map(|v| f64::from(*v)).collect();
                checks.push((name, xs, ws, x6, w6));
            }
            for (name, xs, ws, x6, w6) in checks {
                let s = x6.iter().fold(0.0f64, |m, v| m.max(v.abs()));
                for i in 0..n {
                    assert!((xs[i] - x6[i]).abs() <= tol * s, "{name} node {i}");
                    assert!((ws[i] - w6[i]).abs() <= tol * w6[i], "{name} weight {i}");
                }
            }
            let (mut x, mut w, mut k) = ([<$t>::default()], [<$t>::default()], [<$t>::default()]);
            gauss_from_recurrence(&[0.25], &[3.0], &mut x, &mut w, &mut k).unwrap();
            assert!(
                (x[0] - 0.25).abs() <= <$t>::EPSILON && (w[0] - 3.0).abs() <= 4.0 * <$t>::EPSILON
            );
        }

        fn $overflow() {
            let big: $t = $big;
            // Series: no overflow check outside [-1, 1]; one coefficient is returned as is.
            assert_eq!(
                chebyshev_series(&[<$t>::default(), 0.0, 1.0], big).unwrap(),
                <$t>::INFINITY
            );
            assert_eq!(
                legendre_series(&[<$t>::default(), 0.0, 1.0], big).unwrap(),
                <$t>::INFINITY
            );
            assert_eq!(chebyshev_series(&[2.5], big).unwrap(), 2.5);
            assert_eq!(legendre_series(&[2.5], big).unwrap(), 2.5);
            // Discrete: one node; lanczos leaves an overflow in beta, stieltjes rejects it.
            let (mut a, mut b, mut k) =
                ([<$t>::default()], [<$t>::default()], [<$t>::default(); 2]);
            stieltjes(&[0.5], &[3.0], &mut a, &mut b, &mut k).unwrap();
            assert!((a[0] - 0.5).abs() <= <$t>::EPSILON, "alpha[0] = {}", a[0]);
            assert_eq!(b[0], 3.0);
            lanczos(&[0.5], &[3.0], &mut a, &mut b, &mut k).unwrap();
            assert_eq!((a[0], b[0]), (0.5, 3.0));
            let huge = <$t>::MAX / 1.5;
            let (nodes, weights) = ([-huge, huge], [1.0, 1.0]);
            let (mut a, mut b, mut k) = (
                [<$t>::default(); 2],
                [<$t>::default(); 2],
                [<$t>::default(); 4],
            );
            lanczos(&nodes, &weights, &mut a, &mut b, &mut k).unwrap();
            assert!(b[1].is_infinite(), "lanczos beta[1] = {}", b[1]);
            let r = stieltjes(&nodes, &weights, &mut a, &mut b, &mut k);
            assert!(
                matches!(r, Err(Error::NoConvergence { .. })),
                "stieltjes: {r:?}"
            );
            // Solver and classical rules: overflow is an error, never an infinite output.
            let (mut x, mut w, mut k) = (
                [<$t>::default(); 2],
                [<$t>::default(); 2],
                [<$t>::default(); 2],
            );
            let r =
                gauss_from_recurrence(&[huge, -huge], &[1.0, <$t>::MAX], &mut x, &mut w, &mut k);
            assert!(
                matches!(r, Err(Error::NoConvergence { .. })),
                "gauss_from_recurrence: {r:?}"
            );
            let r = gauss_gen_laguerre(big, &mut x, &mut w, &mut k);
            assert!(r.is_err(), "gauss_gen_laguerre: {r:?} {x:?} {w:?}");
            // Extreme parameters: gegenbauer gives an error or finite outputs (accuracy not claimed).
            let r = gauss_gegenbauer(big, &mut x, &mut w, &mut k);
            assert!(r.is_err() || x.iter().chain(&w).all(|v| v.is_finite()));
            let r = gauss_jacobi(big, big, &mut x, &mut w, &mut k);
            assert!(r.is_err(), "gauss_jacobi: {r:?} {x:?} {w:?}");
        }
    };
}

d6_5_edges!(
    f64,
    d6_5_bounded_f64,
    d6_5_orders_f64,
    d6_5_overflow_f64,
    1e200
);
d6_5_edges!(
    f32,
    d6_5_bounded_f32,
    d6_5_orders_f32,
    d6_5_overflow_f32,
    1e30
);

#[test]
fn d6_5_bounded_rules_one_node_and_range_both_precisions() {
    d6_5_bounded_f64();
    d6_5_bounded_f32();
}

#[test]
fn d6_5_f32_orders_through_20_and_one_node_solver_both_precisions() {
    d6_5_orders_f64();
    d6_5_orders_f32();
}

#[test]
fn d6_5_overflow_and_one_point_edges_both_precisions() {
    d6_5_overflow_f64();
    d6_5_overflow_f32();
}

// Given the final recheck, when its findings and grade are read, then the last
// line reports the lowest open grade and closed rows name reproducible evidence.
#[test]
fn final_recheck_grade_matches_open_findings() {
    let report = source("docs/sverif/report.md");
    let section = report
        .split("## Recheck 4 (2027-01-01)")
        .nth(1)
        .expect("missing final recheck");
    let table = section
        .split("| Finding | Status | Grade | Recheck evidence |")
        .nth(1)
        .expect("missing final findings table");
    let mut lowest = 0;
    let mut findings = Vec::new();
    for row in table
        .lines()
        .skip(2)
        .take_while(|line| line.starts_with('|'))
    {
        let cells: Vec<_> = row.split('|').map(str::trim).collect();
        assert_eq!(cells.len(), 6, "malformed finding: {row}");
        assert!(!findings.contains(&cells[1]), "duplicate finding");
        findings.push(cells[1]);
        match cells[2] {
            "closed" => {
                assert_eq!(cells[3], "-");
                assert!(cells[4].contains('`'), "missing executable evidence");
            }
            "open limit" => {
                let rank = ["A", "B", "C", "D", "F"]
                    .iter()
                    .position(|grade| *grade == cells[3])
                    .expect("invalid finding grade");
                lowest = lowest.max(rank);
                assert!(cells[4].contains("D6.2"));
                assert!(cells[4].contains("unread"));
            }
            _ => panic!("invalid finding status: {row}"),
        }
    }
    assert_eq!(
        findings,
        ["F1", "F2", "F3", "F4", "F5", "F6", "Binding GAPs"]
    );
    let last: Vec<_> = report.lines().last().unwrap().split_whitespace().collect();
    assert_eq!(last.len(), 4);
    assert_eq!(last[0], "SVERIF:");
    assert_eq!(last[1], ["A", "B", "C", "D", "F"][lowest]);
    assert_eq!(last[2], "2027-01-01");
    assert_eq!(last[3], "63a0a132086facbbc50ad4717c48190d8fa4eb60");
}
