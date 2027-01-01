//! Checks the uncertainty dispositions of the thirteen functions in this task.
#![cfg(test)]

use std::path::Path;

const FUNCTIONS: [(&str, &str); 13] = [
    ("assoc_legendre", "assoc_legendre_p_all"),
    ("assoc_legendre", "assoc_legendre_p_orthonormal_all"),
    ("assoc_legendre", "assoc_legendre_p_schmidt_all"),
    ("chebyshev", "chebyshev_t_all"),
    ("chebyshev", "chebyshev_u_all"),
    ("discrete", "lanczos"),
    ("discrete", "stieltjes"),
    ("gauss_classical", "gauss_gegenbauer"),
    ("gauss_classical", "gauss_gen_laguerre"),
    ("gauss_classical", "gauss_jacobi"),
    ("gegenbauer", "gegenbauer_c_all"),
    ("golub_welsch", "gauss_from_recurrence"),
    ("hermite", "hermite_h_all"),
];

fn disposition<'a>(table: &'a str, name: &str) -> &'a str {
    let mut lines = table.lines();
    let header = lines.next().unwrap();
    let reason = header
        .split('\t')
        .position(|column| column == "reason")
        .unwrap();
    let mut rows = lines.filter(|line| line.split('\t').next() == Some(name));
    let row = rows.next().unwrap_or_else(|| panic!("{name}: missing row"));
    assert!(rows.next().is_none(), "{name}: duplicate row");
    let reason = row.split('\t').nth(reason).unwrap();
    assert!(
        !reason.contains("to do"),
        "{name}: unresolved reason: {reason}"
    );
    reason
}

#[test]
fn named_functions_have_resolved_uncertainty_marks() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let directory = root.join("docs/number-forms");
    if !directory.is_dir() {
        eprintln!("number-form lists are absent in the unpacked package; skipping marks");
        return;
    }
    for (module, name) in FUNCTIONS {
        let table = std::fs::read_to_string(directory.join(format!("{module}.tsv"))).unwrap();
        let reason = disposition(&table, name);
        assert!(
            reason.contains("uncertain: "),
            "{module}::{name}: missing disposition"
        );
    }
}

#[test]
fn only_the_named_rows_reason_is_checked() {
    let table = "function\texample\treason\nother\t\tuncertain: to do\ntarget\tto do\tuncertain: bulk form\n";
    assert_eq!(disposition(table, "target"), "uncertain: bulk form");
}

#[test]
#[should_panic(expected = "target: missing row")]
fn a_missing_function_is_rejected() {
    disposition("function\treason\nother\tuncertain: bulk form\n", "target");
}

#[test]
#[should_panic(expected = "target: unresolved reason")]
fn an_open_uncertainty_mark_is_rejected() {
    disposition("function\treason\ntarget\tuncertain: to do\n", "target");
}

#[test]
#[should_panic(expected = "target: duplicate row")]
fn a_duplicate_function_is_rejected() {
    disposition(
        "function\treason\ntarget\tresolved\ntarget\tresolved\n",
        "target",
    );
}
