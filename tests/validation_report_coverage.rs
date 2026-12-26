//! The validation report must account for each documented function: it has an entry in
//! `docs/validation-report.json`, or the function is in `NOT_IN_REPORT` with a reason.

use std::{fs, path::PathBuf};

/// Documented functions that have no reference rows in the report, each with the reason.
/// A name in this list must not be in the report.
const NOT_IN_REPORT: &[(&str, &str)] = &[
    (
        "Family::check",
        "method of Family, checked by unit tests; no reference rows",
    ),
    (
        "Family::support",
        "method of Family, checked by unit tests; no reference rows",
    ),
    (
        "Family::is_symmetric",
        "method of Family, checked by unit tests; no reference rows",
    ),
    (
        "chebyshev_t_u",
        "uncertainty form; not in this report, so its page shows no counts",
    ),
    (
        "chebyshev_t_propagate",
        "uncertainty form; not in this report, so its page shows no counts",
    ),
    (
        "chebyshev_t_with_derivative_u",
        "uncertainty form; not in this report, so its page shows no counts",
    ),
    (
        "chebyshev_t_with_derivative_propagate",
        "uncertainty form; not in this report, so its page shows no counts",
    ),
    (
        "chebyshev_u_with_derivative_u",
        "uncertainty form; not in this report, so its page shows no counts",
    ),
    (
        "chebyshev_u_with_derivative_propagate",
        "uncertainty form; not in this report, so its page shows no counts",
    ),
    (
        "gegenbauer_c_u",
        "uncertainty form; not in this report, so its page shows no counts",
    ),
    (
        "gegenbauer_c_propagate",
        "uncertainty form; not in this report, so its page shows no counts",
    ),
    (
        "gegenbauer_c_with_derivative_u",
        "uncertainty form; not in this report, so its page shows no counts",
    ),
    (
        "gegenbauer_c_with_derivative_propagate",
        "uncertainty form; not in this report, so its page shows no counts",
    ),
    (
        "hermite_h_u",
        "uncertainty form; not in this report, so its page shows no counts",
    ),
    (
        "hermite_h_propagate",
        "uncertainty form; not in this report, so its page shows no counts",
    ),
    (
        "hermite_h_with_derivative_u",
        "uncertainty form; not in this report, so its page shows no counts",
    ),
    (
        "hermite_h_with_derivative_propagate",
        "uncertainty form; not in this report, so its page shows no counts",
    ),
    (
        "hermite_he_u",
        "uncertainty form; not in this report, so its page shows no counts",
    ),
    (
        "hermite_he_propagate",
        "uncertainty form; not in this report, so its page shows no counts",
    ),
    (
        "hermite_he_with_derivative_u",
        "uncertainty form; not in this report, so its page shows no counts",
    ),
    (
        "hermite_he_with_derivative_propagate",
        "uncertainty form; not in this report, so its page shows no counts",
    ),
    (
        "jacobi_p_u",
        "uncertainty form; not in this report, so its page shows no counts",
    ),
    (
        "jacobi_p_propagate",
        "uncertainty form; not in this report, so its page shows no counts",
    ),
    (
        "recurrence_coefficients_u",
        "uncertainty form; not in this report, so its page shows no counts",
    ),
    (
        "recurrence_coefficients_propagate",
        "uncertainty form; not in this report, so its page shows no counts",
    ),
    (
        "jacobi_p_with_derivative_u",
        "uncertainty form; not in this report, so its page shows no counts",
    ),
    (
        "jacobi_p_with_derivative_propagate",
        "uncertainty form; not in this report, so its page shows no counts",
    ),
    (
        "laguerre_l_u",
        "uncertainty form; not in this report, so its page shows no counts",
    ),
    (
        "laguerre_l_propagate",
        "uncertainty form; not in this report, so its page shows no counts",
    ),
    (
        "laguerre_l_with_derivative_u",
        "uncertainty form; not in this report, so its page shows no counts",
    ),
    (
        "laguerre_l_with_derivative_propagate",
        "uncertainty form; not in this report, so its page shows no counts",
    ),
    (
        "gen_laguerre_l_u",
        "uncertainty form; not in this report, so its page shows no counts",
    ),
    (
        "gen_laguerre_l_propagate",
        "uncertainty form; not in this report, so its page shows no counts",
    ),
    (
        "gen_laguerre_l_with_derivative_u",
        "uncertainty form; not in this report, so its page shows no counts",
    ),
    (
        "gen_laguerre_l_with_derivative_propagate",
        "uncertainty form; not in this report, so its page shows no counts",
    ),
    (
        "legendre_p_u",
        "uncertainty form; not in this report, so its page shows no counts",
    ),
    (
        "legendre_p_propagate",
        "uncertainty form; not in this report, so its page shows no counts",
    ),
    (
        "legendre_p_with_derivative_u",
        "uncertainty form; not in this report, so its page shows no counts",
    ),
    (
        "legendre_p_with_derivative_propagate",
        "uncertainty form; not in this report, so its page shows no counts",
    ),
    (
        "complex_spherical_harmonic",
        "checked by the addition theorem and relations to the real form; no reference rows",
    ),
    (
        "real_spherical_harmonic",
        "checked by relations to the complex form; no reference rows",
    ),
    (
        "osa_to_nm",
        "index map, checked by one-to-one and definition tests; no reference rows",
    ),
    (
        "nm_to_osa",
        "index map, checked by one-to-one and definition tests; no reference rows",
    ),
    (
        "noll_to_nm",
        "index map, checked by one-to-one and definition tests; no reference rows",
    ),
    (
        "nm_to_noll",
        "index map, checked by one-to-one and definition tests; no reference rows",
    ),
    (
        "zernike_wavefront",
        "checked by a sum of terms and finite differences; no reference rows",
    ),
    (
        "zernike_wavefront_with_gradient",
        "checked by finite differences and a sum of terms; no reference rows",
    ),
    (
        "zernike_fit_work_len",
        "helper that gives a work length; no reference rows",
    ),
    (
        "zernike_fit",
        "checked by known coefficients and error cases; no reference rows",
    ),
    ("zernike_rms", "checked by quadrature; no reference rows"),
];

