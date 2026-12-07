//! SVERIF D5 binding contracts: publicly reachable statuses, detail payloads,
//! scalar output storage, text termination and independent-call behavior.
use core::ffi::{CStr, c_char};
use core::ptr::{from_mut, null, null_mut};
use ricemath_orthopoly_capi as capi;
type Detail = capi::RmOrthopolyError;

const fn poisoned() -> Detail {
    Detail {
        value: u64::MAX,
        limit: u64::MAX,
        status: -1,
        name: [1; 20],
        reason: [1; 64],
    }
}

fn opt<T>(value: Option<&mut T>) -> *mut T {
    value.map_or(null_mut(), from_mut)
}

fn legendre(n: usize, x: f64, out: Option<&mut f64>, detail: Option<&mut Detail>) -> i32 {
    let (out, detail) = (opt(out), opt(detail));
    // SAFETY: pointers come from live references or are null.
    unsafe { capi::rm_orthopoly_legendre_p(n, x, out, detail) }
}

fn legendre_f32(n: usize, x: f32, out: &mut f32, detail: &mut Detail) -> i32 {
    // SAFETY: pointers come from live references.
    unsafe { capi::rm_orthopoly_legendre_p_f32(n, x, out, detail) }
}

fn chebyshev_deriv_f32(
    n: usize,
    x: f32,
    value: &mut f32,
    deriv: &mut f32,
    detail: &mut Detail,
) -> i32 {
    // SAFETY: pointers come from live references.
    unsafe { capi::rm_orthopoly_chebyshev_t_with_derivative_f32(n, x, value, deriv, detail) }
}

fn legendre_all(out: *mut f64, len: usize, detail: &mut Detail) -> i32 {
    // SAFETY: callers pass a null pointer (testing the null contract) or len 0.
    unsafe { capi::rm_orthopoly_legendre_p_all(0.5, out, len, detail) }
}

fn series_empty_f32(out: &mut f32, detail: &mut Detail) -> i32 {
    // SAFETY: zero length reads no coefficient pointer; out is a live reference.
    unsafe { capi::rm_orthopoly_chebyshev_series_f32(null(), 0, 0.5, out, detail) }
}

fn stieltjes_m0(detail: &mut Detail) -> i32 {
    let (nodes, weights) = ([0.0_f64, 1.0], [1.0_f64, 1.0]);
    let (mut alpha, mut beta, mut work) = ([0.0_f64; 2], [0.0_f64; 2], [0.0_f64; 16]);
    // SAFETY: every array is valid for at least the stated lengths.
    unsafe {
        capi::rm_orthopoly_stieltjes(
            nodes.as_ptr(),
            weights.as_ptr(),
            2,
            alpha.as_mut_ptr(),
            beta.as_mut_ptr(),
            0,
            work.as_mut_ptr(),
            detail,
        )
    }
}

fn family_check(code: i32, detail: &mut Detail) -> i32 {
    // SAFETY: detail is a live reference.
    unsafe { capi::rm_orthopoly_family_check(code, f64::NAN, f64::NAN, detail) }
}

fn family_support(code: i32, lo: &mut f64, hi: &mut f64) -> i32 {
    // SAFETY: lo and hi are live references.
    unsafe { capi::rm_orthopoly_family_support(code, 0.0, 0.0, lo, hi) }
}

fn family_symmetric_f32(code: i32, out: &mut i32) -> i32 {
    // SAFETY: out is a live reference.
    unsafe { capi::rm_orthopoly_family_is_symmetric_f32(code, 0.0, 0.0, out) }
}

fn static_text(ptr: *const c_char) -> &'static [u8] {
    assert!(!ptr.is_null());
    // SAFETY: the utility exports return static zero-terminated strings.
    unsafe { CStr::from_ptr(ptr) }.to_bytes()
}

/// Text field: a non-empty prefix (when `filled`), then only zero bytes, ending in zero.
fn text(field: &[c_char], filled: bool) {
    let bytes: Vec<u8> = field.iter().map(|&c| c.to_ne_bytes()[0]).collect();
    assert_eq!(bytes.last(), Some(&0), "text is not terminated");
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    assert!(
        bytes.iter().skip(end).all(|&b| b == 0),
        "bytes after terminator"
    );
    assert_eq!(end > 0, filled, "{bytes:?}");
}

fn payload(
    detail: &Detail,
    status: i32,
    value: Option<usize>,
    limit: Option<usize>,
    name: bool,
    reason: bool,
) {
    assert_eq!(detail.status, status);
    assert_eq!(value.map_or(Ok(0), u64::try_from), Ok(detail.value));
    assert_eq!(limit.map_or(Ok(0), u64::try_from), Ok(detail.limit));
    text(&detail.name, name);
    text(&detail.reason, reason);
}

