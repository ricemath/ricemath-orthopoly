//! Uncertainty forms of `recurrence_coefficients`. The reference rows are in
//! `tests/data/recurrence_uncertain_reference.tsv`, written by
//! `tools/oracle/recurrence_uncertain_reference.py` (mpmath, 50 digits). No value is typed here.

#![allow(
    clippy::float_cmp,
    reason = "the seam and exact-input checks compare exact zeros and parsed reference literals"
)]

use ricemath_orthopoly::{
    Family, Measured, UncertainError, WarningKind, recurrence_coefficients,
    recurrence_coefficients_propagate, recurrence_coefficients_u,
};
use std::fs;
use std::path::Path;

struct Row {
    fam: String,
    k: usize,
    a: f64,
    b: f64,
    out: String,
    value: f64,
    grad: [f64; 2],
}

fn rows() -> Vec<Row> {
    let text = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/recurrence_uncertain_reference.tsv"),
    )
    .unwrap();
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            Row {
                fam: f[0].to_string(),
                k: f[1].parse().unwrap(),
                a: f[2].parse().unwrap(),
                b: f[3].parse().unwrap(),
                out: f[4].to_string(),
                value: f[5].parse().unwrap(),
                grad: [f[6].parse().unwrap(), f[7].parse().unwrap()],
            }
        })
        .collect()
}

fn family(r: &Row) -> Family<f64> {
    match r.fam.as_str() {
        "legendre" => Family::Legendre,
        "hermite_h" => Family::HermiteH,
        "laguerre" => Family::Laguerre { alpha: r.a },
        "gegenbauer" => Family::Gegenbauer { lambda: r.a },
        "jacobi" => Family::Jacobi {
            alpha: r.a,
            beta: r.b,
        },
        other => panic!("family {other}"),
    }
}

fn close(got: f64, want: f64) -> bool {
    (got - want).abs() <= 1e-12 * want.abs().max(1.0)
}

#[test]
fn reference_rows_agree_with_mpmath() {
    // Given each reference row, when propagated, then value and both partials agree.
    let all = rows();
    assert!(all.len() > 60);
    for r in &all {
        let p = recurrence_coefficients_propagate(family(r), r.k, &[0.01, 0.01], None).unwrap();
        let one = if r.out == "alpha" { p.alpha } else { p.beta }.unwrap();
        assert!(
            close(one.output.value, r.value),
            "{} k={} {}",
            r.fam,
            r.k,
            r.out
        );
        for i in 0..2 {
            assert!(
                close(one.gradient[i], r.grad[i]),
                "{} k={} a={} b={} {} partial {i}: got {}, want {}",
                r.fam,
                r.k,
                r.a,
                r.b,
                r.out,
                one.gradient[i],
                r.grad[i]
            );
        }
    }
}

#[test]
fn value_bits_equal_plain_and_exact_gives_zero() {
    // Given a family, when the _u form runs, then values have the plain bits; exact inputs give std_dev 0.
    for r in rows().iter().filter(|r| r.out == "alpha") {
        let (pa, pb) = recurrence_coefficients(family(r), r.k).unwrap();
        let m = |v: f64| Measured::new(v, 0.01).unwrap();
        let fm = match r.fam.as_str() {
            "laguerre" => Family::Laguerre { alpha: m(r.a) },
            "gegenbauer" => Family::Gegenbauer { lambda: m(r.a) },
            "jacobi" => Family::Jacobi {
                alpha: m(r.a),
                beta: m(r.b),
            },
            "legendre" => Family::Legendre,
            _ => Family::HermiteH,
        };
        let u = recurrence_coefficients_u(fm, r.k).unwrap();
        assert_eq!(u.alpha.unwrap().value.to_bits(), pa.to_bits());
        assert_eq!(u.beta.unwrap().value.to_bits(), pb.to_bits());
        let z = recurrence_coefficients_propagate(family(r), r.k, &[0.0, 0.0], None).unwrap();
        assert_eq!(z.beta.unwrap().output.std_dev, 0.0);
    }
}

#[test]
fn correlated_case_uses_the_full_covariance() {
    // Given Jacobi with correlation r between alpha and beta, when propagated, then var = g^T D R D g.
    let row = rows()
        .into_iter()
        .find(|r| r.fam == "jacobi" && r.k == 2 && r.out == "beta" && r.a == 0.5)
        .unwrap();
    let (ua, ub) = (0.02, 0.03);
    for rho in [-0.8_f64, 0.0, 0.6, 1.0] {
        let c = [[1.0, rho], [rho, 1.0]];
        let p =
            recurrence_coefficients_propagate(family(&row), row.k, &[ua, ub], Some(&c)).unwrap();
        let g = row.grad;
        let var = (g[0] * ua).powi(2) + (g[1] * ub).powi(2) + 2.0 * rho * g[0] * g[1] * ua * ub;
        let sd = p.beta.unwrap().output.std_dev;
        assert!(
            (sd - var.sqrt()).abs() <= 1e-12 * sd.max(1e-300),
            "rho {rho}"
        );
    }
    let bad = [[1.0, 2.0], [2.0, 1.0]];
    assert!(matches!(
        recurrence_coefficients_propagate(family(&row), row.k, &[ua, ub], Some(&bad)),
        Err(UncertainError::BadCorrelation { .. })
    ));
}

#[test]
fn seam_alpha_equals_beta_keeps_the_limit_slope() {
    // Given Jacobi alpha = beta, when propagated, then alpha_k is 0 with the nonzero limit slope of the reference.
    let seam: Vec<Row> = rows()
        .into_iter()
        .filter(|r| r.fam == "jacobi" && r.a == r.b && r.out == "alpha" && r.k > 0)
        .collect();
    assert!(!seam.is_empty());
    for r in &seam {
        assert_eq!(r.value, 0.0);
        let p = recurrence_coefficients_propagate(family(r), r.k, &[0.01, 0.0], None).unwrap();
        let a = p.alpha.unwrap();
        assert_eq!(a.output.value, 0.0);
        assert!(a.gradient[0] != 0.0 && close(a.gradient[0], r.grad[0]));
        assert!(a.output.std_dev > 0.0, "the seam must not lose the slope");
    }
}

#[test]
fn near_limit_unused_inputs_and_errors() {
    // Given a parameter near its limit, when propagated, then near_limit is reported; bad input is refused.
    let f = Family::Laguerre { alpha: -0.99_f64 };
    let p = recurrence_coefficients_propagate(f, 2, &[0.01, 0.0], None).unwrap();
    let w = p.beta.unwrap().output.warning.unwrap();
    assert_eq!(w.kind, WarningKind::NearLimit);
    // Given a family with no parameter, then the std_dev is 0 and the gradient is 0.
    let l = recurrence_coefficients_propagate(Family::Legendre, 3, &[0.5, 0.5], None).unwrap();
    assert_eq!(l.beta.unwrap().output.std_dev, 0.0);
    // Given lambda = 0, then the plain error comes through.
    let g = Family::Gegenbauer { lambda: 0.0_f64 };
    assert!(matches!(
        recurrence_coefficients_propagate(g, 1, &[0.1, 0.0], None),
        Err(UncertainError::Plain(_))
    ));
    // Given a negative std_dev, then it is refused.
    assert!(matches!(
        recurrence_coefficients_propagate(f, 2, &[-1.0, 0.0], None),
        Err(UncertainError::BadStdDev { .. })
    ));
}
