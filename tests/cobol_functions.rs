//! COBOL page covers each C function: listed with a COBOL name, or named with a one-line reason.
use std::fs;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

/// Reason for the C calls that COBOL cannot make (static test data, not a settings file).
const NO_COBOL_REASON: &str = "pass a structure by value";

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

fn page() -> String {
    fs::read_to_string(root().join("cobol/README.md")).unwrap()
}

#[test]
fn every_c_function_is_present_or_reasoned() {
    // Given the C headers, when compared with the COBOL page, then each name has a section or a reason.
    let text = page();
    let at = text
        .find("## Functions of the C library that this page does not list")
        .unwrap();
    let (listed, unlisted) = text.split_at(at);
    assert!(unlisted.contains(NO_COBOL_REASON));
    let names = c_names();
    assert!(names.len() > 150, "{}", names.len());
    for n in &names {
        let short = n.strip_prefix("rm_orthopoly_").unwrap();
        let has_name = listed.contains(&n);
        let base = short.replace("_f32_u", "_u");
        let deferred_form = ["_ratio", "_i64", "_f32"].iter().any(|suffix| {
            n.strip_suffix(suffix)
                .is_some_and(|base| names.iter().any(|name| name == base))
        }) && unlisted
            .contains("the forms of this language come with its own task");
        let reasoned = deferred_form
            || short.ends_with("_u") && unlisted.contains(&base)
            || unlisted.contains(&format!("{short}."));
        assert!(has_name || reasoned, "{n}");
    }
}

#[test]
fn new_functions_are_on_the_user_page() {
    // Given the page, when read, then it has a section for each function that was missing.
    let text = page();
    for s in ["### chebyshev_u_propagate", "### version", "### max_order"] {
        assert!(text.contains(s), "{s}");
    }
    assert!(text.contains("`rm_orthopoly_chebyshev_u_propagate_f32`"));
}

#[test]
fn cobol_test_covers_new_functions_and_edge() {
    // Given the COBOL test, when read, then it calls the new functions, one at order 0.
    let t = fs::read_to_string(root().join("cobol/tests/test_info.cob")).unwrap();
    for s in [
        "rm_orthopoly_max_order",
        "rm_orthopoly_version",
        "rm_orthopoly_chebyshev_u_propagate",
    ] {
        assert!(t.contains(s), "{s}");
    }
    assert!(t.contains("VALUE 0."));
}
