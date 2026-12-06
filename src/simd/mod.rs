//! Safe dispatch; the scalar kernels remain the bit-exact reference.
use crate::batch::kernel;
#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
mod aarch64;
#[cfg(target_arch = "x86_64")]
mod x86_64;
fn neon() -> bool {
    #[cfg(all(target_arch = "aarch64", target_feature = "neon", feature = "std"))]
    {
        static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *ENABLED.get_or_init(|| {
            std::env::var("RICEMATH_ORTHOPOLY_BATCH_KERNEL").as_deref() != Ok("scalar")
        })
    }
    #[cfg(not(all(target_arch = "aarch64", target_feature = "neon", feature = "std")))]
    {
        cfg!(all(target_arch = "aarch64", target_feature = "neon"))
    }
}
fn avx2() -> bool {
    #[cfg(all(target_arch = "x86_64", feature = "std"))]
    {
        static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *ENABLED.get_or_init(|| {
            std::env::var("RICEMATH_ORTHOPOLY_BATCH_KERNEL").as_deref() != Ok("scalar")
                && std::is_x86_feature_detected!("avx2")
                && std::is_x86_feature_detected!("fma")
        })
    }
    #[cfg(not(all(target_arch = "x86_64", feature = "std")))]
    {
        cfg!(all(target_arch = "x86_64", target_feature = "avx2"))
    }
}
pub(crate) fn kernel_name() -> &'static str {
    if neon() {
        "aarch64 neon"
    } else if avx2() {
        "x86-64-v3 avx2"
    } else {
        "scalar"
    }
}
macro_rules! dispatch {
    ($name:ident, $scalar:ident, $($arg:ident: $ty:ty),+) => {
        pub(crate) fn $name($($arg: $ty),+) {
            #[cfg(target_arch = "x86_64")]
            if avx2() {
                // SAFETY: dispatch checks AVX2; slices are checked inside the kernel.
                return unsafe { x86_64::$name($($arg),+) };
            }
            #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
            if neon() {
                // SAFETY: NEON is enabled at compile time; kernels check slice lengths.
                return unsafe { aarch64::$name($($arg),+) };
            }
            kernel::$scalar($($arg),+);
        }
    };
}
dispatch!(recurrence_step_f64, recurrence_step, a: f64, b: f64, c: f64, xs: &[f64], p0: &mut [f64], p1: &mut [f64], done: &mut u64);
dispatch!(recurrence_step_f32, recurrence_step, a: f32, b: f32, c: f32, xs: &[f32], p0: &mut [f32], p1: &mut [f32], done: &mut u64);
dispatch!(chebyshev_step_f64, chebyshev_step, c: f64, xs: &[f64], b1: &mut [f64], b2: &mut [f64]);
dispatch!(chebyshev_step_f32, chebyshev_step, c: f32, xs: &[f32], b1: &mut [f32], b2: &mut [f32]);
dispatch!(legendre_step_f64, legendre_step, c: f64, a: f64, cn: f64, xs: &[f64], b1: &mut [f64], b2: &mut [f64]);
dispatch!(legendre_step_f32, legendre_step, c: f32, a: f32, cn: f32, xs: &[f32], b1: &mut [f32], b2: &mut [f32]);
#[cfg(test)]
mod tests {
    use super::{avx2, kernel_name, neon};
    const CHILD: &str = "RICEMATH_SIMD_TEST_CHILD";
    fn scalar_requested() -> bool {
        std::env::var("RICEMATH_ORTHOPOLY_BATCH_KERNEL").as_deref() == Ok("scalar")
    }
    #[test]
    fn dispatch_flags_match_the_machine() {
        // Given the process environment, when asking the flags, then they match detection.
        let want_neon =
            cfg!(all(target_arch = "aarch64", target_feature = "neon")) && !scalar_requested();
        assert_eq!(neon(), want_neon);
        #[cfg(target_arch = "x86_64")]
        assert_eq!(
            avx2(),
            !scalar_requested()
                && std::is_x86_feature_detected!("avx2")
                && std::is_x86_feature_detected!("fma")
        );
        #[cfg(not(target_arch = "x86_64"))]
        assert!(!avx2());
        let want = if neon() {
            "aarch64 neon"
        } else if avx2() {
            "x86-64-v3 avx2"
        } else {
            "scalar"
        };
        assert_eq!(kernel_name(), want);
    }
    #[test]
    fn scalar_override_disables_both_flags() {
        // Given the scalar override in a fresh process, when asking, then both flags are off.
        if std::env::var(CHILD).is_ok() {
            assert!(!neon());
            assert!(!avx2());
            assert_eq!(kernel_name(), "scalar");
            return;
        }
        let executable = std::env::current_exe().unwrap();
        // Cross-target children need the same runner as the parent test.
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
        let output = command
            .args([
                "--exact",
                "simd::tests::scalar_override_disables_both_flags",
            ])
            .env(CHILD, "1")
            .env("RICEMATH_ORTHOPOLY_BATCH_KERNEL", "scalar")
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
    }
}
