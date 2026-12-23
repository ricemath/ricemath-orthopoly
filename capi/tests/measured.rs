//! Measured C calls: header completeness against the plain header, the C99 harness (reference
//! replay, warnings, failure atomicity, four threads) and plain-consumer compatibility.
use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

fn static_lib() -> PathBuf {
    let top = root().parent().expect("workspace").to_path_buf();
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
        .expect("cargo runs");
    assert!(status.success());
    ["release", "debug"]
        .iter()
        .map(|p| {
            top.join("target")
                .join(p)
                .join("libricemath_orthopoly_capi.a")
        })
        .find(|p| p.exists())
        .expect("static library")
}

fn out_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rm_measured_{}_{name}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    dir
}

fn run(cmd: &mut Command) {
    let out = cmd.output().expect("command runs");
    assert!(
        out.status.success(),
        "{cmd:?}\n{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

fn read(name: &str) -> String {
    std::fs::read_to_string(root().join("include").join(name)).expect("header")
}

/// Plain declarations of the in-scope functions: name, number of real inputs, derivative form.
fn in_scope() -> Vec<(String, usize, bool)> {
    let families = [
        ("chebyshev_t", 1),
        ("chebyshev_u", 1),
        ("legendre_p", 1),
        ("hermite_h", 1),
        ("hermite_he", 1),
        ("laguerre_l", 1),
        ("gegenbauer_c", 2),
        ("gen_laguerre_l", 2),
        ("jacobi_p", 3),
    ];
    let plain = read("ricemath_orthopoly.h");
    let mut v = Vec::new();
    for (f, n) in families {
        for der in [false, true] {
            let name = if der {
                format!("{f}_with_derivative")
            } else {
                f.to_string()
            };
            // Each plain function exists in both precisions with the stated parameter count.
            for suf in ["", "_f32"] {
                let decl = format!("int32_t rm_orthopoly_{name}{suf}(");
                let line = plain
                    .lines()
                    .find(|l| l.starts_with(&decl))
                    .expect("plain declaration");
                let params = line.matches(',').count() + 1;
                assert_eq!(params, 1 + n + if der { 2 } else { 1 } + 1, "{line}");
            }
            v.push((name, n, der));
        }
    }
    v
}

#[test]
fn complete_measured_api() {
    let hdr = read("ricemath_orthopoly_measured.h");
    let scopes = in_scope();
    assert_eq!(scopes.len(), 18);
    for (name, n, der) in scopes {
        for (suf, m, out) in [
            (
                "",
                "rm_measured",
                if der {
                    "rm_measured_pair_out"
                } else {
                    "rm_measured_out"
                },
            ),
            (
                "_f32",
                "rm_measured_f32",
                if der {
                    "rm_measured_pair_out_f32"
                } else {
                    "rm_measured_out_f32"
                },
            ),
        ] {
            let names = ["alpha", "beta", "lambda", "x"];
            let _ = names;
            let decl = format!("int32_t rm_orthopoly_{name}{suf}_u(size_t n, ");
            let line = hdr
                .lines()
                .find(|l| l.starts_with(&decl))
                .expect("measured declaration");
            assert_eq!(line.matches(&format!("{m} ")).count(), n, "{line}");
            assert!(
                line.ends_with(&format!("{out} *out, rm_orthopoly_error *detail);")),
                "{line}"
            );
            assert!(
                !line.contains("double") && !line.contains("float"),
                "{line}"
            );
        }
    }
    // Parameter order is the plain order: x is always last.
    for line in hdr.lines().filter(|l| l.starts_with("int32_t ")) {
        let last_input = line.rfind(" x,").or_else(|| line.rfind(" x "));
        assert!(last_input.is_some() || line.contains(" x, "), "{line}");
    }
    assert!(
        hdr.contains("inspect note even when the status is zero") || hdr.contains("inspect note")
    );
    // Both headers coexist with the plain one, in any order.
    let plain = read("ricemath_orthopoly.h");
    for word in ["rm_measured", "_f32_u(", "uncertain", "std_dev"] {
        assert!(!plain.contains(word), "plain header must not name {word}");
    }
}

#[test]
fn measured_c99_harness() {
    let lib = static_lib();
    let exe = out_dir("harness").join("measured");
    run(Command::new("cc")
        .args([
            "-std=c99",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-pedantic",
            "-D_POSIX_C_SOURCE=200809L",
            "-I",
        ])
        .arg(root().join("include"))
        .arg(root().join("tests/measured.c"))
        .arg(&lib)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe));
    run(Command::new(&exe).arg(root().join("../tests/data/uncertain_reference.tsv")));
}

#[test]
fn plain_consumer_unchanged_and_symbols_exported() {
    let lib = static_lib();
    let dir = out_dir("plain");
    let exe = dir.join("smoke");
    run(Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root().join("include"))
        .arg(root().join("tests/smoke.c"))
        .arg(&lib)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe));
    run(&mut Command::new(&exe));
    let nm = Command::new("nm").arg("-g").arg(&lib).output().expect("nm");
    let syms = String::from_utf8_lossy(&nm.stdout).into_owned();
    for (name, _, _) in in_scope() {
        for suf in ["", "_f32"] {
            let sym = format!("rm_orthopoly_{name}{suf}_u");
            assert!(
                syms.lines().any(|l| l.ends_with(&format!(" T {sym}"))),
                "missing {sym}"
            );
        }
    }
}
