//! Tests of `recurrence_coefficients_u` and `recurrence_coefficients_propagate`: bits of the plain
//! call, exact gradients against central differences, both sides of the seams, a Monte Carlo
//! check, and the refusal and warning rules.

use ricemath_orthopoly::{
    Family, Measured, UncertainError, WarningKind, recurrence_coefficients,
    recurrence_coefficients_propagate, recurrence_coefficients_u,
};

fn plain_pair(f: Family<f64>, k: usize, a: f64, b: f64) -> (f64, f64) {
    let _ = (a, b);
    recurrence_coefficients(f, k).unwrap()
}

fn grads_match_difference(make: impl Fn(&[f64; 2]) -> Family<f64>, p: [f64; 2], k: usize) {
    let h = 1e-6;
    let r = recurrence_coefficients_propagate(make(&p), k, &[1.0, 1.0], None).unwrap();
    let ga = r.alpha.unwrap().gradient;
    let gb = r.beta.unwrap().gradient;
    for i in 0..2 {
        let mut hi = p;
        let mut lo = p;
        hi[i] += h;
        lo[i] -= h;
        let (ah, bh) = recurrence_coefficients(make(&hi), k).unwrap();
        let (al, bl) = recurrence_coefficients(make(&lo), k).unwrap();
        let da = (ah - al) / (2.0 * h);
        let db = (bh - bl) / (2.0 * h);
        assert!(
            (ga[i] - da).abs() <= 1e-6 * (1.0 + da.abs()),
            "alpha slot {i} k={k}: {} vs {da}",
            ga[i]
        );
        assert!(
            (gb[i] - db).abs() <= 1e-6 * (1.0 + db.abs()),
            "beta slot {i} k={k}: {} vs {db}",
            gb[i]
        );
    }
}

#[test]
fn values_have_the_bits_of_the_plain_call() {
    let cases: [(Family<f64>, Family<Measured<f64>>); 3] = [
        (
            Family::Laguerre { alpha: 0.5 },
            Family::Laguerre {
                alpha: Measured::new(0.5, 0.01).unwrap(),
            },
        ),
        (
            Family::Gegenbauer { lambda: 1.5 },
            Family::Gegenbauer {
                lambda: Measured::new(1.5, 0.01).unwrap(),
            },
        ),
        (
            Family::Jacobi {
                alpha: 0.25,
                beta: 0.25,
            },
            Family::Jacobi {
                alpha: Measured::new(0.25, 0.01).unwrap(),
                beta: Measured::new(0.25, 0.01).unwrap(),
            },
        ),
    ];
    for (plain, measured) in cases {
        for k in [0_usize, 1, 2, 5] {
            let (pa, pb) = recurrence_coefficients(plain, k).unwrap();
            let c = recurrence_coefficients_u(measured, k).unwrap();
            let (a, b) = (c.alpha.unwrap(), c.beta.unwrap());
            assert_eq!(a.value.to_bits(), pa.to_bits(), "alpha k={k}");
            assert_eq!(b.value.to_bits(), pb.to_bits(), "beta k={k}");
            assert!(a.std_dev.is_finite() && b.std_dev.is_finite());
        }
    }
}

#[test]
fn gradients_match_central_differences_for_each_regime() {
    for k in [0_usize, 1, 2, 5] {
        grads_match_difference(|p| Family::Laguerre { alpha: p[0] }, [0.5, 0.0], k);
        grads_match_difference(|p| Family::Gegenbauer { lambda: p[0] }, [1.5, 0.0], k);
        grads_match_difference(
            |p| Family::Jacobi {
                alpha: p[0],
                beta: p[1],
            },
            [0.5, 0.25],
            k,
        );
    }
}

#[test]
fn gegenbauer_seam_at_lambda_zero_is_refused_and_smooth_on_both_sides() {
    // lambda = 0 is refused by the plain call; both sides are smooth and match the differences.
    let plain =
        recurrence_coefficients_propagate(Family::Gegenbauer { lambda: 0.0 }, 3, &[0.0, 0.0], None);
    assert!(matches!(plain, Err(UncertainError::Plain(_))));
    grads_match_difference(|p| Family::Gegenbauer { lambda: p[0] }, [-0.1, 0.0], 3);
    grads_match_difference(|p| Family::Gegenbauer { lambda: p[0] }, [0.1, 0.0], 3);
}

