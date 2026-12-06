//! Observable regressions for quadrature, batch diagnostics and CPU dispatch.
mod common;
use ricemath_orthopoly::batch::{BatchError, batch_kernel};
use ricemath_orthopoly::{Error, gauss_legendre, gauss_lobatto_legendre, gauss_radau_legendre};

fn child_command(executable: &std::path::Path, runner: Option<&str>) -> std::process::Command {
    if let Some(runner) = runner {
        // Cargo runner environment values use whitespace-separated program arguments.
        let mut words = runner.split_whitespace();
        let mut command = std::process::Command::new(words.next().unwrap());
        command.args(words).arg(executable);
        command
    } else {
        std::process::Command::new(executable)
    }
}

fn fresh_test_command() -> std::process::Command {
    // Command does not inherit Cargo's runner invocation or QEMU's -L argument.
    let runner_key = match (std::env::consts::ARCH, std::env::consts::OS) {
        ("aarch64", "linux") => Some("CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER"),
        ("riscv64", "linux") => Some("CARGO_TARGET_RISCV64GC_UNKNOWN_LINUX_GNU_RUNNER"),
        ("s390x", "linux") => Some("CARGO_TARGET_S390X_UNKNOWN_LINUX_GNU_RUNNER"),
        _ => None,
    };
    let runner = runner_key.and_then(|key| std::env::var(key).ok());
    child_command(&std::env::current_exe().unwrap(), runner.as_deref())
}

#[test]
fn child_command_preserves_runner_sysroot_and_executable() {
    // Given a cross runner with a sysroot, when launching, then retain its arguments.
    let executable = std::path::Path::new("test directory/test executable");
    for (runner, program, sysroot) in [
        (
            "qemu-aarch64-static -L /usr/aarch64-linux-gnu",
            "qemu-aarch64-static",
            "/usr/aarch64-linux-gnu",
        ),
        (
            "qemu-riscv64-static -L /usr/riscv64-linux-gnu",
            "qemu-riscv64-static",
            "/usr/riscv64-linux-gnu",
        ),
        (
            "qemu-s390x-static -L /usr/s390x-linux-gnu",
            "qemu-s390x-static",
            "/usr/s390x-linux-gnu",
        ),
    ] {
        let command = child_command(executable, Some(runner));
        assert_eq!(command.get_program(), program);
        assert_eq!(
            command.get_args().collect::<Vec<_>>(),
            ["-L", sysroot, executable.to_str().unwrap()]
        );
    }
    // Given no runner, when launching natively, then execute the test binary directly.
    let command = child_command(executable, None);
    assert_eq!(command.get_program(), executable);
    assert_eq!(command.get_args().count(), 0);
}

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
fn dispatch_override_in_fresh_process() {
    // Given a fresh cache, when the override is scalar or absent, then dispatch honors it.
    const CHILD: &str = "ORTHOPOLY_MUTANTS_DISPATCH_CHILD";
    if let Ok(mode) = std::env::var(CHILD) {
        #[cfg(all(target_arch = "x86_64", feature = "std"))]
        let avx2 = std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma");
        #[cfg(not(all(target_arch = "x86_64", feature = "std")))]
        let avx2 = cfg!(all(target_arch = "x86_64", target_feature = "avx2"));
        let expected = if !cfg!(feature = "simd") || (mode == "scalar" && cfg!(feature = "std")) {
            "scalar"
        } else if cfg!(all(target_arch = "aarch64", target_feature = "neon")) {
            "aarch64 neon"
        } else if avx2 {
            "x86-64-v3 avx2"
        } else {
            "scalar"
        };
        assert_eq!(batch_kernel(), expected);
        return;
    }
    for mode in ["scalar", "native"] {
        let mut command = fresh_test_command();
        command
            .args(["--exact", "dispatch_override_in_fresh_process"])
            .env(CHILD, mode)
            .env_remove("RICEMATH_ORTHOPOLY_BATCH_KERNEL");
        if mode == "scalar" {
            command.env("RICEMATH_ORTHOPOLY_BATCH_KERNEL", "scalar");
        }
        let output = command.output().unwrap();
        assert!(output.status.success(), "{output:?}");
    }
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
    for (n, i, column) in [(5, 4, "x"), (8, 2, "x"), (20, 10, "x"), (5, 3, "w")] {
        let row = table
            .rows
            .iter()
            .find(|r| {
                r[cols["rule"]] == "gauss_radau_legendre"
                    && r[cols["n"]] == n.to_string()
                    && r[cols["i"]] == i.to_string()
            })
            .unwrap();
        let expected = common::num(&row[cols[column]]);
        let (mut x, mut w) = (vec![0.0_f64; n], vec![0.0; n]);
        gauss_radau_legendre(&mut x, &mut w).unwrap();
        let actual = if column == "x" { x[i] } else { w[i] };
        assert_eq!(
            actual.to_bits(),
            expected.to_bits(),
            "n={n}, i={i}, {column}"
        );
    }
}

