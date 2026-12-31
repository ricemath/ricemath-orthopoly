//! The replay helpers accept the oracle and reject wrong results: each `should_panic` test
//! gives a helper a broken result and expects the panic with the list of failed rows. The
//! accept tests feed the helpers the fixture values themselves (no routine of the crate), so
//! they prove that the bounds and the properties of the fixtures hold for exact data.

mod common;

use ricemath_orthopoly::legendre::{legendre_p, legendre_p_all, legendre_p_with_derivative};
use ricemath_orthopoly::{Error, Family};

#[test]
#[should_panic(expected = "failed rows")]
fn eval_rejects_a_value_off_by_a_small_factor() {
    common::eval::replay::<f64, _>("legendre_p", |n, _, _, x| {
        legendre_p(n, x).map(|v| v * (1.0 + 1e-11))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn eval_rejects_a_wrong_derivative() {
    common::eval::replay_with_derivative::<f32, _>("legendre_p", |n, _, _, x| {
        legendre_p_with_derivative(n, x).map(|(p, d)| (p, d * 1.001))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn eval_rejects_a_missing_input_check() {
    common::eval::replay::<f64, _>("legendre_p", |n, _, _, x: f64| {
        Ok(legendre_p(n.min(200), if x.is_finite() { x } else { 0.5 }).unwrap())
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn eval_rejects_a_fill_form_that_skips_the_last_order() {
    common::eval::replay_all::<f64, _>("legendre_p", |_, _, x, out: &mut [f64]| {
        let n = out.len();
        legendre_p_all(x, out)?;
        if n > 1 {
            out[n - 1] = 0.0;
        }
        Ok(())
    });
}

/// The Gauss oracle of the fixture, through a closure that copies it into the slices and
/// makes the error checks of the helper.
fn oracle_rule(
    rule: &'static str,
    scale: f64,
) -> impl Fn(f64, f64, &mut [f64], &mut [f64]) -> Result<(), Error> {
    move |a, b, x, w| {
        if x.is_empty() {
            return Err(Error::EmptySlice { name: "nodes" });
        }
        if w.len() != x.len() {
            return Err(Error::LengthMismatch {
                name: "weights",
                expected: x.len(),
                found: w.len(),
            });
        }
        if x.len() > ricemath_orthopoly::MAX_ORDER {
            return Err(Error::OrderTooLarge {
                name: "nodes",
                value: x.len(),
                max: 0,
            });
        }
        let (aa, bb) = match rule {
            "gauss_gen_laguerre" | "gauss_gegenbauer" => (Some(a), None),
            "gauss_jacobi" => (Some(a), Some(b)),
            "gauss_laguerre" => (Some(0.0), None),
            _ => (None, None),
        };
        let (ox, ow) =
            common::gauss::oracle::<f64>(rule, aa, bb, x.len()).ok_or(Error::InvalidInput {
                name: if b < -0.9 || b.is_infinite() {
                    "beta"
                } else if rule == "gauss_gegenbauer" {
                    "lambda"
                } else {
                    "alpha"
                },
                reason: "no oracle rule",
            })?;
        for i in 0..x.len() {
            x[i] = ox[i];
            w[i] = ow[i] * scale;
        }
        Ok(())
    }
}

#[test]
fn gauss_accepts_the_oracle() {
    for rule in [
        "gauss_legendre",
        "gauss_laguerre",
        "gauss_jacobi",
        "gauss_hermite_e",
        "gauss_radau_legendre",
    ] {
        let r = common::gauss::replay_values::<f64, _>(rule, oracle_rule(rule, 1.0));
        assert!(r.rules > 0 && r.moments > 0, "{rule}: {r:?}");
    }
}

#[test]
#[should_panic(expected = "failed rows")]
fn gauss_rejects_weights_off_by_a_small_factor() {
    common::gauss::replay_values::<f64, _>(
        "gauss_legendre",
        oracle_rule("gauss_legendre", 1.0 + 1e-10),
    );
}

#[test]
#[should_panic(expected = "failed rows")]
fn gauss_rejects_a_missing_parameter_check() {
    common::gauss::replay::<f64, _>("gauss_jacobi", |a, b, x, w| {
        oracle_rule("gauss_jacobi", 1.0)(a.max(0.0), b.max(0.0), x, w)
    });
}

#[test]
fn recurrence_accepts_the_oracle() {
    let (_, rows) = common::tables::rec_rows::<f64>();
    let n = common::tables::replay_recurrence::<f64, _>(|fam, k| {
        if k > ricemath_orthopoly::MAX_ORDER {
            return Err(Error::OrderTooLarge {
                name: "k",
                value: k,
                max: 0,
            });
        }
        fam.check()?;
        let r = rows
            .iter()
            .find(|r| {
                r.k == k
                    && r.error.is_none()
                    && common::family::<f64>(
                        &r.family,
                        r.a.unwrap_or(f64::NAN),
                        r.b.unwrap_or(f64::NAN),
                    ) == fam
            })
            .expect("row");
        Ok((r.alpha.unwrap(), r.beta.unwrap()))
    });
    assert_eq!(n, rows.len());
}

#[test]
#[should_panic(expected = "failed rows")]
fn recurrence_rejects_a_wrong_beta() {
    common::tables::replay_recurrence::<f64, _>(|fam, k| {
        fam.check()?;
        let beta = match fam {
            Family::Legendre => 0.25,
            _ => 1.0,
        };
        Ok((0.0, beta + f64::from(u32::try_from(k).unwrap())))
    });
}

#[test]
fn series_accepts_the_direct_sum() {
    let n = common::tables::replay_series::<f64, _>("legendre_series", |c, x| {
        if c.is_empty() {
            return Err(Error::EmptySlice { name: "coeffs" });
        }
        if c.iter().any(|v| v.is_nan()) {
            return Err(Error::InvalidInput {
                name: "coeffs",
                reason: "NaN",
            });
        }
        let mut p = vec![0.0; c.len()];
        legendre_p_all(x, &mut p)?;
        Ok(c.iter().zip(&p).map(|(a, b)| a * b).sum())
    });
    assert!(n > 0);
}

#[test]
#[should_panic(expected = "failed rows")]
fn series_rejects_a_dropped_last_term() {
    common::tables::replay_series::<f64, _>("legendre_series", |c, x| {
        let mut p = vec![0.0; c.len()];
        legendre_p_all(x, &mut p)?;
        Ok(c.iter().zip(&p).take(c.len() - 1).map(|(a, b)| a * b).sum())
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn discrete_rejects_zero_coefficients() {
    common::tables::replay_discrete::<f64, _>("lanczos", |_, _, a, b| {
        a.fill(0.0);
        b.fill(0.0);
        Ok(())
    });
}

/// A plain Stieltjes procedure in orthonormal form (test only, with `Vec`), to prove that the
/// discrete helper accepts a correct method.
fn plain_stieltjes(x: &[f64], w: &[f64], a: &mut [f64], b: &mut [f64]) -> Result<(), Error> {
    if x.is_empty() {
        return Err(Error::EmptySlice { name: "nodes" });
    }
    if w.len() != x.len() {
        return Err(Error::LengthMismatch {
            name: "weights",
            expected: x.len(),
            found: w.len(),
        });
    }
    if b.len() != a.len() {
        return Err(Error::LengthMismatch {
            name: "beta",
            expected: a.len(),
            found: b.len(),
        });
    }
    if a.len() > x.len() {
        return Err(Error::LengthMismatch {
            name: "alpha",
            expected: x.len(),
            found: a.len(),
        });
    }
    if w.iter().any(|v| !(*v > 0.0 && v.is_finite())) {
        return Err(Error::InvalidInput {
            name: "weights",
            reason: "must be finite and > 0",
        });
    }
    if x.iter().any(|v| !v.is_finite()) {
        return Err(Error::InvalidInput {
            name: "nodes",
            reason: "must be finite",
        });
    }
    let m = a.len();
    b[0] = w.iter().sum();
    let mut q_prev = vec![0.0; x.len()];
    let mut q = vec![1.0 / b[0].sqrt(); x.len()];
    for k in 0..m {
        a[k] = (0..x.len()).map(|i| w[i] * x[i] * q[i] * q[i]).sum();
        if k + 1 == m {
            break;
        }
        let r: Vec<f64> = (0..x.len())
            .map(|i| (x[i] - a[k]) * q[i] - if k > 0 { b[k].sqrt() * q_prev[i] } else { 0.0 })
            .collect();
        b[k + 1] = (0..x.len()).map(|i| w[i] * r[i] * r[i]).sum();
        let s = b[k + 1].sqrt();
        q_prev = q;
        q = r.iter().map(|v| v / s).collect();
    }
    Ok(())
}

#[test]
fn discrete_accepts_a_plain_stieltjes() {
    let n = common::tables::replay_discrete::<f64, _>("stieltjes", plain_stieltjes);
    assert!(n > 0);
}

#[test]
fn gauss_rejects_mismatched_arrays_without_skipping_checks() {
    // Given oracle arrays, when any has an extra entry, then replay records a shape failure.
    let (_, rules) = common::gauss::rules::<f64>("gauss_legendre");
    let original = rules.first().expect("oracle rule");
    for changed in 0..8 {
        let mut g = original.clone();
        let (mut x, mut w) = (g.x.clone(), g.w.clone());
        match changed {
            0 => x.push(0.0),
            1 => w.push(0.0),
            2 => g.w.push(0.0),
            3 => g.kx.push(0.0),
            4 => g.kw.push(0.0),
            5 => g.x_ref.push(None),
            6 => g.w_ref.push(None),
            _ => x.clear(),
        }
        let mut report = common::gauss::Report::default();
        let mut failures = Vec::new();
        common::gauss::check_rule(&g, &x, &w, f64::EPSILON, &mut report, &mut failures);
        assert_eq!(failures.len(), 1, "array {changed}: {failures:?}");
        assert!(failures[0].contains("arrays must all have length"));
        assert_eq!((report.nodes, report.moments), (0, 0));
    }
}

#[test]
fn fixture_cells_report_missing_columns_and_short_rows() {
    // Given a table schema, when a cell is absent, then its error names the table and column.
    let table = common::Table {
        name: "schema-check".into(),
        columns: vec!["value".into()],
        rows: Vec::new(),
    };
    assert_eq!(table.field(&["present".into()], "value"), Ok("present"));
    for (row, column) in [(vec![], "value"), (vec!["present".into()], "absent")] {
        let error = table.field(&row, column).unwrap_err();
        assert!(error.contains("schema-check") && error.contains(column));
    }
}
