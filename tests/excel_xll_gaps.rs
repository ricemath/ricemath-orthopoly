//! Regression checks for the assigned Excel XLL language gaps.
use std::{fs, path::Path, process::Command};

const FUNCTIONS: &str = "assoc_legendre_p assoc_legendre_p_all assoc_legendre_p_orthonormal assoc_legendre_p_orthonormal_all assoc_legendre_p_orthonormal_with_dtheta assoc_legendre_p_schmidt assoc_legendre_p_schmidt_all assoc_legendre_p_schmidt_with_dtheta assoc_legendre_p_with_dtheta complex_spherical_harmonic family_check family_is_symmetric family_support max_order real_spherical_harmonic version zernike zernike_fit zernike_fit_work_len zernike_nm_to_noll zernike_nm_to_osa zernike_noll_to_nm zernike_osa_to_nm zernike_radial zernike_radial_with_derivative zernike_rms zernike_rms_total zernike_wavefront zernike_wavefront_with_gradient zernike_with_gradient";

#[test]
fn assigned_functions_are_registered_documented_and_removed_from_gaps() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let registrations = fs::read_to_string(root.join("excel-xll/src/udf_list.h")).unwrap();
    let docs = fs::read_to_string(root.join("excel-xll/README.md")).unwrap_or_default();
    let gaps = fs::read_to_string(root.join("tools/language_gaps/excel-xll.txt")).unwrap();
    for name in FUNCTIONS.split_whitespace() {
        assert!(registrations.contains(&format!("UDF({name},")), "unregistered: {name}");
        assert!(docs.contains(&format!("`ORTHOPOLY.{}`", name.to_uppercase())), "undocumented: {name}");
        assert!(!gaps.lines().any(|line| line == name), "still absent: {name}");
    }
    let baseline = Command::new("git")
        .args(["show", "e028e1170fbe64f826f63a530745d389d94a0b79:tools/language_gaps/excel-xll.txt"])
        .current_dir(root).output().unwrap();
    assert!(baseline.status.success());
    let before = String::from_utf8(baseline.stdout).unwrap();
    let names = |text: &str| text.lines().filter(|line| !line.starts_with(#)).map(str::to_owned).collect::<std::collections::BTreeSet<_>>();
    let before = names(&before);
    let after = names(&gaps);
    assert!(after.is_subset(&before));
    assert_eq!(before.len() - after.len(), 30);
}
