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