#[test]
fn invalid_input_and_order_limit_keep_scalar_storage_both_precisions() {
    let max = capi::rm_orthopoly_max_order();
    let mut detail = poisoned();
    let (mut out64, mut out32, mut deriv32) = (7.0_f64, 7.0_f32, 7.0_f32);
    let status = legendre(2, f64::NAN, Some(&mut out64), Some(&mut detail));
    assert_eq!(status, capi::RM_ORTHOPOLY_INVALID_INPUT);
    payload(&detail, status, None, None, true, true);
    assert_eq!(legendre_f32(2, f32::NAN, &mut out32, &mut detail), 1);
    payload(&detail, 1, None, None, true, true);
    let status = legendre(max + 1, 0.5, Some(&mut out64), Some(&mut detail));
    assert_eq!(status, capi::RM_ORTHOPOLY_ORDER_TOO_LARGE);
    payload(&detail, status, Some(max + 1), Some(max), true, false);
    let status = chebyshev_deriv_f32(max + 1, 0.5, &mut out32, &mut deriv32, &mut detail);
    assert_eq!(status, capi::RM_ORTHOPOLY_ORDER_TOO_LARGE);
    payload(&detail, status, Some(max + 1), Some(max), true, false);
    assert_eq!(out64.to_bits(), 7.0_f64.to_bits());
    assert_eq!(
        (out32.to_bits(), deriv32.to_bits()),
        (7.0_f32.to_bits(), 7.0_f32.to_bits())
    );
}

#[test]
fn length_empty_and_null_statuses_have_exact_payload_fields() {
    let mut detail = poisoned();
    let status = stieltjes_m0(&mut detail);
    assert_eq!(status, capi::RM_ORTHOPOLY_LENGTH_MISMATCH);
    assert_eq!(detail.status, status);
    text(&detail.name, true);
    text(&detail.reason, false);
    let status = legendre_all(null_mut(), 0, &mut detail);
    assert_eq!(status, capi::RM_ORTHOPOLY_EMPTY_SLICE);
    payload(&detail, status, None, None, true, false);
    let mut out32 = 7.0_f32;
    assert_eq!(
        series_empty_f32(&mut out32, &mut detail),
        capi::RM_ORTHOPOLY_EMPTY_SLICE
    );
    assert_eq!(out32.to_bits(), 7.0_f32.to_bits());
    detail = poisoned();
    let status = legendre(2, 0.5, None, Some(&mut detail));
    assert_eq!(status, capi::RM_ORTHOPOLY_NULL_POINTER);
    payload(&detail, status, None, None, false, false);
    detail = poisoned();
    let status = legendre_all(null_mut(), 3, &mut detail);
    assert_eq!(status, capi::RM_ORTHOPOLY_NULL_POINTER);
    payload(&detail, status, None, None, false, false);
}

#[test]
fn unknown_family_comes_first_and_writes_no_scalar() {
    for code in [-1, 8, i32::MAX, i32::MIN] {
        let mut detail = poisoned();
        let status = family_check(code, &mut detail);
        assert_eq!(status, capi::RM_ORTHOPOLY_UNKNOWN_FAMILY);
        payload(&detail, status, None, None, false, false);
        let (mut lo, mut hi, mut sym) = (7.0_f64, 7.0_f64, 7_i32);
        assert_eq!(
            family_support(code, &mut lo, &mut hi),
            capi::RM_ORTHOPOLY_UNKNOWN_FAMILY
        );
        assert_eq!(
            (lo.to_bits(), hi.to_bits()),
            (7.0_f64.to_bits(), 7.0_f64.to_bits())
        );
        assert_eq!(
            family_symmetric_f32(code, &mut sym),
            capi::RM_ORTHOPOLY_UNKNOWN_FAMILY
        );
        assert_eq!(sym, 7);
    }
}

#[test]
fn independent_calls_refill_detail_and_null_detail_is_allowed() {
    let mut detail = poisoned();
    let mut out = 0.0_f64;
    assert_eq!(legendre(2, f64::NAN, Some(&mut out), Some(&mut detail)), 1);
    // A following success resets every field: the earlier failure leaves no state.
    assert_eq!(legendre(2, 0.5, Some(&mut out), Some(&mut detail)), 0);
    payload(&detail, 0, None, None, false, false);
    let first = out;
    assert_eq!(legendre(2, 0.5, Some(&mut out), None), 0);
    assert_eq!(out.to_bits(), first.to_bits());
    assert_eq!(legendre(2, f64::NAN, Some(&mut out), None), 1);
    assert_eq!(out.to_bits(), first.to_bits());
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
        assert_eq!(
            static_text(capi::rm_orthopoly_status_name(status)),
            name.as_bytes()
        );
    }
    for status in [-1, 10, i32::MIN, i32::MAX] {
        assert_eq!(
            static_text(capi::rm_orthopoly_status_name(status)),
            b"unknown"
        );
    }
    let (a, b) = (capi::rm_orthopoly_version(), capi::rm_orthopoly_version());
    assert_eq!(a, b);
    assert_eq!(static_text(a), ricemath_orthopoly::VERSION.as_bytes());
    assert_eq!(
        capi::rm_orthopoly_max_order(),
        ricemath_orthopoly::MAX_ORDER
    );
    assert_eq!(size_of::<Detail>(), 104);
}
