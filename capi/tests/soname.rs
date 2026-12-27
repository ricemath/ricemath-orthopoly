//! Linux only: the shared library has the SONAME lib<name>.so, and a program linked with its full path
//! records only the short name.
#![cfg(target_os = "linux")]

use std::path::PathBuf;
use std::process::Command;

fn shared_library() -> PathBuf {
    // The test binary sits below target/<profile>/; the cdylib is written to target/<profile>.
    let exe = std::env::current_exe().expect("test binary path");
    let profile_dir = exe
        .ancestors()
        .find(|p| {
            matches!(
                p.file_name().and_then(|n| n.to_str()),
                Some("debug" | "release")
            )
        })
        .expect("profile folder above the test binary")
        .to_path_buf();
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
            .expect("run cargo build");
        assert!(status.success(), "cargo build of the shared library failed");
    }
    assert!(lib.exists(), "missing {}", lib.display());
    lib
}

fn readelf_dynamic(path: &PathBuf) -> String {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .expect("run readelf");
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
        .and_then(|s| s.split(']').next())
        .expect("the library has a SONAME");
    assert_eq!(soname, "libricemath_orthopoly_capi.so");
}

#[test]
fn program_linked_by_full_path_needs_only_short_name() {
    let lib = shared_library();
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("soname-link");
    std::fs::create_dir_all(&dir).expect("create folder");
    let src = dir.join("main.c");
    std::fs::write(&src, "int main(void) { return 0; }\n").expect("write source");
    let prog = dir.join("prog");
    let status = Command::new("cc")
        .arg("-o")
        .arg(&prog)
        .arg(&src)
        .arg("-Wl,--no-as-needed")
        .arg(&lib)
        .args(["-lm", "-ldl", "-lpthread"])
        .status()
        .expect("run cc");
    assert!(status.success(), "linking by full path failed");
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
