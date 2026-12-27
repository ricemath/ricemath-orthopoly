//! Linux only: the shared library has the SONAME lib<name>.so, and a program linked with its full path
//! records only the short name.
#![cfg(target_os = "linux")]
#![expect(
    clippy::panic,
    reason = "test binary: a failed check or a failed external command stops the test with a message"
)]

use std::path::{Path, PathBuf};
use std::process::Command;

fn shared_library() -> PathBuf {
    // The test binary sits below target/<profile>/; the cdylib is written to target/<profile>.
    let exe = match std::env::current_exe() {
        Ok(p) => p,
        Err(e) => panic!("test binary path: {e}"),
    };
    let Some(profile_dir) = exe
        .ancestors()
        .find(|p| {
            matches!(
                p.file_name().and_then(|n| n.to_str()),
                Some("debug" | "release")
            )
        })
        .map(PathBuf::from)
    else {
        panic!("profile folder above the test binary");
    };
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
            .status();
        match status {
            Ok(s) => assert!(s.success(), "cargo build of the shared library failed"),
            Err(e) => panic!("run cargo build: {e}"),
        }
    }
    assert!(lib.exists(), "missing {}", lib.display());
    lib
}

fn readelf_dynamic(path: &Path) -> String {
    let out = match Command::new("readelf").arg("-d").arg(path).output() {
        Ok(o) => o,
        Err(e) => panic!("run readelf: {e}"),
    };
    assert!(out.status.success(), "readelf failed on {}", path.display());
    String::from_utf8_lossy(&out.stdout).into_owned()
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
fn shared_library_has_short_soname() {
    let lib = shared_library();
    let dynamic = readelf_dynamic(&lib);
    let soname = dynamic
        .lines()
        .find(|l| l.contains("(SONAME)"))
        .and_then(|l| l.split('[').nth(1))
        .and_then(|s| s.split(']').next());
    let Some(soname) = soname else {
        panic!("the library has no SONAME");
    };
    assert_eq!(soname, "libricemath_orthopoly_capi.so");
}

#[test]
fn program_linked_by_full_path_needs_only_short_name() {
    let lib = shared_library();
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("soname-link");
    if let Err(e) = std::fs::create_dir_all(&dir) {
        panic!("create folder: {e}");
    }
    let src = dir.join("main.c");
    if let Err(e) = std::fs::write(&src, "int main(void) { return 0; }\n") {
        panic!("write source: {e}");
    }
    let prog = dir.join("prog");
    let status = Command::new("cc")
        .arg("-o")
        .arg(&prog)
        .arg(&src)
        .arg("-Wl,--no-as-needed")
        .arg(&lib)
        .args(["-lm", "-ldl", "-lpthread"])
        .status();
    match status {
        Ok(s) => assert!(s.success(), "linking by full path failed"),
        Err(e) => panic!("run cc: {e}"),
    }
    let needed = needed_entries(&readelf_dynamic(&prog));
    assert!(
        needed.iter().any(|n| n == "libricemath_orthopoly_capi.so"),
        "NEEDED list {needed:?} lacks the short name"
    );
    assert!(
        needed.iter().all(|n| !n.contains('/')),
        "NEEDED list {needed:?} holds a path"
    );
}
