//! Linux only: the shared library has the SONAME lib<name>.so, and a program linked with its full path
//! records only the short name.
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;

type TestResult = Result<(), String>;

fn shared_library() -> Result<PathBuf, String> {
    // The test binary sits below target/<profile>/; the cdylib is written to target/<profile>.
    let exe = std::env::current_exe().map_err(|e| format!("test binary path: {e}"))?;
    let profile_dir = exe
        .ancestors()
        .find(|p| {
            matches!(
                p.file_name().and_then(|n| n.to_str()),
                Some("debug" | "release")
            )
        })
        .map(PathBuf::from)
        .ok_or_else(|| "profile folder above the test binary".to_string())?;
    let lib = profile_dir.join("libricemath_orthopoly_capi.so");
    if !lib.exists() {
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
    }
    if !lib.exists() {
        return Err(format!("missing {}", lib.display()));
    }
    Ok(lib)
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
    let lib = shared_library()?;
    let dynamic = readelf_dynamic(&lib)?;
    let soname = dynamic
        .lines()
        .find(|l| l.contains("(SONAME)"))
        .and_then(|l| l.split('[').nth(1))
        .and_then(|s| s.split(']').next());
    match soname {
        Some("libricemath_orthopoly_capi.so") => Ok(()),
        Some(other) => Err(format!("SONAME is {other}")),
        None => Err("the library has no SONAME".to_string()),
    }
}

#[test]
fn program_linked_by_full_path_needs_only_short_name() -> TestResult {
    let lib = shared_library()?;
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
    if !needed.iter().any(|n| n == "libricemath_orthopoly_capi.so") {
        return Err(format!("NEEDED list {needed:?} lacks the short name"));
    }
    if needed.iter().any(|n| n.contains('/')) {
        return Err(format!("NEEDED list {needed:?} holds a path"));
    }
    Ok(())
}