#[test]
fn rounded_endpoint_seeds_report_newton_failure() {
    // Given a first f32 seed rounded to -1, when iterated, then fail promptly.
    const CHILD: &str = "ORTHOPOLY_MUTANTS_ENDPOINT_CHILD";
    if std::env::var_os(CHILD).is_none() {
        let mut child = fresh_test_command()
            .args(["--exact", "rounded_endpoint_seeds_report_newton_failure"])
            .env(CHILD, "1")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let start = std::time::Instant::now();
        loop {
            if let Some(status) = child.try_wait().unwrap() {
                assert!(status.success(), "endpoint child returned {status}");
                return;
            }
            if start.elapsed() >= core::time::Duration::from_secs(3) {
                child.kill().unwrap();
                child.wait().unwrap();
                panic!("endpoint Newton failure exceeded three seconds");
            }
            std::thread::sleep(core::time::Duration::from_millis(10));
        }
    }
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

// Two-component arithmetic keeps cancellation in the independent integer polynomial
// below from hiding which side of an adjacent-float midpoint contains its root.
fn precise_product(a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
    let hi = a.0 * b.0;
    let lo = libm::fma(a.0, b.0, -hi) + a.0 * b.1 + a.1 * b.0 + a.1 * b.1;
    let sum = hi + lo;
    (sum, lo - (sum - hi))
}

fn precise_sum(a: (f64, f64), b: f64) -> (f64, f64) {
    let hi = a.0 + b;
    let v = hi - a.0;
    let lo = (a.0 - (hi - v)) + (b - v) + a.1;
    let sum = hi + lo;
    (sum, lo - (sum - hi))
}

#[test]
fn legendre_fifteen_node_brackets_exact_polynomial_root() {
    // Given 2048*P15(x)/x, when evaluated at rounding midpoints, then it changes sign.
    // These integer coefficients follow the polynomial definition, not Newton iteration.
    let coefficients = [
        9_694_845.0,
        -35_102_025.0,
        50_702_925.0,
        -37_182_145.0,
        14_549_535.0,
        -2_909_907.0,
        255_255.0,
        -6_435.0,
    ];
    let (mut x, mut w) = ([0.0_f64; 15], [0.0; 15]);
    gauss_legendre(&mut x, &mut w).unwrap();
    let root = x[9];
    let half_ulp = (f64::from_bits(root.to_bits() + 1) - root) / 2.0;
    let residuals = [-half_ulp, half_ulp].map(|offset| {
        let z = precise_product((root, offset), (root, offset));
        let result = coefficients
            .into_iter()
            .fold((0.0, 0.0), |p, c| precise_sum(precise_product(p, z), c));
        result.0 + result.1
    });
    assert!(residuals[0] * residuals[1] < 0.0, "{residuals:?}");
}
