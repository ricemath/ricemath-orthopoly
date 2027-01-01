//! Checks the uncertainty dispositions of the thirteen functions in this task.
#![cfg(test)]

use std::path::Path;

const FUNCTIONS: [(&str, &str); 13] = [
    ("hermite", "hermite_he_all"),
    ("jacobi", "jacobi_p_all"),
    ("laguerre", "gen_laguerre_l_all"),
    ("laguerre", "laguerre_l_all"),
    ("legendre", "legendre_p_all"),
    ("recurrence", "recurrence_table"),
    ("series", "chebyshev_series"),
    ("series", "legendre_series"),
    ("zernike", "zernike_fit"),
    ("zernike", "zernike_rms"),
    ("zernike", "zernike_rms_total"),
    ("zernike", "zernike_wavefront_with_gradient"),
    ("zernike", "zernike_with_gradient"),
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
            reason.contains("uncertain: ")
                || table.lines().any(|line| {
                    let cols: Vec<_> = line.split('\t').collect();
                    cols.first() == Some(&name) && cols.get(3) == Some(&"yes")
                }),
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
