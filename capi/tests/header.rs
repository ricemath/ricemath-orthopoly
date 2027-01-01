//! Contract between the public C header and the Rust exports.
use ricemath_orthopoly_capi as capi;
use std::collections::BTreeSet;

#[test]
fn header_matches_rust_exports() {
    let header = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/include/ricemath_orthopoly.h"
    ))
    .expect("C99 header must exist");
    for required in [
        "#ifndef RICEMATH_ORTHOPOLY_H",
        "#define RICEMATH_ORTHOPOLY_H",
        "#include <stddef.h>",
        "#include <stdint.h>",
        "#ifdef __cplusplus",
        r#"extern "C" {"#,
        "#endif",
        "char name[20]",
        "char reason[64]",
    ] {
        assert!(header.contains(required), "missing {required}");
    }
    assert_eq!(size_of::<capi::RmOrthopolyError>(), 104);
    macro_rules! constants {
        ($($name:ident),* $(,)?) => { [$( (stringify!($name), capi::$name) ),*] };
    }
    let constants = constants![
        RM_ORTHOPOLY_OK,
        RM_ORTHOPOLY_INVALID_INPUT,
        RM_ORTHOPOLY_ORDER_TOO_LARGE,
        RM_ORTHOPOLY_LENGTH_MISMATCH,
        RM_ORTHOPOLY_EMPTY_SLICE,
        RM_ORTHOPOLY_NO_CONVERGENCE,
        RM_ORTHOPOLY_NULL_POINTER,
        RM_ORTHOPOLY_PANIC,
        RM_ORTHOPOLY_UNKNOWN_ERROR,
        RM_ORTHOPOLY_UNKNOWN_FAMILY,
        RM_ORTHOPOLY_FAMILY_LEGENDRE,
        RM_ORTHOPOLY_FAMILY_CHEBYSHEV_T,
        RM_ORTHOPOLY_FAMILY_CHEBYSHEV_U,
        RM_ORTHOPOLY_FAMILY_HERMITE_H,
        RM_ORTHOPOLY_FAMILY_HERMITE_HE,
        RM_ORTHOPOLY_FAMILY_LAGUERRE,
        RM_ORTHOPOLY_FAMILY_GEGENBAUER,
        RM_ORTHOPOLY_FAMILY_JACOBI,
    ];
    for (name, value) in constants {
        let definitions: Vec<_> = header
            .lines()
            .filter_map(|line| {
                let mut words = line.split_whitespace();
                (words.next() == Some("#define") && words.next() == Some(name))
                    .then(|| words.collect::<Vec<_>>())
            })
            .collect();
        assert_eq!(definitions, vec![vec![value.to_string()]], "{name}");
    }
}

