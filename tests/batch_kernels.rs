//! Dispatch and lane boundaries preserve the scalar result bits.
mod common;
use p::batch::{batch_kernel, chebyshev_series_batch, eval_batch, legendre_series_batch};
use ricemath_orthopoly::{self as p, Family, Float};
#[test]
fn dispatch_matches_scalar_routines() {
    println!("{}", batch_kernel());
    #[cfg(not(feature = "simd"))]
    assert_eq!(batch_kernel(), "scalar");
    assert!(matches!(
        batch_kernel(),
        "scalar" | "x86-64-v3 avx2" | "aarch64 neon"
    ));
    check::<f64>(&fixture_points::<f64>());
    check::<f32>(&fixture_points::<f32>());
}
/// The points of every non-error fixture lane that `tests/batch.rs` reads.
fn fixture_points<T: Float>() -> Vec<T> {
    let mut points = Vec::new();
    for base in ["eval", "series"] {
        let table = common::Table::read::<T>(base);
        let columns = table.index();
        let x = table.col("x");
        for row in &table.rows {
            if columns.get("error").is_none_or(|&i| row[i] == "-") {
                points.push(T::from_f64(common::num(&row[x])));
            }
        }
    }
    assert_ne!(points.len(), 0);
    points
}
fn bits<T: Float>(x: T) -> u64 {
    x.to_f64().to_bits()
}
fn check<T: Float>(xs: &[T]) {
    let mut out = vec![T::ZERO; xs.len()];
    for n in [0, 1, 2, 17, 100] {
        eval_batch(Family::Legendre, n, xs, &mut out).unwrap();
        for (&x, &y) in xs.iter().zip(&out) {
            assert_eq!(bits(y), bits(p::legendre_p(n, x).unwrap()));
        }
    }
    let coeffs = [T::ONE, -T::TWO, T::HALF, T::ONE];
    for (batch, scalar) in [chebyshev_series_batch::<T>, legendre_series_batch::<T>]
        .into_iter()
        .zip([p::chebyshev_series::<T>, p::legendre_series::<T>])
    {
        batch(&coeffs, xs, &mut out).unwrap();
        for (&x, &y) in xs.iter().zip(&out) {
            assert_eq!(bits(y), bits(scalar(&coeffs, x).unwrap()));
        }
    }
}
#[test]
fn odd_lane_counts() {
    for n in 1..=17 {
        check::<f64>(&vec![0.25; n]);
        check::<f32>(&vec![0.25; n]);
    }
}
#[test]
fn special_values() {
    macro_rules! check_type {
        ($t:ty) => {
            let one: $t = 1.0;
            check::<$t>(&[
                -0.0,
                <$t>::from_bits(1),
                -<$t>::from_bits(1),
                <$t>::MAX,
                -<$t>::MAX,
                <$t>::from_bits(one.to_bits() - 1),
                <$t>::from_bits(one.to_bits() + 1),
                -<$t>::from_bits(one.to_bits() - 1),
                -<$t>::from_bits(one.to_bits() + 1),
                2.0,
                100.0,
                1.0e10,
            ]);
        };
    }
    check_type!(f64);
    check_type!(f32);
}

// Separate processes keep the cached dispatch override independent of parallel tests.
#[cfg(all(feature = "simd", feature = "std"))]
#[test]
fn feature_dispatch_matches_forced_scalar_bits() {
    const CHILD: &str = "RICEMATH_ORTHOPOLY_COMPARE_CHILD";
    const OVERRIDE: &str = "RICEMATH_ORTHOPOLY_BATCH_KERNEL";
    if std::env::var_os(CHILD).is_some() {
        if std::env::var(OVERRIDE).as_deref() == Ok("scalar") {
            assert_eq!(batch_kernel(), "scalar");
        }
        print_batch_bits::<f64>();
        print_batch_bits::<f32>();
        return;
    }
    let run = |scalar| {
        let executable = std::env::current_exe().unwrap();
        // Cross-target children need the same qemu runner as the parent test.
        let runner = if cfg!(target_arch = "aarch64") {
            std::env::var("CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER").ok()
        } else {
            None
        };
        let mut command = if let Some(runner) = runner {
            let mut args = runner.split_whitespace();
            let mut command = std::process::Command::new(args.next().unwrap());
            command.args(args).arg(executable);
            command
        } else {
            std::process::Command::new(executable)
        };
        command
            .args([
                "--exact",
                "feature_dispatch_matches_forced_scalar_bits",
                "--nocapture",
            ])
            .env(CHILD, "1");
        if scalar {
            command.env(OVERRIDE, "scalar");
        } else {
            command.env_remove(OVERRIDE);
        }
        let output = command.output().unwrap();
        assert!(output.status.success(), "{output:?}");
        String::from_utf8(output.stdout)
            .unwrap()
            .lines()
            .filter(|line| line.starts_with("batch bits:"))
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    let dispatched = run(false);
    assert_eq!(dispatched.len(), 22);
    assert_eq!(dispatched, run(true));
}
#[cfg(all(feature = "simd", feature = "std"))]
fn print_batch_bits<T: Float>() {
    let mut xs: Vec<_> = (0..67)
        .map(|i| T::from_f64(f64::from(i) / 16.0 - 2.0))
        .collect();
    xs.extend([T::ZERO, -T::ZERO, T::from_f64(1.0e30)]);
    let mut out = vec![T::ZERO; xs.len()];
    for family in [
        Family::Legendre,
        Family::ChebyshevT,
        Family::ChebyshevU,
        Family::HermiteH,
        Family::HermiteHe,
        Family::Laguerre { alpha: T::HALF },
        Family::Gegenbauer { lambda: T::HALF },
        Family::Jacobi {
            alpha: T::HALF,
            beta: -T::HALF,
        },
    ] {
        eval_batch(family, 100, &xs, &mut out).unwrap();
        println!(
            "batch bits: {:?}",
            out.iter().copied().map(bits).collect::<Vec<_>>()
        );
    }
    for batch in [chebyshev_series_batch::<T>, legendre_series_batch::<T>] {
        batch(&[T::ONE, -T::TWO, T::HALF, T::ONE], &xs, &mut out).unwrap();
        println!(
            "batch bits: {:?}",
            out.iter().copied().map(bits).collect::<Vec<_>>()
        );
    }
    eval_batch(Family::Legendre, 0, &xs, &mut out).unwrap();
    println!(
        "batch bits: {:?}",
        out.iter().copied().map(bits).collect::<Vec<_>>()
    );
}
