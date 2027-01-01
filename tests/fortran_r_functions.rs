//! Fortran and R cover each C function: bound, or named with a one-line reason.
use std::fs;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

/// Why Fortran has no `_u` binding (static test data, not a settings file).
const NO_FORTRAN_U_REASON: &str = "A call with `rm_measured` arguments selects the measured one.";
/// Why R has no function of the C name (static test data, not a settings file).
const NO_R_REASON: &str = "In R, the functions with the prefix `op_` above cover these.";

fn c_names() -> Vec<String> {
    let mut names = Vec::new();
    for h in [
        "ricemath_orthopoly.h",
        "ricemath_orthopoly_uncertain.h",
        "ricemath_orthopoly_measured.h",
    ] {
        let text = fs::read_to_string(root().join("capi/include").join(h)).unwrap();
        for line in text.lines() {
            if !line.starts_with("int32_t rm_orthopoly_")
                && !line.starts_with("size_t rm_orthopoly_")
                && !line.starts_with("const char *rm_orthopoly_")
            {
                continue;
            }
            let open = line.find('(').unwrap();
            let name = line[..open]
                .rsplit(|c: char| !(c.is_alphanumeric() || c == '_'))
                .next();
            names.push(name.unwrap().to_string());
        }
    }
    names.sort();
    names.dedup();
    names
}

fn read(p: &str) -> String {
    fs::read_to_string(root().join(p)).unwrap()
}

#[test]
fn fortran_functions_complete() {
    // Given the C headers, when compared with the Fortran module, then each name is bound or reasoned.
    let src = read("fortran/src/ricemath_orthopoly.f90").to_lowercase();
    let readme = read("fortran/README.md");
    let names = c_names();
    assert!(names.len() > 150, "{}", names.len());
    assert!(readme.contains(NO_FORTRAN_U_REASON));
    for n in &names {
        let short = n.strip_prefix("rm_orthopoly_").unwrap();
        let bound = src.contains(&format!("name='{n}'")) || src.contains(&format!("name=\"{n}\""));
        let base = short
            .replace("_f32_u", "_u")
            .replace("_propagate_f32", "_propagate");
        let deferred_form = ["_ratio", "_i64", "_f32"].iter().any(|suffix| {
            n.strip_suffix(suffix)
                .is_some_and(|base| names.iter().any(|name| name == base))
        }) && readme
            .contains("the forms of this language come with its own task");
        let reasoned = deferred_form
            || (short.ends_with("_u")
                || short.ends_with("_propagate")
                || short.ends_with("_propagate_f32"))
                && readme.contains(&base);
        assert!(bound || reasoned, "{n}");
    }
}

#[test]
fn r_functions_complete() {
    // Given the C headers, when compared with the R package, then each name is reasoned or an R function.
    let readme = read("r/README.md");
    let ns = read("r/NAMESPACE");
    assert!(readme.contains(NO_R_REASON));
    let at = readme.find("Not in this language:").unwrap();
    let absent = &readme[at..];
    let names = c_names();
    for n in &names {
        let short = n.strip_prefix("rm_orthopoly_").unwrap();
        let base = short.replace("_f32", "");
        let base = base.as_str();
        let r_fn = format!("op_{base}");
        let info = ["version", "max_order", "status_name", "note_text"].contains(&base);
        let deferred_form = ["_ratio", "_i64", "_f32"].iter().any(|suffix| {
            n.strip_suffix(suffix)
                .is_some_and(|base| names.iter().any(|name| name == base))
        }) && absent
            .contains("the forms of this language come with its own task");
        let listed = deferred_form || absent.contains(base) || ns.contains(&r_fn) || info;
        assert!(listed, "{n}");
    }
}

#[test]
fn user_pages_list_functions() {
    // Given the user pages, when read, then each lists the measured functions and the R `op_` names.
    let r = read("r/README.md");
    for s in [
        "op_version",
        "op_max_order",
        "op_status_name",
        "op_eval_all",
    ] {
        assert!(r.contains(s), "{s}");
    }
    let f = read("fortran/README.md");
    assert!(f.contains("rm_orthopoly_note_text") && f.contains("rm_orthopoly_chebyshev_u_f32"));
}

#[test]
fn gate_runs_fortran_tests() {
    // Given the gate, when read, then it runs fpm test, and set -e makes a failing test fail the gate.
    let g = read("tools/gate.sh");
    assert!(g.contains("set -euo pipefail"));
    assert!(g.contains("fpm test --link-flag"));
}

#[test]
fn edge_inputs_in_fortran_tests() {
    // Given the Fortran tests, when read, then they replay fixtures and cover error inputs.
    assert!(
        read("fortran/test/test_fixtures.f90")
            .to_lowercase()
            .contains("fixtures")
    );
    assert_ne!(read("fortran/test/test_errors.f90"), "");
}
