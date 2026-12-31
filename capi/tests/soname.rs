//! Linux only: the shared library has the SONAME lib<name>.so, and a program linked with its full path
//! records only the short name.
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;

type TestResult = Result<(), String>;

const LIB_FILE: &str = "libricemath_orthopoly_capi.so";
const BUILD_HOST: &str = env!("BUILD_HOST");
const BUILD_TARGET: &str = env!("BUILD_TARGET");

/// The target folder: `CARGO_TARGET_DIR`, or target/ of the workspace.
fn target_base() -> PathBuf {
    match std::env::var_os("CARGO_TARGET_DIR") {
        Some(dir) => PathBuf::from(dir),
        None => Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("target"),
    }
}

/// Looks for the library: the profile folder above the test binary first, then the target folder and
/// the target-triple folder, each with and without release/ and debug/.
fn find_library(exe: &Path) -> Option<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(profile) = exe.ancestors().find(|p| {
        matches!(
            p.file_name().and_then(|n| n.to_str()),
            Some("debug" | "release")
        )
    }) {
        dirs.push(profile.to_path_buf());
    }
    let base = target_base();
    for root in [base.clone(), base.join(BUILD_TARGET)] {
        dirs.push(root.join("release"));
        dirs.push(root.join("debug"));
        dirs.push(root);
    }
    dirs.into_iter()
        .map(|d| d.join(LIB_FILE))
        .find(|p| p.is_file())
}

/// Returns the shared library, or None when this test binary cannot have one: a musl build or a
/// cross-built test (target differs from the build host) with no library in the target folder.
fn shared_library() -> Result<Option<PathBuf>, String> {
    // The test binary sits below target/<profile>/; the cdylib is written to target/<profile>.
    let exe = std::env::current_exe().map_err(|e| format!("test binary path: {e}"))?;
    if let Some(lib) = find_library(&exe) {
        return Ok(Some(lib));
    }
    if cfg!(target_env = "musl") || BUILD_TARGET != BUILD_HOST {
        use std::io::Write;
        let _ = writeln!(
            std::io::stderr(),
            "soname: no {LIB_FILE} for this musl or cross-built test; the SONAME check is skipped"
        );
        return Ok(None);
    }
    let status = Command::new(env!("CARGO"))
        .args([
            "build",
            "--offline",
            "--locked",
            "-p",
            "ricemath-orthopoly-capi",
            "--lib",
        ])
        .status()
        .map_err(|e| format!("run cargo build: {e}"))?;
    if !status.success() {
        return Err("cargo build of the shared library failed".to_string());
    }
    find_library(&exe)
        .map(Some)
        .ok_or_else(|| format!("missing {LIB_FILE} under {}", target_base().display()))
}

fn readelf_dynamic(path: &Path) -> Result<String, String> {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .map_err(|e| format!("run readelf: {e}"))?;
    if !out.status.success() {
        return Err(format!("readelf failed on {}", path.display()));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn needed_entries(dynamic: &str) -> Vec<String> {
    dynamic
        .lines()
        .filter(|l| l.contains("(NEEDED)"))
        .filter_map(|l| l.split('[').nth(1).and_then(|s| s.split(']').next()))
        .map(str::to_owned)
        .collect()
}

#[test]
fn shared_library_has_short_soname() -> TestResult {
    let Some(lib) = shared_library()? else {
        return Ok(());
    };
    let dynamic = readelf_dynamic(&lib)?;
    let soname = dynamic
        .lines()
        .find(|l| l.contains("(SONAME)"))
        .and_then(|l| l.split('[').nth(1))
        .and_then(|s| s.split(']').next());
    match soname {
        Some(LIB_FILE) => Ok(()),
        Some(other) => Err(format!("SONAME is {other}")),
        None => Err("the library has no SONAME".to_string()),
    }
}

#[test]
fn program_linked_by_full_path_needs_only_short_name() -> TestResult {
    let Some(lib) = shared_library()? else {
        return Ok(());
    };
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("soname-link");
    std::fs::create_dir_all(&dir).map_err(|e| format!("create folder: {e}"))?;
    let src = dir.join("main.c");
    std::fs::write(&src, "int main(void) { return 0; }\n")
        .map_err(|e| format!("write source: {e}"))?;
    let prog = dir.join("prog");
    let status = Command::new("cc")
        .arg("-o")
        .arg(&prog)
        .arg(&src)
        .arg("-Wl,--no-as-needed")
        .arg(&lib)
        .args(["-lm", "-ldl", "-lpthread"])
        .status()
        .map_err(|e| format!("run cc: {e}"))?;
    if !status.success() {
        return Err("linking by full path failed".to_string());
    }
    let needed = needed_entries(&readelf_dynamic(&prog)?);
    if !needed.iter().any(|n| n == LIB_FILE) {
        return Err(format!("NEEDED list {needed:?} lacks the short name"));
    }
    if needed.iter().any(|n| n.contains('/')) {
        return Err(format!("NEEDED list {needed:?} holds a path"));
    }
    Ok(())
}
