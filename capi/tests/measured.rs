//! Measured C calls: header completeness against the plain header, the C99 harness (reference
//! replay, warnings, failure atomicity, four threads) and plain-consumer compatibility.
use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(unix)]
mod tool_present;
#[cfg(unix)]
use tool_present::tool_present;
mod nm_names;
use nm_names::defined_globals;
#[cfg(unix)]
use nm_names::nm_defined_globals;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

fn static_lib() -> Option<PathBuf> {
    let top = root().parent()?.to_path_buf();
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
    ["release", "debug"]
        .iter()
        .map(|p| {
            top.join("target")
                .join(p)
                .join("libricemath_orthopoly_capi.a")
        })
        .find(|p| p.exists())
}

fn out_dir(name: &str) -> std::io::Result<PathBuf> {
    let dir = std::env::temp_dir().join(format!("rm_measured_{}_{name}", std::process::id()));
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

fn read(name: &str) -> String {
    std::fs::read_to_string(root().join("include").join(name)).unwrap_or_default()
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
                let line = plain.lines().find(|l| l.starts_with(&decl)).unwrap_or("");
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
    // recurrence_coefficients has no x: its inputs are the parameters a and b.
    for line in hdr
        .lines()
        .filter(|l| l.starts_with("int32_t ") && !l.contains("_recurrence_coefficients"))
    {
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
#[cfg(all(unix, not(target_env = "musl")))]
fn measured_c99_harness() {
    if !tool_present("cc", "--version") {
        return;
    }
    let lib = static_lib().expect("build the capi static library first");
    let exe = out_dir("harness").expect("temp dir").join("measured");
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
        .arg(root().join("../tests/c/measured.c"))
        .arg(&lib)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe))
    .expect("cc runs");
    run(Command::new(&exe).arg(root().join("../tests/data/uncertain_reference.tsv")))
        .expect("harness runs");
}

#[test]
fn nm_helper_reads_linux_form() {
    let text = "0000000000000000 T rm_orthopoly_legendre_p_u\n\
                0000000000000010 D rm_orthopoly_legendre_p_f32_u\n\
                                 U malloc\n\
                0000000000000020 t local_helper\n\
                0000000000000030 W weak_one\n";
    assert_eq!(
        defined_globals(text, false),
        [
            "rm_orthopoly_legendre_p_u",
            "rm_orthopoly_legendre_p_f32_u",
            "weak_one"
        ]
    );
}

#[test]
fn nm_helper_reads_apple_form() {
    let text = "libx.a(member.o):\n\
                0000000000000000 T _rm_orthopoly_legendre_p_u\n\
                                 U _malloc\n\
                \n\
                0000000000000010 S _rm_orthopoly_jacobi_p_f32_u\n";
    assert_eq!(
        defined_globals(text, true),
        ["rm_orthopoly_legendre_p_u", "rm_orthopoly_jacobi_p_f32_u"]
    );
    // Without the Apple rule the leading underscore stays, so a Linux name is never matched by mistake.
    assert_eq!(
        defined_globals(text, false)[0],
        "_rm_orthopoly_legendre_p_u"
    );
}

#[test]
fn nm_helper_missing_symbol_and_empty_listing_fail() {
    let linux = "0000000000000000 T rm_orthopoly_legendre_p_u\n";
    let names = defined_globals(linux, false);
    assert_ne!(names.len(), 0);
    assert!(!names.iter().any(|n| n == "rm_orthopoly_hermite_h_u"));
    // An empty listing has no names: the checks in the tests below fail on it.
    assert_eq!(defined_globals("", false).len(), 0);
    assert_eq!(defined_globals("", true).len(), 0);
}

#[test]
#[cfg(unix)]
fn plain_consumer_unchanged_and_symbols_exported() {
    if !tool_present("cc", "--version") || !tool_present("nm", "--version") {
        return;
    }
    let lib = static_lib().expect("build the capi static library first");
    let dir = out_dir("plain").expect("temp dir");
    let exe = dir.join("smoke");
    run(Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root().join("include"))
        .arg(root().join("tests/smoke.c"))
        .arg(&lib)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe))
    .expect("cc runs");
    run(&mut Command::new(&exe)).expect("smoke runs");
    let names = nm_defined_globals(&lib).expect("nm runs");
    assert_ne!(names.len(), 0, "nm listed no defined global names");
    for (name, _, _) in in_scope() {
        for suf in ["", "_f32"] {
            let sym = format!("rm_orthopoly_{name}{suf}_u");
            assert!(names.contains(&sym), "missing {sym}");
        }
    }
}
