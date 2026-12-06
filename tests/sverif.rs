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
    assert!(common::tables::replay_recurrence::<T, _>(recurrence_coefficients) > 0);
    assert!(common::tables::replay_recurrence_table::<T, _>(recurrence_table) > 0);
    for (name, method) in [
        ("chebyshev_series", chebyshev_series::<T> as fn(&[T], T) -> R<T>),
        ("legendre_series", legendre_series::<T>),
    ] {
        assert!(common::tables::replay_series::<T, _>(name, method) > 0);
    }
    for (name, method) in [("stieltjes", stieltjes::<T> as fn(&[T], &[T], &mut [T], &mut [T], &mut [T]) -> R<()>), ("lanczos", lanczos::<T>)] {
        assert!(common::tables::replay_discrete::<T, _>(name, |x, w, a, b| {
            let mut work = vec![T::ZERO; 2 * x.len()];
            method(x, w, a, b, &mut work)
        }) > 0);
    }
}

#[test]
fn skipped_tables_f64() {
    skipped_tables::<f64>();
}

#[test]
fn skipped_tables_f32() {
    skipped_tables::<f32>();
}

fn error_details<T: Float>() {
    let errors = [
        (
            legendre_p(0, T::from_f64(f64::NAN)).unwrap_err(),
            Error::InvalidInput { name: "x", reason: "must be finite" },
            "invalid input x: must be finite".to_owned(),
            Some("x"),
        ),
        (
            legendre_p(MAX_ORDER + 1, T::ZERO).unwrap_err(),
            Error::OrderTooLarge { name: "n", value: MAX_ORDER + 1, max: MAX_ORDER },
            format!("n = {} is above the limit {MAX_ORDER}", MAX_ORDER + 1),
            Some("n"),
        ),
        (
            gauss_legendre(&mut [T::ZERO; 2], &mut [T::ZERO; 1]).unwrap_err(),
            Error::LengthMismatch { name: "weights", expected: 2, found: 1 },
            "slice weights has length 1, it must have length 2".to_owned(),
            Some("weights"),
        ),
        (
            legendre_series::<T>(&[], T::ZERO).unwrap_err(),
            Error::EmptySlice { name: "coeffs" },
            "slice coeffs is empty".to_owned(),
            Some("coeffs"),
        ),
        (
            stieltjes(&[T::ZERO; 2], &[T::ONE; 2], &mut [T::ZERO; 2],
                &mut [T::ZERO; 2], &mut [T::ZERO; 4]).unwrap_err(),
            Error::NoConvergence { reason: "discrete Stieltjes residual has no positive finite norm" },
            "no convergence: discrete Stieltjes residual has no positive finite norm".to_owned(),
            None,
        ),
    ];
    for (actual, expected, display, name) in errors {
        assert_eq!(actual, expected);
        assert_eq!(common::error_name(&actual), name);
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