fn read(path: &str) -> String {
    fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(path))
        .unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// Names of the sections of the functions page (headings of level 3 and 4 with one word).
fn documented() -> Vec<String> {
    read("docs/pages/functions.md")
        .lines()
        .filter_map(|l| {
            let rest = l.strip_prefix("### ").or_else(|| l.strip_prefix("#### "))?;
            let name = rest.trim();
            (!name.is_empty() && !name.contains(' ')).then(|| name.to_string())
        })
        .collect()
}

fn reported() -> Vec<String> {
    let text = read("docs/validation-report.json");
    let mut names = Vec::new();
    for part in text.split("\"routine\":\"").skip(1) {
        if let Some((name, _)) = part.split_once('"') {
            names.push(name.to_string());
        }
    }
    names
}

#[test]
fn each_documented_function_is_in_the_report_or_in_the_list() {
    let (docs, report) = (documented(), reported());
    assert!(docs.len() > 100, "functions page not read: {}", docs.len());
    for name in &docs {
        let listed = NOT_IN_REPORT.iter().any(|(n, _)| n == name);
        assert!(
            listed || report.contains(name),
            "{name}: documented, but neither in the report nor in NOT_IN_REPORT"
        );
    }
}

#[test]
fn a_listed_function_is_not_in_the_report_and_has_a_reason() {
    let (docs, report) = (documented(), reported());
    for (name, reason) in NOT_IN_REPORT {
        assert!(!reason.trim().is_empty(), "{name}: no reason");
        assert!(
            !report.iter().any(|r| r == name),
            "{name}: in the report and in NOT_IN_REPORT"
        );
        assert!(
            docs.iter().any(|d| d == name),
            "{name}: listed, but not documented"
        );
    }
}

#[test]
fn each_documented_function_with_a_report_entry_has_both_number_types() {
    let report = reported();
    for name in documented().iter().filter(|n| report.contains(n)) {
        let count = report.iter().filter(|r| *r == name).count();
        let want = if name == "zernike_rms_total" { 1 } else { 2 };
        assert_eq!(count, want, "{name}: entries in the report");
    }
}
