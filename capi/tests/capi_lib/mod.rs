//! Shared helper: builds the C static library into a folder of the repository and returns its path.
//!
//! The folder is `<repository>/target/capi-tests`, whatever `CARGO_TARGET_DIR` or
//! `CARGO_BUILD_TARGET` the test run has, so the library is found in every environment. A failed
//! build panics with the error text of `cargo`.
use std::path::{Path, PathBuf};
use std::process::Command;

/// The repository root: the parent of the `capi` crate folder.
fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map_or_else(|| PathBuf::from(".."), Path::to_path_buf)
}

/// Builds `ricemath-orthopoly-capi` (release, offline, locked) into `<repo>/target/capi-tests` and
/// returns the path of `release/libricemath_orthopoly_capi.a`. Panics with the error text when the
/// build fails or the library is not there.
pub(crate) fn static_lib() -> PathBuf {
    let root = repo_root();
    let target = root.join("target").join("capi-tests");
    let out = Command::new("cargo")
        .args([
            "build",
            "--offline",
            "--locked",
            "--release",
            "-p",
            "ricemath-orthopoly-capi",
            "--target-dir",
        ])
        .arg(&target)
        .current_dir(&root)
        .env_remove("CARGO_BUILD_TARGET")
        .output()
        .unwrap_or_else(|e| panic!("cannot start cargo build in {}: {e}", root.display()));
    assert!(
        out.status.success(),
        "cargo build of the capi static library failed in {}:\n{}",
        root.display(),
        String::from_utf8_lossy(&out.stderr)
    );
    let lib = target.join("release").join("libricemath_orthopoly_capi.a");
    assert!(
        lib.exists(),
        "cargo build succeeded but the static library is missing: {}",
        lib.display()
    );
    lib
}
