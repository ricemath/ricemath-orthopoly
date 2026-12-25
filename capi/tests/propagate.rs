//! Builds and runs the C99 harness for the `_propagate` exports and checks the header layout and
//! guards with C99 and C++ programs that include both headers in either order.
#![cfg_attr(
    not(all(unix, not(target_env = "musl"))),
    allow(dead_code, unused_imports)
)]
use std::path::{Path, PathBuf};
use std::process::Command;

mod tool_present;
#[cfg(all(unix, not(target_env = "musl")))]
use tool_present::tool_present;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

fn static_lib() -> Option<PathBuf> {
    // Look in the target directories; build the library when the test run did not.
    let top = root().parent()?.to_path_buf();
    let find = || {
        ["release", "debug"]
            .iter()
            .map(|p| {
                top.join("target")
                    .join(p)
                    .join("libricemath_orthopoly_capi.a")
            })
            .find(|p| p.exists())
    };
    if let Some(p) = find() {
        return Some(p);
    }
    let status = Command::new("cargo")
        .args([
            "build",
            "--offline",
            "--locked",
            "-p",
            "ricemath-orthopoly-capi",
        ])
        .current_dir(&top)
        .status()
        .ok()?;
    if !status.success() {
        return None;
    }
    find()
}

fn out_dir(name: &str) -> std::io::Result<PathBuf> {
    let dir = std::env::temp_dir().join(format!("rm_propagate_{}_{name}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn run(cmd: &mut Command) -> std::io::Result<()> {
    let out = cmd.output()?;
    assert!(
        out.status.success(),
        "{cmd:?}\n{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(())
}

#[test]
#[cfg(all(unix, not(target_env = "musl")))]
fn propagation_reference_replay_and_scenarios() {
    if !tool_present("cc", "--version") {
        return;
    }
    let lib = static_lib().expect("build the capi static library first");
    let exe = out_dir("harness").expect("temp dir").join("propagate");
    run(Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root().join("include"))
        .arg(root().join("tests/propagate.c"))
        .arg(&lib)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe))
    .expect("cc runs");
    run(Command::new(&exe).arg(root().join("../tests/data/uncertain_reference.tsv")))
        .expect("harness runs");
}

#[test]
#[cfg(all(unix, not(target_env = "musl")))]
fn recurrence_coefficients_uncertainty_forms_in_c() {
    if !tool_present("cc", "--version") {
        return;
    }
    // Given the mpmath rows, when the C forms run, then value, gradient, seam, note and status agree.
    let lib = static_lib().expect("build the capi static library first");
    let exe = out_dir("recurrence")
        .expect("temp dir")
        .join("recurrence_propagate");
    run(Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root().join("include"))
        .arg(root().join("tests/recurrence_propagate.c"))
        .arg(&lib)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe))
    .expect("cc runs");
    run(Command::new(&exe).arg(root().join("../tests/data/recurrence_uncertain_reference.tsv")))
        .expect("harness runs");
}

#[test]
#[cfg(all(unix, not(target_env = "musl")))]
fn guarded_measured_abi_in_both_orders_c99_and_cxx() {
    if !tool_present("cc", "--version") {
        return;
    }
    if !tool_present("c++", "--version") {
        return;
    }
    let dir = out_dir("guard").expect("temp dir");
    let inc = root().join("include");
    run(Command::new("cc")
        .args([
            "-std=c99",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-pedantic",
            "-fsyntax-only",
            "-I",
        ])
        .arg(&inc)
        .arg(root().join("tests/guarded_a.c")))
    .expect("cc runs");
    for (name, order) in [
        (
            "ab.cpp",
            "#include \"ricemath_orthopoly.h\"\n#include \"ricemath_orthopoly_uncertain.h\"\n",
        ),
        (
            "ba.cpp",
            "#include \"ricemath_orthopoly_uncertain.h\"\n#include \"ricemath_orthopoly.h\"\n",
        ),
        (
            "dup.cpp",
            "#include \"ricemath_orthopoly_uncertain.h\"\n#include \"ricemath_orthopoly_uncertain.h\"\n",
        ),
    ] {
        let src = dir.join(name);
        let text = format!(
            "#include <cstddef>\n{order}static_assert(sizeof(rm_measured) == 16, \"layout\");\n\
             static_assert(offsetof(rm_measured_out, note) == 16, \"layout\");\nint main() {{ return 0; }}\n"
        );
        std::fs::write(&src, text).expect("write");
        run(Command::new("c++")
            .args([
                "-std=c++11",
                "-Wall",
                "-Wextra",
                "-Werror",
                "-fsyntax-only",
                "-I",
            ])
            .arg(&inc)
            .arg(&src))
        .expect("c++ runs");
    }
    let plain = std::fs::read(inc.join("ricemath_orthopoly.h")).expect("plain header");
    assert!(!plain.windows(11).any(|w| w == b"rm_measured"));
}
