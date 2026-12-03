//! Observable regressions for quadrature, batch diagnostics and CPU dispatch.
mod common;
use ricemath_orthopoly::batch::{BatchError, batch_kernel};
use ricemath_orthopoly::{Error, gauss_legendre, gauss_lobatto_legendre, gauss_radau_legendre};

#[test]
fn batch_error_display_keeps_lengths_lane_and_cause() {
    // Given unequal slices, when formatted, then both lengths remain visible.
    assert_eq!(
        BatchError::LengthMismatch { xs: 3, out: 2 }.to_string(),
        "lengths: xs=3, out=2"
    );
    let error = Error::EmptySlice { name: "coeffs" };
    // Given shared or lane input errors, when formatted, then preserve context.
    for lane in [None, Some(7)] {
        let text = BatchError::Input { lane, error }.to_string();
        assert_eq!(text, format!("batch input {lane:?}: {error}"));
    }
}

#[test]
fn forced_scalar_dispatch_in_fresh_process() {
    // Given a fresh dispatch cache and a scalar override, when queried, then scalar wins.
    const CHILD: &str = "ORTHOPOLY_MUTANTS_DISPATCH_CHILD";
    if std::env::var_os(CHILD).is_some() {
        assert_eq!(batch_kernel(), "scalar");
        return;
    }
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "forced_scalar_dispatch_in_fresh_process"])
        .env(CHILD, "1")
        .env("RICEMATH_ORTHOPOLY_BATCH_KERNEL", "scalar")
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn exact_small_rules_preserve_nodes_weights_and_zero_bits() {
    // Given odd orders, when building symmetric rules, then the middle node is +0.
    for n in [1, 3, 5, 7, 9, 15, 31, 63] {
        let (mut x, mut w) = (vec![9.0_f64; n], vec![7.0; n]);
        gauss_legendre(&mut x, &mut w).unwrap();
        assert_eq!(x[n / 2].to_bits(), 0.0_f64.to_bits());
    }
    // Given the smallest endpoint rules, when built, then exact mathematics holds.
    let (mut x, mut w) = ([9.0_f64; 3], [7.0; 3]);
    gauss_lobatto_legendre(&mut x, &mut w).unwrap();
    assert_eq!(x, [-1.0, 0.0, 1.0]);
    assert_eq!(w, [1.0 / 3.0, 4.0 / 3.0, 1.0 / 3.0]);
    let (mut x, mut w) = ([9.0_f64; 2], [7.0; 2]);
    gauss_radau_legendre(&mut x, &mut w).unwrap();
    assert_eq!(x[0], -1.0);
    assert!((x[1] - 1.0 / 3.0).abs() <= f64::EPSILON);
    assert_eq!(w[0], 0.5);
    assert!((w[1] - 1.5).abs() <= 2.0 * f64::EPSILON);
}

#[test]
fn lobatto_four_nodes_have_the_exact_quadratic_roots() {
    // Given P3'(x) = (15*x*x - 3)/2, when built, then its roots are +/-1/sqrt(5).
    let (mut x, mut w) = ([0.0_f64; 4], [0.0; 4]);
    gauss_lobatto_legendre(&mut x, &mut w).unwrap();
    let root = 1.0 / libm::sqrt(5.0);
    assert_eq!(x[1].to_bits(), (-root).to_bits());
    assert_eq!(x[2].to_bits(), root.to_bits());
}

#[test]
fn radau_selected_nodes_keep_correctly_rounded_oracle_bits() {
    // Given independent 60-digit oracle nodes, when built, then these nodes round correctly.
    let table = common::Table::read::<f64>("gauss");
    let cols = table.index();
    for (n, i) in [(5, 4), (8, 2), (20, 10)] {
        let row = table
            .rows
            .iter()
            .find(|r| {
                r[cols["rule"]] == "gauss_radau_legendre"
                    && r[cols["n"]] == n.to_string()
                    && r[cols["i"]] == i.to_string()
            })
            .unwrap();
        let expected = common::num(&row[cols["x"]]);
        let (mut x, mut w) = (vec![0.0_f64; n], vec![0.0; n]);
        gauss_radau_legendre(&mut x, &mut w).unwrap();
        assert_eq!(x[i].to_bits(), expected.to_bits(), "n={n}, i={i}");
    }
}

#[test]
fn rounded_endpoint_seeds_report_newton_failure() {
    // Given a first f32 seed rounded to -1, when iterated, then reject its nonfinite step.
    let n = 1 << 15;
    let (mut x, mut w) = (vec![0.0_f32; n], vec![0.0; n]);
    assert_eq!(
        gauss_lobatto_legendre(&mut x, &mut w),
        Err(Error::NoConvergence {
            reason: "Lobatto node Newton iteration",
        })
    );
    assert_eq!(
        gauss_radau_legendre(&mut x, &mut w),
        Err(Error::NoConvergence {
            reason: "Radau node Newton iteration",
        })
    );
}
