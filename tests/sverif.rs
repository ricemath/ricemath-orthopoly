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
fn kmax<T: Float>(f: &str) -> f64 {
    common::eval::rows::<T>(f)
        .1
        .iter()
        .map(|r| r.k)
        .fold(32.0, f64::max)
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
        let (_, fixtures) = common::gauss::rules::<T>(name);
        assert!(
            fixtures.iter().all(|rule| rule.n() != n),
            "{name} n={n} is not fresh"
        );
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

// Given generator-produced orders absent from fixtures, when each public rule is
// evaluated in both types, then its nodes and relative weights meet route O/O7.
#[test]
fn fresh_gauss_orders_both_precisions() {
    fresh_gauss::<f64>();
    fresh_gauss::<f32>();
}

// Given each binding's replay source, when its inventory guard is inspected,
// then the report accounts for every C declaration and status, including gaps.
#[test]
fn binding_replays_have_inventory_guards_and_named_gaps() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let read = |path: &str| std::fs::read_to_string(root.join(path)).unwrap();
    let report = read("docs/sverif/report.md");
    let header = read("capi/include/ricemath_orthopoly.h");
    let mut declarations = 0;
    for line in header.lines().filter(|line| !line.starts_with("/*")) {
        if let Some(start) = line.find("rm_orthopoly_") {
            let tail = &line[start..];
            if let Some((name, _)) = tail.split_once('(') {
                let base = name.strip_suffix("_f32").unwrap_or(name);
                let marker = format!("`{base}`");
                let row = report
                    .lines()
                    .find(|row| row.starts_with("| ") && row.contains(&marker))
                    .unwrap_or_else(|| panic!("unaccounted binding function {name}"));
                let cells: Vec<_> = row.split('|').map(str::trim).collect();
                assert_eq!(
                    cells.len(),
                    11,
                    "{name}: expected eight binding dispositions (both precisions)"
                );
                assert!(
                    cells[2..10]
                        .iter()
                        .all(|cell| ["R", "N", "U"].contains(cell)),
                    "{name}: unknown binding disposition"
                );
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
    assert!(report.contains("RM_ORTHOPOLY_NO_CONVERGENCE` | GAP:"));
    assert!(report.contains("GAP: utility functions"));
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

fn source(path: &str) -> String {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(root.join(path)).unwrap()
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
// libm only, publish = false and forbid(unsafe_code) (D1.30).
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
    assert_eq!(names, ["libm = \"0.2\""]);
    assert!(cargo.contains("\npublish = false"));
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

// Given every public core item, when its own doc comment is scanned, then
// the D6 item table of the report records its errors, example and f32
// cells exactly, and names its PLAN row (D1.28 crate side, D6.1-D6.4).
#[test]
fn public_item_docs_match_audit() {
    let report = source("docs/sverif/report.md");
    let kinds = ["fn ", "const ", "struct ", "enum ", "trait ", "type "];
    let mut items = 0;
    for file in core_files() {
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
            items += 1;
        }
    }
    assert_eq!(
        items, 59,
        "public core item count changed; update the D6 table"
    );
    for finding in ["F2 (D1.28)", "F3 (D6.1, D6.4)", "F5 (D6.3)", "F6 (D6.6)"] {
        assert!(report.contains(finding), "missing finding {finding}");
    }
}