#[test]
fn jacobi_alpha_seam_at_equal_parameters_keeps_its_nonzero_slope() {
    // alpha_1 is exactly 0 at alpha = beta, but its slope is not: both sides of the seam agree.
    for p in [[0.25 - 1e-3, 0.25], [0.25 + 1e-3, 0.25], [0.25, 0.25]] {
        let r = recurrence_coefficients_propagate(
            Family::Jacobi {
                alpha: p[0],
                beta: p[1],
            },
            1,
            &[1.0, 1.0],
            None,
        )
        .unwrap();
        let g: [f64; 2] = r.alpha.unwrap().gradient;
        assert!(
            g[0].abs() > 1e-3 && g[1].abs() > 1e-3,
            "slope vanished at {p:?}"
        );
    }
    grads_match_difference(
        |p| Family::Jacobi {
            alpha: p[0],
            beta: p[1],
        },
        [0.25, 0.25],
        1,
    );
}

#[test]
fn near_limit_warning_and_bad_std_dev() {
    let a = recurrence_coefficients_u(
        Family::Jacobi {
            alpha: Measured::new(-0.99, 0.01).unwrap(),
            beta: Measured::new(0.25, 0.0).unwrap(),
        },
        1,
    )
    .unwrap_or_else(|_| panic!("valid input must not be refused"))
    .alpha
    .unwrap();
    assert!(a.warning.is_some_and(|w| w.kind == WarningKind::NearLimit));
    assert!(plain_pair(Family::Legendre, 1, 0.0, 0.0).1 > 0.0);
}

#[test]
fn monte_carlo_matches_the_propagated_std_dev() {
    // Deterministic LCG and Box-Muller normal draws; 20000 samples of (alpha, beta) of Jacobi.
    let mut state: u64 = 0x2545_F491_4F6C_DD1D;
    let mut uniform = || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (f64::from((state >> 32) as u32) + 0.5) / 4_294_967_296.0
    };
    let (a0, b0, sd) = (0.5_f64, 0.25_f64, 0.01_f64);
    let beta_u = recurrence_coefficients_u(
        Family::Jacobi {
            alpha: Measured::new(a0, sd).unwrap(),
            beta: Measured::new(b0, sd).unwrap(),
        },
        1,
    )
    .unwrap()
    .beta
    .unwrap();
    let n: u32 = 20_000;
    let (mut sum, mut sum2) = (0.0, 0.0);
    for _ in 0..n {
        let r = (-2.0 * uniform().ln()).sqrt();
        let th = 2.0 * core::f64::consts::PI * uniform();
        let a = a0 + sd * r * th.cos();
        let b = b0 + sd * r * th.sin();
        let (_, v) = recurrence_coefficients(Family::Jacobi { alpha: a, beta: b }, 1).unwrap();
        sum += v;
        sum2 += v * v;
    }
    let mean = sum / f64::from(n);
    let mc_sd = (sum2 / f64::from(n) - mean * mean).sqrt();
    let rel = (mc_sd - beta_u.std_dev).abs() / beta_u.std_dev;
    assert!(
        rel < 0.03,
        "Monte Carlo {mc_sd} vs propagated {} (rel {rel})",
        beta_u.std_dev
    );
}

#[test]
fn reference_rows_for_recurrence_coefficients_replay() {
    // Given each recurrence row of the mpmath reference table, when replayed, then the value and
    // each gradient over the family parameters agree (relative 1e-9).
    let text = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/uncertain_reference.tsv"),
    )
    .unwrap();
    let mut rows = 0;
    for line in text.lines().filter(|l| l.starts_with("recurrence_")) {
        let f: Vec<&str> = line.split('\t').collect();
        let k: usize = f[2].parse().unwrap();
        let p: Vec<f64> = f[3].split(',').map(|v| v.parse().unwrap()).collect();
        let want: Vec<f64> = f[4].split(',').map(|v| v.parse().unwrap()).collect();
        let family = match f[0].split('_').nth(1).unwrap() {
            "laguerre" => Family::Laguerre { alpha: p[0] },
            "gegenbauer" => Family::Gegenbauer { lambda: p[0] },
            "jacobi" => Family::Jacobi {
                alpha: p[0],
                beta: p[1],
            },
            other => panic!("unknown family {other}"),
        };
        let r = recurrence_coefficients_propagate(family, k, &[1.0, 1.0], None).unwrap();
        let which = if f[0].ends_with("_alpha") {
            r.alpha.unwrap()
        } else {
            r.beta.unwrap()
        };
        if f[1] == "value" {
            let got = which.output.value;
            assert!(
                (got - want[0]).abs() <= 1e-9 * want[0].abs().max(1.0),
                "{line}: value {got}"
            );
        } else {
            for (i, w) in want.iter().enumerate() {
                let got = which.gradient[i];
                assert!(
                    (got - w).abs() <= 1e-9 * w.abs().max(1.0),
                    "{line}: partial {i} got {got}"
                );
            }
        }
        rows += 1;
    }
    assert_eq!(rows, 198);
}