fn expected_exports() -> BTreeSet<&'static str> {
    let mut expected = BTreeSet::new();
    macro_rules! exports {
        ($($name:ident),* $(,)?) => { $(
            let _ = capi::$name as *const () as usize;
            expected.insert(stringify!($name));
        )* };
    }
    macro_rules! paired_exports {
        ($($name:ident => $single:ident;)*) => { exports![$($name, $single,)*]; };
    }
    paired_exports! {
        rm_orthopoly_legendre_p => rm_orthopoly_legendre_p_f32;
        rm_orthopoly_legendre_p_with_derivative => rm_orthopoly_legendre_p_with_derivative_f32;
        rm_orthopoly_legendre_p_all => rm_orthopoly_legendre_p_all_f32;
        rm_orthopoly_chebyshev_t => rm_orthopoly_chebyshev_t_f32;
        rm_orthopoly_chebyshev_t_with_derivative => rm_orthopoly_chebyshev_t_with_derivative_f32;
        rm_orthopoly_chebyshev_t_all => rm_orthopoly_chebyshev_t_all_f32;
        rm_orthopoly_chebyshev_u => rm_orthopoly_chebyshev_u_f32;
        rm_orthopoly_chebyshev_u_with_derivative => rm_orthopoly_chebyshev_u_with_derivative_f32;
        rm_orthopoly_chebyshev_u_all => rm_orthopoly_chebyshev_u_all_f32;
        rm_orthopoly_hermite_h => rm_orthopoly_hermite_h_f32;
        rm_orthopoly_hermite_h_with_derivative => rm_orthopoly_hermite_h_with_derivative_f32;
        rm_orthopoly_hermite_h_all => rm_orthopoly_hermite_h_all_f32;
        rm_orthopoly_hermite_he => rm_orthopoly_hermite_he_f32;
        rm_orthopoly_hermite_he_with_derivative => rm_orthopoly_hermite_he_with_derivative_f32;
        rm_orthopoly_hermite_he_all => rm_orthopoly_hermite_he_all_f32;
        rm_orthopoly_laguerre_l => rm_orthopoly_laguerre_l_f32;
        rm_orthopoly_laguerre_l_with_derivative => rm_orthopoly_laguerre_l_with_derivative_f32;
        rm_orthopoly_laguerre_l_all => rm_orthopoly_laguerre_l_all_f32;
        rm_orthopoly_gen_laguerre_l => rm_orthopoly_gen_laguerre_l_f32;
        rm_orthopoly_gen_laguerre_l_with_derivative => rm_orthopoly_gen_laguerre_l_with_derivative_f32;
        rm_orthopoly_gen_laguerre_l_all => rm_orthopoly_gen_laguerre_l_all_f32;
        rm_orthopoly_gegenbauer_c => rm_orthopoly_gegenbauer_c_f32;
        rm_orthopoly_gegenbauer_c_with_derivative => rm_orthopoly_gegenbauer_c_with_derivative_f32;
        rm_orthopoly_gegenbauer_c_all => rm_orthopoly_gegenbauer_c_all_f32;
        rm_orthopoly_jacobi_p => rm_orthopoly_jacobi_p_f32;
        rm_orthopoly_jacobi_p_with_derivative => rm_orthopoly_jacobi_p_with_derivative_f32;
        rm_orthopoly_jacobi_p_all => rm_orthopoly_jacobi_p_all_f32;
        rm_orthopoly_family_check => rm_orthopoly_family_check_f32;
        rm_orthopoly_family_support => rm_orthopoly_family_support_f32;
        rm_orthopoly_family_is_symmetric => rm_orthopoly_family_is_symmetric_f32;
        rm_orthopoly_recurrence_coefficients => rm_orthopoly_recurrence_coefficients_f32;
        rm_orthopoly_recurrence_table => rm_orthopoly_recurrence_table_f32;
        rm_orthopoly_chebyshev_series => rm_orthopoly_chebyshev_series_f32;
        rm_orthopoly_legendre_series => rm_orthopoly_legendre_series_f32;
        rm_orthopoly_gauss_legendre => rm_orthopoly_gauss_legendre_f32;
        rm_orthopoly_gauss_chebyshev_t => rm_orthopoly_gauss_chebyshev_t_f32;
        rm_orthopoly_gauss_chebyshev_u => rm_orthopoly_gauss_chebyshev_u_f32;
        rm_orthopoly_gauss_lobatto_legendre => rm_orthopoly_gauss_lobatto_legendre_f32;
        rm_orthopoly_gauss_radau_legendre => rm_orthopoly_gauss_radau_legendre_f32;
        rm_orthopoly_gauss_hermite => rm_orthopoly_gauss_hermite_f32;
        rm_orthopoly_gauss_hermite_e => rm_orthopoly_gauss_hermite_e_f32;
        rm_orthopoly_gauss_laguerre => rm_orthopoly_gauss_laguerre_f32;
        rm_orthopoly_gauss_gen_laguerre => rm_orthopoly_gauss_gen_laguerre_f32;
        rm_orthopoly_gauss_gegenbauer => rm_orthopoly_gauss_gegenbauer_f32;
        rm_orthopoly_gauss_jacobi => rm_orthopoly_gauss_jacobi_f32;
        rm_orthopoly_gauss_from_recurrence => rm_orthopoly_gauss_from_recurrence_f32;
        rm_orthopoly_stieltjes => rm_orthopoly_stieltjes_f32;
        rm_orthopoly_lanczos => rm_orthopoly_lanczos_f32;
    }
    exports![
        rm_orthopoly_status_name,
        rm_orthopoly_version,
        rm_orthopoly_max_order
    ];
    assert_eq!(expected.len(), 99);
    expected
}

#[test]
fn header_declares_all_exports() {
    let header = include_str!("../include/ricemath_orthopoly.h");
    let mut expected = expected_exports();
    // The orthopoly special-function exports live in capi/src/special.rs; every name there is exported.
    let sources = [
        include_str!("../src/special.rs"),
        include_str!("../src/number_forms_generated.rs"),
    ];
    for word in sources
        .iter()
        .flat_map(|source| source.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')))
    {
        if word.starts_with("rm_orthopoly_") {
            expected.insert(word);
        }
    }
    let mut declared = BTreeSet::new();
    for line in header.lines() {
        if let Some((prefix, _)) = line.split_once('(') {
            if let Some(start) = prefix.find("rm_orthopoly_") {
                let name = prefix[start..].trim();
                assert!(declared.insert(name), "duplicate declaration: {name}");
            }
        }
    }
    for name in &expected {
        assert!(declared.contains(name), "missing declaration: {name}");
    }
    assert_eq!(
        declared, expected,
        "header must declare only the Rust exports"
    );
}
