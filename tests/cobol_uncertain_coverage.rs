//! Coverage check: each C function with a `_u` or `_propagate` form has a -U entry in `cobol/`.
//! The list is computed on each run from `capi/include/` and `cobol/`; nothing is stored.
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Functions that cannot have a COBOL form: (stem, reason). "Not written yet" is not a reason.
const EXCEPTIONS: &[(&str, &str)] = &[];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .filter(|w| w.starts_with("rm_orthopoly_"))
}

/// Stems (the f64 name without the prefix and without `_propagate`, `_u`, `_f32`) of the functions
/// that have a `_u` or `_propagate` form. A `_u` name counts only when its stem is a plain function
/// declared in `plain` (this keeps `chebyshev_u` and `gauss_chebyshev_u` out).
fn uncertain_stems(headers: &[&str], plain: &str) -> BTreeSet<String> {
    let plain_names: BTreeSet<&str> = words(plain).collect();
    let mut out = BTreeSet::new();
    for h in headers {
        for w in words(h) {
            let w = &w["rm_orthopoly_".len()..];
            if let Some(s) = w
                .strip_suffix("_propagate_f32")
                .or(w.strip_suffix("_propagate"))
            {
                out.insert(s.to_string());
            } else if let Some(s) = w
                .strip_suffix("_u")
                .map(|s| s.strip_suffix("_f32").unwrap_or(s))
            {
                if plain_names.contains(format!("rm_orthopoly_{s}").as_str()) {
                    out.insert(s.to_string());
                }
            }
        }
    }
    out
}

/// Stems with no `"rm_orthopoly_<stem>_propagate"` entry in the COBOL text, in alphabetical order
/// (`BTreeSet` order), minus the listed exceptions.
fn missing(stems: &BTreeSet<String>, cobol: &str, exceptions: &[(&str, &str)]) -> Vec<String> {
    stems
        .iter()
        .filter(|s| !exceptions.iter().any(|(e, _)| e == s))
        .filter(|s| !cobol.contains(&format!("\"rm_orthopoly_{s}_propagate\"")))
        .cloned()
        .collect()
}

/// Names of exceptions whose reason is empty or "Not written yet".
fn bad_exceptions(exceptions: &[(&str, &str)]) -> Vec<String> {
    exceptions
        .iter()
        .filter(|(_, r)| {
            let r = r.trim().trim_end_matches('.').to_lowercase();
            r.is_empty() || r == "not written yet"
        })
        .map(|(s, _)| s.to_string())
        .collect()
}

const PLAIN: &str = "int32_t rm_orthopoly_foo_a(size_t n); int32_t rm_orthopoly_foo_b(size_t n);\n\
                     int32_t rm_orthopoly_chebyshev_u(size_t n);";
const SAMPLE_H: &str = "int32_t rm_orthopoly_foo_a_propagate(size_t n);\n\
                        int32_t rm_orthopoly_foo_a_propagate_f32(size_t n);\n\
                        int32_t rm_orthopoly_foo_b_u(rm_measured x);\n\
                        int32_t rm_orthopoly_foo_b_f32_u(rm_measured_f32 x);";

#[test]
fn a_missing_form_is_named() {
    // Given a sample header with _propagate and COBOL text without its entry, then it is named.
    let stems = uncertain_stems(&[SAMPLE_H], PLAIN);
    let cobol = "78 X VALUE \"rm_orthopoly_foo_a_propagate\".";
    assert_eq!(missing(&stems, cobol, &[]), vec!["foo_b".to_string()]);
    let full = format!("{cobol} \"rm_orthopoly_foo_b_propagate\"");
    assert_eq!(missing(&stems, &full, &[]), Vec::<String>::new());
}

#[test]
fn the_f32_form_counts_with_its_f64_form() {
    // Given the f64 and _f32 forms of one function, then the function is in the list one time.
    let stems = uncertain_stems(&[SAMPLE_H], PLAIN);
    assert_eq!(stems.iter().filter(|s| *s == "foo_a").count(), 1);
    assert_eq!(stems.iter().filter(|s| *s == "foo_b").count(), 1);
    assert_eq!(stems.len(), 2);
}

#[test]
fn plain_names_ending_in_u_are_not_uncertain_forms() {
    // chebyshev_u is a plain function, not a _u form of "chebyshev".
    let stems = uncertain_stems(&["int32_t rm_orthopoly_chebyshev_u(size_t n);"], PLAIN);
    assert!(stems.is_empty());
}

#[test]
fn an_exception_needs_a_real_reason() {
    // Given an exception with an empty reason or "Not written yet", then it is named.
    let bad = bad_exceptions(&[
        ("a", ""),
        ("b", "Not written yet"),
        ("c", "returns an array"),
    ]);
    assert_eq!(bad, vec!["a".to_string(), "b".to_string()]);
    assert_eq!(bad_exceptions(EXCEPTIONS), Vec::<String>::new());
}

#[test]
fn exceptions_are_skipped() {
    let stems = uncertain_stems(&[SAMPLE_H], PLAIN);
    let got = missing(&stems, "", &[("foo_a", "no COBOL form: reason")]);
    assert_eq!(got, vec!["foo_b".to_string()]);
}

#[test]
fn real_tree_has_no_missing_form() {
    // Given the real capi/include/ and cobol/, then the sorted missing list is empty.
    let inc = root().join("capi/include");
    let read = |n: &str| fs::read_to_string(inc.join(n)).unwrap();
    let plain = read("ricemath_orthopoly.h");
    let unc = read("ricemath_orthopoly_uncertain.h");
    let meas = read("ricemath_orthopoly_measured.h");
    let stems = uncertain_stems(&[&unc, &meas], &plain);
    assert!(stems.len() >= 18, "{stems:?}");
    let cobol = fs::read_to_string(root().join("cobol/copy/rm-uncertain.cpy")).unwrap();
    let list = missing(&stems, &cobol, EXCEPTIONS);
    assert!(list.is_empty(), "missing from cobol/: {list:?}");
}

#[test]
fn a_removed_form_in_a_temporary_copy_fails_the_check() {
    // Given a temporary copy of cobol/ with one -U entry removed, then the check names that function.
    let inc = root().join("capi/include");
    let read = |n: &str| fs::read_to_string(inc.join(n)).unwrap();
    let plain = read("ricemath_orthopoly.h");
    let stems = uncertain_stems(
        &[
            &read("ricemath_orthopoly_uncertain.h"),
            &read("ricemath_orthopoly_measured.h"),
        ],
        &plain,
    );
    let tmp = std::env::temp_dir().join(format!("rm-cobol-copy-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(tmp.join("copy")).unwrap();
    let src = root().join("cobol/copy/rm-uncertain.cpy");
    let dst = tmp.join("copy/rm-uncertain.cpy");
    fs::copy(&src, &dst).unwrap();
    let removed = "chebyshev_t";
    assert!(stems.contains(removed));
    let text = fs::read_to_string(&dst).unwrap().replace(
        &format!("\"rm_orthopoly_{removed}_propagate\""),
        "\"removed\"",
    );
    fs::write(&dst, &text).unwrap();
    let list = missing(&stems, &fs::read_to_string(&dst).unwrap(), EXCEPTIONS);
    let _ = fs::remove_dir_all(&tmp);
    assert_eq!(list, vec![removed.to_string()]);
    // The real directory is unchanged.
    let untouched = fs::read_to_string(&src).unwrap();
    assert_eq!(
        missing(&stems, &untouched, EXCEPTIONS),
        Vec::<String>::new()
    );
}
