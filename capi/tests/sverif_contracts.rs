//! SVERIF D5 binding contracts: publicly reachable statuses, detail payloads,
//! scalar output storage, text termination and independent-call behavior.
use core::ffi::{CStr, c_char};
use core::ptr::{null, null_mut};
use ricemath_orthopoly_capi as capi;

fn poisoned() -> capi::RmOrthopolyError {
    capi::RmOrthopolyError {
        value: u64::MAX,
        limit: u64::MAX,
        status: -1,
        name: [1; 20],
        reason: [1; 64],
    }
}

/// Text field: a non-empty prefix (when `filled`), then only zero bytes, ending in zero.
fn text(field: &[c_char], filled: bool) -> String {
    let bytes: Vec<u8> = field.iter().map(|&c| c.to_ne_bytes()[0]).collect();
    assert_eq!(*bytes.last().unwrap(), 0, "text is not terminated");
    let end = bytes.iter().position(|&b| b == 0).unwrap();
    assert!(
        bytes[end..].iter().all(|&b| b == 0),
        "bytes after terminator"
    );
    assert_eq!(end > 0, filled, "{bytes:?}");
    String::from_utf8(bytes[..end].to_vec()).unwrap()
}

fn only_status(detail: &capi::RmOrthopolyError, status: i32) {
    assert_eq!(detail.status, status);
    assert_eq!((detail.value, detail.limit), (0, 0));
    text(&detail.name, false);
    text(&detail.reason, false);
}

#[test]
fn reachable_statuses_payloads_and_scalar_storage_both_precisions() {
    let max = capi::rm_orthopoly_max_order();
    let max64 = u64::try_from(max).unwrap();
    let mut detail = poisoned();
    let (mut out64, mut out32) = (7.0_f64, 7.0_f32);
    // SAFETY: every pointer is valid for the stated length or deliberately null.
    unsafe {
        // 1 invalid input: name and reason copied, scalar output not written.
        let status = capi::rm_orthopoly_legendre_p(2, f64::NAN, &raw mut out64, &raw mut detail);
        assert_eq!(
            (status, detail.status),
            (capi::RM_ORTHOPOLY_INVALID_INPUT, status)
        );
        assert_eq!((detail.value, detail.limit), (0, 0));
        text(&detail.name, true);
        text(&detail.reason, true);
        assert_eq!(out64.to_bits(), 7.0_f64.to_bits());
        let status =
            capi::rm_orthopoly_legendre_p_f32(2, f32::NAN, &raw mut out32, &raw mut detail);
        assert_eq!(status, capi::RM_ORTHOPOLY_INVALID_INPUT);
        assert_eq!(out32.to_bits(), 7.0_f32.to_bits());

        // 2 order too large: name, value and limit.
        let status = capi::rm_orthopoly_legendre_p(max + 1, 0.5, &raw mut out64, &raw mut detail);
        assert_eq!(
            (status, detail.status),
            (capi::RM_ORTHOPOLY_ORDER_TOO_LARGE, status)
        );
        assert_eq!((detail.value, detail.limit), (max64 + 1, max64));
        text(&detail.name, true);
        text(&detail.reason, false);
        assert_eq!(out64.to_bits(), 7.0_f64.to_bits());
        let mut d = 7.0_f32;
        let status = capi::rm_orthopoly_chebyshev_t_with_derivative_f32(
            max + 1,
            0.5,
            &raw mut out32,
            &raw mut d,
            &raw mut detail,
        );
        assert_eq!(status, capi::RM_ORTHOPOLY_ORDER_TOO_LARGE);
        assert_eq!(
            (out32.to_bits(), d.to_bits()),
            (7.0_f32.to_bits(), 7.0_f32.to_bits())
        );

        // 3 length mismatch: m = 0 with n > 0 for a discrete measure.
        let (nodes, weights) = ([0.0_f64, 1.0], [1.0_f64, 1.0]);
        let (mut alpha, mut beta, mut work) = ([0.0_f64; 2], [0.0_f64; 2], [0.0_f64; 16]);
        let status = capi::rm_orthopoly_stieltjes(
            nodes.as_ptr(),
            weights.as_ptr(),
            2,
            alpha.as_mut_ptr(),
            beta.as_mut_ptr(),
            0,
            work.as_mut_ptr(),
            &raw mut detail,
        );
        assert_eq!(
            (status, detail.status),
            (capi::RM_ORTHOPOLY_LENGTH_MISMATCH, status)
        );
        text(&detail.name, true);
        text(&detail.reason, false);

        // 4 empty slice: zero length reads no array pointer.
        let status = capi::rm_orthopoly_legendre_p_all(0.5, null_mut(), 0, &raw mut detail);
        assert_eq!(
            (status, detail.status),
            (capi::RM_ORTHOPOLY_EMPTY_SLICE, status)
        );
        assert_eq!((detail.value, detail.limit), (0, 0));
        text(&detail.name, true);
        text(&detail.reason, false);
        let status = capi::rm_orthopoly_chebyshev_series_f32(
            null(),
            0,
            0.5,
            &raw mut out32,
            &raw mut detail,
        );
        assert_eq!(status, capi::RM_ORTHOPOLY_EMPTY_SLICE);
        assert_eq!(out32.to_bits(), 7.0_f32.to_bits());

        // 6 null pointer: only status is set.
        detail = poisoned();
        let status = capi::rm_orthopoly_legendre_p(2, 0.5, null_mut(), &raw mut detail);
        assert_eq!(status, capi::RM_ORTHOPOLY_NULL_POINTER);
        only_status(&detail, status);
        let status = capi::rm_orthopoly_legendre_p_all(0.5, null_mut(), 3, &raw mut detail);
        assert_eq!(status, capi::RM_ORTHOPOLY_NULL_POINTER);
        only_status(&detail, status);

        // 9 unknown family: before any other check; scalar outputs not written.
        for code in [-1, 8, i32::MAX] {
            detail = poisoned();
            let status = capi::rm_orthopoly_family_check(code, f64::NAN, f64::NAN, &raw mut detail);
            assert_eq!(status, capi::RM_ORTHOPOLY_UNKNOWN_FAMILY);
            only_status(&detail, status);
            let (mut lo, mut hi) = (7.0_f64, 7.0_f64);
            let status =
                capi::rm_orthopoly_family_support(code, 0.0, 0.0, &raw mut lo, &raw mut hi);
            assert_eq!(status, capi::RM_ORTHOPOLY_UNKNOWN_FAMILY);
            assert_eq!(
                (lo.to_bits(), hi.to_bits()),
                (7.0_f64.to_bits(), 7.0_f64.to_bits())
            );
            let mut sym = 7_i32;
            let status = capi::rm_orthopoly_family_is_symmetric_f32(code, 0.0, 0.0, &raw mut sym);
            assert_eq!((status, sym), (capi::RM_ORTHOPOLY_UNKNOWN_FAMILY, 7));
        }
    }
}

