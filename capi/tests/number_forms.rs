//! Number-form coverage and conversion contracts at the C boundary.
use ricemath_orthopoly_capi as capi;

#[test]
fn ratio_declarations_exist() {
    let header = include_str!("../include/ricemath_orthopoly.h");
    assert!(header.contains("rm_orthopoly_legendre_p_ratio("));
    assert!(header.contains("rm_orthopoly_legendre_p_i64("));
}

#[test]
fn rounded_inputs_refuse_lost_integers_and_zero_denominators() {
    let mut out = 17.0;
    let mut detail = core::mem::MaybeUninit::uninit();
    // SAFETY: output and detail are valid, aligned, separate storage.
    let status = unsafe {
        capi::rm_orthopoly_legendre_p_i64(1, 9_007_199_254_740_993, &mut out, detail.as_mut_ptr())
    };
    assert_eq!(status, capi::RM_ORTHOPOLY_INVALID_INPUT);
    assert_eq!(out, 17.0);
    // SAFETY: every status initializes detail.
    assert_eq!(unsafe { detail.assume_init() }.status, status);
    for (num, den) in [
        (1, 0),
        (9_007_199_254_740_993, 1),
        (-9_007_199_254_740_993, 1),
        (18_014_398_509_481_986, 2),
    ] {
        // SAFETY: output is valid scalar storage; null detail is permitted.
        let status = unsafe {
            capi::rm_orthopoly_legendre_p_ratio(
                1,
                capi::RmRatio { num, den },
                &mut out,
                core::ptr::null_mut(),
            )
        };
        assert_eq!(status, capi::RM_ORTHOPOLY_INVALID_INPUT);
        assert_eq!(out, 17.0);
    }
}

#[test]
fn exact_integer_limits_and_signed_ratios() {
    for (num, den, expected) in [
        (i64::MIN, 1, -9_223_372_036_854_775_808.0),
        (i64::MIN, -1, 9_223_372_036_854_775_808.0),
        (1, -2, -0.5),
        (0, -1, 0.0),
    ] {
        let mut out = 0.0;
        // SAFETY: output is valid scalar storage; null detail is permitted.
        let status = unsafe {
            capi::rm_orthopoly_legendre_p_ratio(
                1,
                capi::RmRatio { num, den },
                &mut out,
                core::ptr::null_mut(),
            )
        };
        assert_eq!(status, 0);
        assert_eq!(out, expected);
    }
}

#[test]
fn float_overflow_is_an_error() {
    let mut out = 17.0;
    // SAFETY: output is valid scalar storage; null detail is permitted.
    let status = unsafe {
        capi::rm_orthopoly_legendre_p_f32(1, f32::INFINITY, &mut out, core::ptr::null_mut())
    };
    assert_eq!(status, capi::RM_ORTHOPOLY_INVALID_INPUT);
    assert_eq!(out, 17.0);
    // SAFETY: output is valid scalar storage; null detail is permitted.
    let status =
        unsafe { capi::rm_orthopoly_hermite_h_f32(2, f32::MAX, &mut out, core::ptr::null_mut()) };
    assert_ne!(status, 0);
}

#[test]
fn shared_list_forms_are_declared_or_documented() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let list = std::fs::read_to_string(root.join("docs/number-forms.tsv")).unwrap();
    let page = std::fs::read_to_string(root.join("docs/c-number-forms.md")).unwrap();
    let header = include_str!("../include/ricemath_orthopoly.h");
    for row in list.lines().skip(1) {
        let cells: Vec<_> = row.split('\t').collect();
        let name = cells[1];
        for (column, suffix) in [(3, "f32"), (5, "ratio"), (6, "i64")] {
            if cells[column] != "-" {
                assert!(
                    header.contains(&format!("rm_orthopoly_{name}_{suffix}("))
                        || page.contains(&format!("| `{name}` | {suffix} |"))
                        || page.contains(&format!("| `{name}` | all |")),
                    "{name}_{suffix}"
                );
            }
        }
    }
}
