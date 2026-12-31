//! Number forms retain native precision and accept exact integer and ratio inputs.

use ricemath_orthopoly::{chebyshev_t_ratio, hermite_h_ratio, legendre_p, legendre_p_ratio};

#[test]
fn exact_inputs_match_plain_function_bits() {
    // Given exact inputs, when converted by a ratio form, then the plain result has identical bits.
    for n in [0, 1, 2, 7, 20] {
        for (num, den) in [(-1_i32, 1_i32), (-1, 2), (0, 1), (1, 3), (1, 2), (1, 1)] {
            let ratio = legendre_p_ratio(n, (i64::from(num), i64::from(den))).unwrap();
            let plain = legendre_p(n, f64::from(num) / f64::from(den)).unwrap();
            assert_eq!(ratio.to_bits(), plain.to_bits());
        }
    }
    assert_eq!(
        hermite_h_ratio(2, 1_i32),
        ricemath_orthopoly::hermite_h(2, 1.0)
    );
    assert_eq!(
        chebyshev_t_ratio(3, 1_i64),
        ricemath_orthopoly::chebyshev_t(3, 1.0)
    );
}

#[test]
fn invalid_exact_inputs_are_refused() {
    // Given invalid exact numbers, when a form runs, then it returns an error before evaluation.
    assert!(legendre_p_ratio(2, (1, 0)).is_err());
    assert!(legendre_p_ratio(2, 9_007_199_254_740_993_i64).is_err());
    assert!(legendre_p_ratio(2, i64::MAX).is_err());
    assert!(legendre_p_ratio(2, i64::MIN).is_ok());
}

#[test]
fn native_f32_form_remains_available() {
    // Given the native generic f32 form, when called after generation, then its type and value remain f32.
    let value: f32 = legendre_p(2, 0.5_f32).unwrap();
    assert_eq!(value.to_bits(), (-0.125_f32).to_bits());
}

#[test]
fn lists_are_complete() {
    // Given the assigned module lists, when read, then no unresolved cell or unexplained absence remains.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let folder = root.join("docs/number-forms");
    if !folder.is_dir() {
        eprintln!("number forms inventory skipped: docs/number-forms/ absent from package");
        return;
    }
    for module in "assoc_legendre chebyshev discrete gauss_chebyshev gauss_classical gauss_legendre gauss_lobatto gegenbauer golub_welsch hermite jacobi laguerre legendre recurrence series zernike".split_whitespace() {
        assert!(folder.join(format!("{module}.tsv")).is_file(), "{module}");
    }
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "tsv") {
            continue;
        }
        for line in std::fs::read_to_string(path).unwrap().lines().skip(1) {
            if line.starts_with('#') {
                continue;
            }
            let cells: Vec<_> = line.split('\t').collect();
            assert_eq!(cells.len(), 9);
            assert!(!cells.contains(&"?"), "{}", cells[0]);
            if cells[1..6].contains(&"-") {
                assert!(!cells[8].is_empty(), "{}", cells[0]);
            }
        }
    }
}