#[test]
fn independent_calls_refill_detail_and_null_detail_is_allowed() {
    let mut detail = poisoned();
    let mut out = 0.0_f64;
    // SAFETY: valid pointers, or a null detail as the header allows.
    unsafe {
        assert_eq!(
            capi::rm_orthopoly_legendre_p(2, f64::NAN, &raw mut out, &raw mut detail),
            1
        );
        // A following success resets every field: the earlier failure leaves no state.
        assert_eq!(
            capi::rm_orthopoly_legendre_p(2, 0.5, &raw mut out, &raw mut detail),
            0
        );
        only_status(&detail, 0);
        let first = out;
        assert_eq!(
            capi::rm_orthopoly_legendre_p(2, 0.5, &raw mut out, null_mut()),
            0
        );
        assert_eq!(out.to_bits(), first.to_bits());
        assert_eq!(
            capi::rm_orthopoly_legendre_p(2, f64::NAN, &raw mut out, null_mut()),
            1
        );
        assert_eq!(out.to_bits(), first.to_bits());
    }
}

#[test]
fn utility_shapes_status_names_version_and_max_order() {
    let names = [
        "ok",
        "invalid_input",
        "order_too_large",
        "length_mismatch",
        "empty_slice",
        "no_convergence",
        "null_pointer",
        "panic",
        "unknown_error",
        "unknown_family",
    ];
    for (status, name) in (0_i32..).zip(names) {
        // SAFETY: the export returns a static zero-terminated string.
        let got = unsafe { CStr::from_ptr(capi::rm_orthopoly_status_name(status)) };
        assert_eq!(got.to_str().unwrap(), name);
    }
    for status in [-1, 10, i32::MIN, i32::MAX] {
        // SAFETY: as above.
        let got = unsafe { CStr::from_ptr(capi::rm_orthopoly_status_name(status)) };
        assert_eq!(got.to_str().unwrap(), "unknown");
    }
    // SAFETY: as above; the same static pointer is returned on each call.
    let (a, b) = (capi::rm_orthopoly_version(), capi::rm_orthopoly_version());
    assert_eq!(a, b);
    assert_eq!(
        unsafe { CStr::from_ptr(a) }.to_str().unwrap(),
        ricemath_orthopoly::VERSION
    );
    assert_eq!(
        capi::rm_orthopoly_max_order(),
        ricemath_orthopoly::MAX_ORDER
    );
    assert_eq!(size_of::<capi::RmOrthopolyError>(), 104);
}
