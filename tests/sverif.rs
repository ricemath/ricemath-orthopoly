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

const FAMILIES: [&str; 9] = [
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

fn d31<T: Edge>() {
    let nonfinite = [
        T::from_f64(f64::NAN),
        T::from_f64(f64::INFINITY),
        T::from_f64(f64::NEG_INFINITY),
    ];
    let sub = T::MIN_POSITIVE.down();
    let finite = [
        T::ZERO,
        -T::ZERO,
        sub,
        -sub,
        T::MAX,
        -T::MAX,
        T::MIN_POSITIVE,
        -T::MIN_POSITIVE,
        T::EPSILON,
    ];
    let half = T::from_f64(0.5);
    for f in FAMILIES {
        let mut out = [T::ZERO; 3];
        for x in nonfinite {
            let e = bad("x", "must be finite");
            assert_eq!(value::<T>(f, 2, half, half, x).unwrap_err(), e, "{f} x");
            assert_eq!(
                fill::<T>(f, half, half, x, &mut out).unwrap_err(),
                e,
                "{f} fill x"
            );
        }
        for x in finite {
            // a finite x is never an input error (the value may overflow to infinity)
            value::<T>(f, 3, half, half, x).unwrap();
            fill::<T>(f, half, half, x, &mut out).unwrap();
        }
    }
    for p in nonfinite {
        let e = bad("alpha", "must be finite and greater than -1");
        assert_eq!(gen_laguerre_l(2, p, half).unwrap_err(), e);
        assert_eq!(gen_laguerre_l_with_derivative(2, p, half).unwrap_err(), e);
        assert_eq!(
            common::error_name(&jacobi_p(2, p, half, half).unwrap_err()),
            Some("alpha")
        );
        assert_eq!(
            common::error_name(&jacobi_p(2, half, p, half).unwrap_err()),
            Some("beta")
        );
        assert_eq!(
            common::error_name(&gegenbauer_c(2, p, half).unwrap_err()),
            Some("lambda")
        );
        // parameters are checked before x
        assert_eq!(
            common::error_name(&jacobi_p(2, p, half, p).unwrap_err()),
            Some("alpha")
        );
    }
}

// Given every float position and signed extreme, when called in both types, then payloads are exact (D3.1).
#[test]
fn d3_1_float_positions_both_types() {
    d31::<f64>();
    d31::<f32>();
}

fn order_errors<T: Edge>() {
    let (h, n) = (T::from_f64(0.5), MAX_ORDER + 1);
    let e = |name, value| Error::OrderTooLarge {
        name,
        value,
        max: MAX_ORDER,
    };
    for f in FAMILIES {
        assert_eq!(value::<T>(f, n, h, h, h).unwrap_err(), e("n", n), "{f}");
        // the order is checked before the float arguments
        let nan = T::from_f64(f64::NAN);
        assert_eq!(
            value::<T>(f, n, nan, h, nan).unwrap_err(),
            e("n", n),
            "{f} order first"
        );
        assert_eq!(
            value::<T>(f, usize::MAX, h, h, h).unwrap_err(),
            e("n", usize::MAX),
            "{f}"
        );
        assert!(
            value::<T>(f, MAX_ORDER, h, h, T::ZERO).is_ok(),
            "{f} at limit"
        );
    }
    assert_eq!(
        recurrence_coefficients::<T>(Family::Legendre, n).unwrap_err(),
        e("k", n)
    );
    assert_eq!(
        recurrence_coefficients::<T>(Family::Legendre, usize::MAX).unwrap_err(),
        e("k", usize::MAX)
    );
    assert!(recurrence_coefficients::<T>(Family::Legendre, MAX_ORDER).is_ok());
}

// Given MAX_ORDER and one above, when every scalar and coefficient entry runs, then n/k payloads are exact (D3.2).
#[test]
fn d3_2_order_limits_all_families() {
    order_errors::<f64>();
    order_errors::<f32>();
}

fn slice_limits<T: Edge>() {
    let h = T::from_f64(0.5);
    for f in FAMILIES {
        assert_eq!(
            fill::<T>(f, h, h, h, &mut []).unwrap_err(),
            Error::EmptySlice { name: "out" },
            "{f}"
        );
        let mut over = vec![T::ONE; MAX_ORDER + 2];
        let e = Error::OrderTooLarge {
            name: "out",
            value: MAX_ORDER + 1,
            max: MAX_ORDER,
        };
        assert_eq!(fill::<T>(f, h, h, h, &mut over).unwrap_err(), e, "{f} over");
        assert!(over.iter().all(|&v| v == T::ONE), "{f} untouched on error");
    }
    // a full MAX_ORDER + 1 slice is accepted; one family keeps the debug run short
    let mut out = vec![T::ZERO; MAX_ORDER + 1];
    fill::<T>("legendre_p", h, h, h, &mut out).unwrap();
    let (last, _) = value::<T>("legendre_p", MAX_ORDER, h, h, h).unwrap();
    assert_eq!(out[MAX_ORDER].to_f64().to_bits(), last.to_f64().to_bits());
}

// Given empty, maximum and oversized output slices, when every fill form runs, then errors are exact and output is guarded (D3.3).
#[test]
fn d3_3_output_slice_limits() {
    slice_limits::<f64>();
    slice_limits::<f32>();
}

fn param_thresholds<T: Edge>() {
    let m1 = -T::ONE;
    let above = m1.up();
    let h = T::from_f64(0.5);
    let x = T::from_f64(0.25);
    let mut o = [T::ZERO; 3];
    let rej =
        |name: &'static str, r: R<()>| assert_eq!(common::error_name(&r.unwrap_err()), Some(name));
    gen_laguerre_l(2, above, x).unwrap();
    gen_laguerre_l_with_derivative(2, above, x).unwrap();
    gen_laguerre_l_all(above, x, &mut o).unwrap();
    jacobi_p(2, above, h, x).unwrap();
    jacobi_p(2, h, above, x).unwrap();
    jacobi_p_with_derivative(2, h, above, x).unwrap();
    jacobi_p_all(above, above, x, &mut o).unwrap();
    for p in [m1, m1.down(), -T::MAX] {
        rej("alpha", gen_laguerre_l(2, p, x).map(drop));
        rej("alpha", gen_laguerre_l_with_derivative(2, p, x).map(drop));
        rej("alpha", gen_laguerre_l_all(p, x, &mut o));
        rej("alpha", jacobi_p(2, p, h, x).map(drop));
        rej("beta", jacobi_p(2, h, p, x).map(drop));
        rej("beta", jacobi_p_with_derivative(2, h, p, x).map(drop));
        rej("alpha", jacobi_p_all(p, h, x, &mut o));
        rej("beta", jacobi_p_all(h, p, x, &mut o));
        rej(
            "alpha",
            gauss_gen_laguerre(p, &mut [T::ZERO; 2], &mut [T::ZERO; 2], &mut [T::ZERO; 2]),
        );
    }
    let mh = -h;
    gegenbauer_c(2, mh.up(), x).unwrap();
    gegenbauer_c_with_derivative(2, mh.up(), x).unwrap();
    gegenbauer_c_all(mh.up(), x, &mut o).unwrap();
    for p in [mh, mh.down(), m1] {
        rej("lambda", gegenbauer_c(2, p, x).map(drop));
        rej("lambda", gegenbauer_c_with_derivative(2, p, x).map(drop));
        rej("lambda", gegenbauer_c_all(p, x, &mut o));
    }
    // signed zero is the same parameter as zero
    assert_eq!(
        jacobi_p(3, -T::ZERO, -T::ZERO, x)
            .unwrap()
            .to_f64()
            .to_bits(),
        jacobi_p(3, T::ZERO, T::ZERO, x).unwrap().to_f64().to_bits()
    );
}

// Given parameters at and adjacent to their thresholds, when every parameterized entry runs, then accept/reject and names are exact (D3.4).
#[test]
fn d3_4_parameter_thresholds() {
    param_thresholds::<f64>();
    param_thresholds::<f32>();
}

fn jacobi_singular<T: Edge>() {
    // alpha = beta = -1/2 (alpha + beta = -1): P_n = T_n * binom(2n, n) / 4^n.
    let m = T::from_f64(-0.5);
    let tol = 16.0 * eps::<T>();
    let scale = [1.0, 0.5, 0.375, 0.3125, 0.273_437_5];
    for x in [-0.75, -0.25, 0.0, 0.3, 0.9] {
        let xt = T::from_f64(x);
        for (n, s) in scale.iter().enumerate() {
            let got = jacobi_p(n, m, m, xt).unwrap().to_f64();
            let want = s * chebyshev_t(n, xt).unwrap().to_f64();
            assert!(
                (got - want).abs() <= tol * (1.0 + want.abs()),
                "n={n} x={x}: {got} vs {want}"
            );
        }
    }
    // k = 0 and k = 1 coefficients are finite on and next to the singular sum.
    for (a, b) in [
        (m, m),
        (m.up(), m),
        (m.down(), m),
        (m, m.up()),
        (T::from_f64(-0.25), T::from_f64(-0.75)),
    ] {
        for k in 0..3 {
            let (al, be) =
                recurrence_coefficients(Family::Jacobi { alpha: a, beta: b }, k).unwrap();
            assert!(al.is_finite() && be.is_finite(), "k={k}");
        }
    }
    // limiting formula at k = 0: alpha_0 = (beta - alpha)/(alpha + beta + 2).
    let (a0, _) = recurrence_coefficients(
        Family::Jacobi {
            alpha: T::from_f64(0.25),
            beta: T::from_f64(0.75),
        },
        0,
    )
    .unwrap();
    assert!((a0.to_f64() - 0.5 / 3.0).abs() <= tol);
}

// Given Jacobi singular parameter sums, when evaluated, then limiting formulas and continuity hold (D3.5).
#[test]
fn d3_5_jacobi_singular_sums() {
    jacobi_singular::<f64>();
    jacobi_singular::<f32>();
}

fn sign_of<T: Float>(v: T) -> i8 {
    let x = v.to_f64();
    if !x.is_infinite() {
        0
    } else if x > 0.0 {
        1
    } else {
        -1
    }
}

fn overflow<T: Edge>() {
    let big = T::MAX;
    for n in [3usize, 4, 5] {
        let odd = n % 2 == 1;
        for (f, v) in [
            ("hermite_h", 1),
            ("hermite_he", 1),
            ("chebyshev_t", 1),
            ("chebyshev_u", 1),
            ("legendre_p", 1),
        ] {
            let (p, d) = value::<T>(f, n, T::ZERO, T::ZERO, big).unwrap();
            assert_eq!(sign_of(p), v, "{f} {n} +");
            let (m, _) = value::<T>(f, n, T::ZERO, T::ZERO, -big).unwrap();
            assert_eq!(sign_of(m), if odd { -1 } else { 1 }, "{f} {n} -");
            assert!(!d.is_nan() || f == "hermite_h", "{f} derivative");
        }
    }
    // Laguerre: (-x)^n / n! dominates for large |x|.
    assert_eq!(sign_of(laguerre_l(3, big).unwrap()), -1);
    assert_eq!(sign_of(laguerre_l(3, -big).unwrap()), 1);
    assert_eq!(sign_of(laguerre_l(4, -big).unwrap()), 1);
    assert_eq!(hermite_he(1, big).unwrap(), big);
    assert_eq!(sign_of(hermite_h(2, big).unwrap()), 1);
}

// Given signed overflow regimes, when evaluated, then infinities carry the correct sign per type (D3.6-D3.8).
#[test]
fn d3_6_to_8_signed_overflow() {
    overflow::<f64>();
    overflow::<f32>();
}

fn solver_validation<T: Edge>() {
    let z = T::ZERO;
    let o = T::ONE;
    let ls = |name, expected, found| Error::LengthMismatch {
        name,
        expected,
        found,
    };
    // gauss_from_recurrence: spec order nodes, weights, work, alpha, beta
    let r = |a: &[T], b: &[T], n: usize, w: usize, k: usize| {
        gauss_from_recurrence(a, b, &mut vec![z; n], &mut vec![z; w], &mut vec![z; k])
    };
    assert_eq!(
        r(&[z; 3], &[o; 3], 0, 3, 3).unwrap_err(),
        Error::EmptySlice { name: "nodes" }
    );
    assert_eq!(
        r(&[z; 3], &[o; 3], 3, 2, 3).unwrap_err(),
        ls("weights", 3, 2)
    );
    assert_eq!(r(&[z; 3], &[o; 3], 3, 3, 4).unwrap_err(), ls("work", 3, 4));
    assert_eq!(r(&[z; 2], &[o; 3], 3, 3, 3).unwrap_err(), ls("alpha", 3, 2));
    assert_eq!(r(&[z; 3], &[o; 4], 3, 3, 3).unwrap_err(), ls("beta", 3, 4));
    // multiple faults: the first in spec order wins
    assert_eq!(
        r(&[z; 1], &[o; 1], 3, 2, 5).unwrap_err(),
        ls("weights", 3, 2)
    );
    assert_eq!(r(&[z; 1], &[o; 1], 3, 3, 5).unwrap_err(), ls("work", 3, 5));
    let nan = T::from_f64(f64::NAN);
    let inf = T::from_f64(f64::INFINITY);
    // invalid coefficient at first / middle / last position
    for pos in 0..3 {
        for badv in [nan, inf, -inf] {
            let mut a = [z; 3];
            a[pos] = badv;
            assert_eq!(
                r(&a, &[o; 3], 3, 3, 3).unwrap_err(),
                bad("alpha", "must be finite"),
                "alpha {pos}"
            );
        }
        for badv in [nan, inf, z, -o, -inf] {
            let mut b = [o; 3];
            b[pos] = badv;
            assert_eq!(
                common::error_name(&r(&[z; 3], &b, 3, 3, 3).unwrap_err()),
                Some("beta"),
                "beta {pos}"
            );
        }
    }
    // alpha faults are reported before beta faults
    assert_eq!(
        r(&[nan; 3], &[nan; 3], 3, 3, 3).unwrap_err(),
        bad("alpha", "must be finite")
    );

    // recurrence_table: empty alpha, then beta length, then family
    let bad_family = Family::Jacobi {
        alpha: -o,
        beta: -o,
    };
    assert_eq!(
        recurrence_table::<T>(Family::Legendre, &mut [], &mut []).unwrap_err(),
        Error::EmptySlice { name: "alpha" }
    );
    assert_eq!(
        recurrence_table(bad_family, &mut [z; 2], &mut [z; 3]).unwrap_err(),
        ls("beta", 2, 3)
    );
    assert_eq!(
        common::error_name(&recurrence_table(bad_family, &mut [z; 2], &mut [z; 2]).unwrap_err()),
        Some("alpha")
    );
    let mut a = [o; 2];
    let _ = recurrence_table(bad_family, &mut a, &mut [z; 2]);
    assert_eq!(a, [o; 2], "no write on error");
}

// Given mismatched slices, bad coefficients and multiple faults, when solver calls run, then payloads and first failure are exact (D3.10-D3.11).
#[test]
fn d3_10_11_solver_validation() {
    solver_validation::<f64>();
    solver_validation::<f32>();
}

type DiscreteFn<T> = fn(&[T], &[T], &mut [T], &mut [T], &mut [T]) -> R<()>;
type SeriesFn<T> = fn(&[T], T) -> R<T>;

fn discrete_validation<T: Edge>() {
    let (z, o) = (T::ZERO, T::ONE);
    let (nan, inf) = (T::from_f64(f64::NAN), T::from_f64(f64::INFINITY));
    let ls = |name, expected, found| Error::LengthMismatch {
        name,
        expected,
        found,
    };
    let methods: [DiscreteFn<T>; 2] = [stieltjes::<T>, lanczos::<T>];
    for m in methods {
        let run = |nodes: &[T], w: &[T], na: usize, nb: usize, nw: usize| {
            m(
                nodes,
                w,
                &mut vec![z; na],
                &mut vec![z; nb],
                &mut vec![z; nw],
            )
        };
        let x3 = [z, o, o + o];
        assert_eq!(
            run(&[], &[], 1, 1, 0).unwrap_err(),
            Error::EmptySlice { name: "nodes" }
        );
        assert_eq!(run(&x3, &[o; 2], 2, 2, 6).unwrap_err(), ls("weights", 3, 2));
        assert_eq!(run(&x3, &[o; 3], 2, 3, 6).unwrap_err(), ls("beta", 2, 3));
        assert_eq!(run(&x3, &[o; 3], 4, 4, 6).unwrap_err(), ls("alpha", 3, 4));
        assert_eq!(run(&x3, &[o; 3], 0, 0, 6).unwrap_err(), ls("alpha", 3, 0));
        assert_eq!(run(&x3, &[o; 3], 2, 2, 5).unwrap_err(), ls("work", 6, 5));
        // multiple faults: lengths before values, weights before nodes
        assert_eq!(
            run(&[nan; 3], &[nan; 2], 2, 2, 6).unwrap_err(),
            ls("weights", 3, 2)
        );
        assert_eq!(
            run(&[nan; 3], &[nan; 3], 2, 2, 6).unwrap_err(),
            bad("weights", "must be finite and positive")
        );
        assert_eq!(
            run(&[nan; 3], &[o; 3], 2, 2, 6).unwrap_err(),
            bad("nodes", "must be finite")
        );
        for pos in 0..3 {
            for w in [nan, inf, z, -o] {
                let mut ws = [o; 3];
                ws[pos] = w;
                assert_eq!(
                    run(&x3, &ws, 2, 2, 6).unwrap_err(),
                    bad("weights", "must be finite and positive"),
                    "w {pos}"
                );
            }
            for xv in [nan, inf, -inf] {
                let mut xs = x3;
                xs[pos] = xv;
                assert_eq!(
                    run(&xs, &[o; 3], 2, 2, 6).unwrap_err(),
                    bad("nodes", "must be finite"),
                    "x {pos}"
                );
            }
        }
        run(&x3, &[o; 3], 3, 3, 6).unwrap(); // maximal alpha length equals the node count
    }
    // Stieltjes exhausted support: more coefficients than distinct nodes
    let r = stieltjes(
        &[o, o],
        &[T::from_f64(0.5); 2],
        &mut [z; 2],
        &mut [z; 2],
        &mut [z; 4],
    );
    let reason = "discrete Stieltjes residual has no positive finite norm";
    assert_eq!(r.unwrap_err(), Error::NoConvergence { reason });
}

// Given invalid discrete inputs at each position and multiple faults, when called, then payloads and first failure are exact (D3.12).
#[test]
fn d3_12_discrete_validation() {
    discrete_validation::<f64>();
    discrete_validation::<f32>();
}

fn series_validation<T: Edge>() {
    let (z, o) = (T::ZERO, T::ONE);
    let (nan, inf) = (T::from_f64(f64::NAN), T::from_f64(f64::INFINITY));
    let fs: [SeriesFn<T>; 2] = [chebyshev_series::<T>, legendre_series::<T>];
    for s in fs {
        assert_eq!(s(&[], z).unwrap_err(), Error::EmptySlice { name: "coeffs" });
        for pos in 0..3 {
            for badv in [nan, inf, -inf] {
                let mut c = [o; 3];
                c[pos] = badv;
                assert_eq!(
                    s(&c, z).unwrap_err(),
                    bad("coeffs", "must be finite"),
                    "{pos}"
                );
                // coefficients before x
                assert_eq!(
                    s(&c, nan).unwrap_err(),
                    bad("coeffs", "must be finite"),
                    "{pos}"
                );
            }
        }
        assert_eq!(s(&[o; 3], nan).unwrap_err(), bad("x", "must be finite"));
        assert_eq!(s(&[o; 3], -inf).unwrap_err(), bad("x", "must be finite"));
        // cancellation: c_0 P_0 + c_1 P_1 at x = 1 with c = [1, -1] is exactly zero (T_k(1) = P_k(1) = 1)
        assert_eq!(s(&[o, -o], o).unwrap(), z);
        assert_eq!(s(&[o, o, -o - o], o).unwrap(), z);
    }
    assert_eq!(
        chebyshev_series(&[z, z, o], T::from_f64(0.5))
            .unwrap()
            .to_f64(),
        -0.5
    );
    assert_eq!(
        legendre_series(&[z, z, o], T::from_f64(0.5))
            .unwrap()
            .to_f64(),
        -0.125
    );
}

// Given invalid series coefficients at each position and exact cancellation, when evaluated, then payloads and sums are exact (D3.13).
#[test]
fn d3_13_series_validation() {
    series_validation::<f64>();
    series_validation::<f32>();
}

fn fault_order<T: Edge>() {
    let nan = T::from_f64(f64::NAN);
    let (z, h) = (T::ZERO, T::from_f64(0.5));
    let name = |r: R<T>| common::error_name(&r.unwrap_err());
    // evaluation: n, then parameters (alpha before beta), then x
    assert_eq!(name(jacobi_p(MAX_ORDER + 1, nan, nan, nan)), Some("n"));
    assert_eq!(name(jacobi_p(1, nan, nan, nan)), Some("alpha"));
    assert_eq!(name(jacobi_p(1, z, nan, nan)), Some("beta"));
    assert_eq!(name(jacobi_p(1, z, z, nan)), Some("x"));
    assert_eq!(name(gen_laguerre_l(MAX_ORDER + 1, nan, nan)), Some("n"));
    assert_eq!(name(gen_laguerre_l(1, nan, nan)), Some("alpha"));
    assert_eq!(name(gegenbauer_c(MAX_ORDER + 1, -T::ONE, nan)), Some("n"));
    assert_eq!(name(gegenbauer_c(1, -T::ONE, nan)), Some("lambda"));
    assert_eq!(name(gegenbauer_c(1, h, nan)), Some("x"));
}

fn fault_order_slices<T: Edge>() {
    let nan = T::from_f64(f64::NAN);
    let z = T::ZERO;
    // fill: empty or oversized slice reported before a bad parameter or x
    assert_eq!(
        legendre_p_all(nan, &mut []).unwrap_err(),
        Error::EmptySlice { name: "out" }
    );
    let e = Error::OrderTooLarge {
        name: "out",
        value: MAX_ORDER + 1,
        max: MAX_ORDER,
    };
    assert_eq!(
        legendre_p_all(
            nan,
            &mut core::iter::repeat_n(z, MAX_ORDER + 2).collect::<Vec<T>>()
        )
        .unwrap_err(),
        e
    );
    assert_eq!(
        jacobi_p_all(nan, nan, nan, &mut []).unwrap_err(),
        Error::EmptySlice { name: "out" }
    );
    let r = jacobi_p_all(nan, nan, nan, &mut [z; 2]);
    assert_eq!(common::error_name(&r.unwrap_err()), Some("alpha"));
    // rule: nodes, then weights length, then work length, then family parameter
    let ls = |name, expected, found| Error::LengthMismatch {
        name,
        expected,
        found,
    };
    assert_eq!(
        gauss_legendre::<T>(&mut [], &mut [z; 2]).unwrap_err(),
        Error::EmptySlice { name: "nodes" }
    );
    assert_eq!(
        gauss_legendre(&mut [z; 3], &mut [z; 2]).unwrap_err(),
        ls("weights", 3, 2)
    );
    let g = |a: T, b: T, n: usize, w: usize, k: usize| {
        gauss_jacobi(a, b, &mut vec![z; n], &mut vec![z; w], &mut vec![z; k])
    };
    assert_eq!(
        g(nan, nan, 0, 1, 1).unwrap_err(),
        Error::EmptySlice { name: "nodes" }
    );
    assert_eq!(g(nan, nan, 3, 2, 1).unwrap_err(), ls("weights", 3, 2));
    assert_eq!(g(nan, nan, 3, 3, 1).unwrap_err(), ls("work", 3, 1));
    assert_eq!(
        common::error_name(&g(nan, nan, 3, 3, 3).unwrap_err()),
        Some("alpha")
    );
    assert_eq!(
        common::error_name(&g(z, nan, 3, 3, 3).unwrap_err()),
        Some("beta")
    );
    let r = gauss_gegenbauer(nan, &mut [z; 2], &mut [z; 2], &mut [z; 1]);
    assert_eq!(r.unwrap_err(), ls("work", 2, 1));
}

// Given multiple simultaneous faults across public calls, when run in both types, then the first fault in documented order is reported (D3.14).
#[test]
fn d3_14_multiple_fault_order() {
    fault_order::<f64>();
    fault_order::<f32>();
    fault_order_slices::<f64>();
    fault_order_slices::<f32>();
}
