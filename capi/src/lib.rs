//! C ABI for polynomial evaluation, without allocation or mutable global state.
//!
//! Null scalar `out`, `value`, or `derivative` returns 6 without calling the core.
//! Arrays use a pointer and len: zero length reads no pointer and passes an empty
//! slice to the core (status 4); positive length with a null pointer returns 6.
//! Detail may be null. Status 0 writes outputs; other statuses leave scalar outputs
//! unchanged, and output array contents are undefined. Every core call is inside
//! `catch_unwind(AssertUnwindSafe(..))`; a caught panic returns 7.

use core::ffi::c_char;
use ricemath_orthopoly::Error;
use std::panic::{AssertUnwindSafe, catch_unwind};

macro_rules! codes {
    ($($name:ident = $value:literal: $doc:literal;)*) => {$(
        #[doc = $doc]
        pub const $name: i32 = $value;
    )*};
}
codes! {
    RM_ORTHOPOLY_OK = 0: "Success.";
    RM_ORTHOPOLY_INVALID_INPUT = 1: "Invalid input.";
    RM_ORTHOPOLY_ORDER_TOO_LARGE = 2: "Order exceeds the limit.";
    RM_ORTHOPOLY_LENGTH_MISMATCH = 3: "Slice lengths disagree.";
    RM_ORTHOPOLY_EMPTY_SLICE = 4: "Empty slice.";
    RM_ORTHOPOLY_NO_CONVERGENCE = 5: "Iteration did not converge.";
    RM_ORTHOPOLY_NULL_POINTER = 6: "Required pointer is null.";
    RM_ORTHOPOLY_PANIC = 7: "Caught Rust panic.";
    RM_ORTHOPOLY_UNKNOWN_ERROR = 8: "Unrecognized core error.";
    RM_ORTHOPOLY_UNKNOWN_FAMILY = 9: "Unrecognized family.";
}

/// C error details, written exactly once before return when detail is non-null.
/// Initially value, limit, name and reason are zero; status is the returned status.
/// Status 1 copies name and reason; 2 copies name, value and max into limit;
/// 3 copies name, found into value and expected into limit; 4 copies name; 5 copies
/// reason. Other statuses set only status. Text is copied as bytes, truncated to
/// 19 (name) or 63 (reason) bytes, followed by zero bytes.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmOrthopolyError {
    /// Offending order or length, otherwise zero.
    pub value: u64,
    /// Maximum order or expected length, otherwise zero.
    pub limit: u64,
    /// Returned status code.
    pub status: i32,
    /// Argument name, terminated with zero.
    pub name: [c_char; 20],
    /// Error reason, terminated with zero.
    pub reason: [c_char; 64],
}
fn text_bytes<const N: usize>(text: &str) -> [c_char; N] {
    let mut bytes = [0; N];
    for (dst, src) in bytes.iter_mut().take(N.saturating_sub(1)).zip(text.bytes()) {
        *dst = src as c_char;
    }
    bytes
}
fn blank(status: i32) -> RmOrthopolyError {
    RmOrthopolyError {
        value: 0,
        limit: 0,
        status,
        name: [0; 20],
        reason: [0; 64],
    }
}
fn error_detail(error: Error) -> RmOrthopolyError {
    let mut d = blank(RM_ORTHOPOLY_UNKNOWN_ERROR);
    match error {
        Error::InvalidInput { name, reason } => {
            d.status = RM_ORTHOPOLY_INVALID_INPUT;
            d.name = text_bytes(name);
            d.reason = text_bytes(reason);
        }
        Error::OrderTooLarge { name, value, max } => {
            d.status = RM_ORTHOPOLY_ORDER_TOO_LARGE;
            d.name = text_bytes(name);
            d.value = value as u64;
            d.limit = max as u64;
        }
        Error::LengthMismatch {
            name,
            expected,
            found,
        } => {
            d.status = RM_ORTHOPOLY_LENGTH_MISMATCH;
            d.name = text_bytes(name);
            d.value = found as u64;
            d.limit = expected as u64;
        }
        Error::EmptySlice { name } => {
            d.status = RM_ORTHOPOLY_EMPTY_SLICE;
            d.name = text_bytes(name);
        }
        Error::NoConvergence { reason } => {
            d.status = RM_ORTHOPOLY_NO_CONVERGENCE;
            d.reason = text_bytes(reason);
        }
        _ => {}
    }
    d
}
unsafe fn finish(detail: *mut RmOrthopolyError, result: RmOrthopolyError) -> i32 {
    if !detail.is_null() {
        // SAFETY: caller guarantees aligned, valid, exclusive detail storage.
        unsafe { detail.write(result) };
    }
    result.status
}
unsafe fn guarded(detail: *mut RmOrthopolyError, call: impl FnOnce() -> Result<(), Error>) -> i32 {
    let result = match catch_unwind(AssertUnwindSafe(call)) {
        Ok(Ok(())) => blank(RM_ORTHOPOLY_OK),
        Ok(Err(error)) => error_detail(error),
        Err(_) => blank(RM_ORTHOPOLY_PANIC),
    };
    // SAFETY: detail satisfies the caller's C boundary contract.
    unsafe { finish(detail, result) }
}
macro_rules! boundary_helpers {
    () => {
        unsafe fn scalar<T>(
            out: *mut T,
            detail: *mut RmOrthopolyError,
            call: impl FnOnce() -> Result<T, Error>,
        ) -> i32 {
            if out.is_null() {
                // SAFETY: detail satisfies the C boundary contract.
                return unsafe { finish(detail, blank(RM_ORTHOPOLY_NULL_POINTER)) };
            }
            // SAFETY: out and detail are aligned, valid, and do not overlap.
            unsafe {
                guarded(detail, || {
                    let v = call()?;
                    out.write(v);
                    Ok(())
                })
            }
        }
        unsafe fn pair<T>(
            value: *mut T,
            derivative: *mut T,
            detail: *mut RmOrthopolyError,
            call: impl FnOnce() -> Result<(T, T), Error>,
        ) -> i32 {
            if value.is_null() || derivative.is_null() {
                // SAFETY: detail satisfies the C boundary contract.
                return unsafe { finish(detail, blank(RM_ORTHOPOLY_NULL_POINTER)) };
            }
            // SAFETY: outputs and detail are aligned, valid, and do not overlap.
            unsafe {
                guarded(detail, || {
                    let (v, d) = call()?;
                    value.write(v);
                    derivative.write(d);
                    Ok(())
                })
            }
        }
        unsafe fn array<T>(
            out: *mut T,
            len: usize,
            detail: *mut RmOrthopolyError,
            call: impl FnOnce(&mut [T]) -> Result<(), Error>,
        ) -> i32 {
            if len > 0 && out.is_null() {
                // SAFETY: detail satisfies the C boundary contract.
                return unsafe { finish(detail, blank(RM_ORTHOPOLY_NULL_POINTER)) };
            }
            // SAFETY: nonempty out is aligned, valid for len items, and exclusive; zero length uses no pointer.
            unsafe {
                guarded(detail, || {
                    call(if len == 0 {
                        &mut []
                    } else {
                        core::slice::from_raw_parts_mut(out, len)
                    })
                })
            }
        }
    };
}
boundary_helpers!();
macro_rules! exports {
    ($t:ty; $($module:ident, $p:ident, $d:ident, $a:ident => $fp:ident, $fd:ident, $fa:ident;)*) => {$(
        /// Evaluates a polynomial value.
        /// # Safety
        /// Non-null pointers must be aligned, valid for one item, and must not overlap.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $fp(n: usize, x: $t, out: *mut $t, detail: *mut RmOrthopolyError) -> i32 {
            // SAFETY: pointers satisfy the documented C boundary contract.
            unsafe { scalar(out, detail, || ricemath_orthopoly::$module::$p(n, x)) }
        }
        /// Evaluates a polynomial value and first derivative.
        /// # Safety
        /// Non-null pointers must be aligned, valid for one item, and must not overlap.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $fd(n: usize, x: $t, value: *mut $t, derivative: *mut $t, detail: *mut RmOrthopolyError) -> i32 {
            // SAFETY: pointers satisfy the documented C boundary contract.
            unsafe { pair(value, derivative, detail, || ricemath_orthopoly::$module::$d(n, x)) }
        }
        /// Evaluates orders zero through len minus one into an array.
        /// # Safety
        /// Non-null pointers must be aligned and valid: out for len items, detail for one.
        /// The output array must not overlap any other argument.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $fa(x: $t, out: *mut $t, len: usize, detail: *mut RmOrthopolyError) -> i32 {
            // SAFETY: pointers satisfy the documented C boundary contract.
            unsafe { array(out, len, detail, |out| ricemath_orthopoly::$module::$a(x, out)) }
        }
    )*};
}
exports!(f64;
    legendre, legendre_p, legendre_p_with_derivative, legendre_p_all => rm_orthopoly_legendre_p, rm_orthopoly_legendre_p_with_derivative, rm_orthopoly_legendre_p_all;
    chebyshev, chebyshev_t, chebyshev_t_with_derivative, chebyshev_t_all => rm_orthopoly_chebyshev_t, rm_orthopoly_chebyshev_t_with_derivative, rm_orthopoly_chebyshev_t_all;
    chebyshev, chebyshev_u, chebyshev_u_with_derivative, chebyshev_u_all => rm_orthopoly_chebyshev_u, rm_orthopoly_chebyshev_u_with_derivative, rm_orthopoly_chebyshev_u_all;
    hermite, hermite_h, hermite_h_with_derivative, hermite_h_all => rm_orthopoly_hermite_h, rm_orthopoly_hermite_h_with_derivative, rm_orthopoly_hermite_h_all;
    hermite, hermite_he, hermite_he_with_derivative, hermite_he_all => rm_orthopoly_hermite_he, rm_orthopoly_hermite_he_with_derivative, rm_orthopoly_hermite_he_all;
    laguerre, laguerre_l, laguerre_l_with_derivative, laguerre_l_all => rm_orthopoly_laguerre_l, rm_orthopoly_laguerre_l_with_derivative, rm_orthopoly_laguerre_l_all;
);
exports!(f32;
    legendre, legendre_p, legendre_p_with_derivative, legendre_p_all => rm_orthopoly_legendre_p_f32, rm_orthopoly_legendre_p_with_derivative_f32, rm_orthopoly_legendre_p_all_f32;
    chebyshev, chebyshev_t, chebyshev_t_with_derivative, chebyshev_t_all => rm_orthopoly_chebyshev_t_f32, rm_orthopoly_chebyshev_t_with_derivative_f32, rm_orthopoly_chebyshev_t_all_f32;
    chebyshev, chebyshev_u, chebyshev_u_with_derivative, chebyshev_u_all => rm_orthopoly_chebyshev_u_f32, rm_orthopoly_chebyshev_u_with_derivative_f32, rm_orthopoly_chebyshev_u_all_f32;
    hermite, hermite_h, hermite_h_with_derivative, hermite_h_all => rm_orthopoly_hermite_h_f32, rm_orthopoly_hermite_h_with_derivative_f32, rm_orthopoly_hermite_h_all_f32;
    hermite, hermite_he, hermite_he_with_derivative, hermite_he_all => rm_orthopoly_hermite_he_f32, rm_orthopoly_hermite_he_with_derivative_f32, rm_orthopoly_hermite_he_all_f32;
    laguerre, laguerre_l, laguerre_l_with_derivative, laguerre_l_all => rm_orthopoly_laguerre_l_f32, rm_orthopoly_laguerre_l_with_derivative_f32, rm_orthopoly_laguerre_l_all_f32;
);
/// Returns a static, zero-terminated status name.
#[unsafe(no_mangle)]
pub extern "C" fn rm_orthopoly_status_name(status: i32) -> *const c_char {
    match status {
        0 => c"ok",
        1 => c"invalid_input",
        2 => c"order_too_large",
        3 => c"length_mismatch",
        4 => c"empty_slice",
        5 => c"no_convergence",
        6 => c"null_pointer",
        7 => c"panic",
        8 => c"unknown_error",
        9 => c"unknown_family",
        _ => c"unknown",
    }
    .as_ptr()
}
/// Returns the core version as a static, zero-terminated string.
#[unsafe(no_mangle)]
pub extern "C" fn rm_orthopoly_version() -> *const c_char {
    static VERSION: [u8; 32] = const {
        let source = ricemath_orthopoly::VERSION.as_bytes();
        assert!(source.len() < 32);
        let mut bytes = [0; 32];
        let mut i = 0;
        while i < source.len() {
            bytes[i] = source[i];
            i += 1;
        }
        bytes
    };
    VERSION.as_ptr().cast()
}
/// Returns the largest supported polynomial order.
#[unsafe(no_mangle)]
pub extern "C" fn rm_orthopoly_max_order() -> usize {
    ricemath_orthopoly::MAX_ORDER
}
#[cfg(test)]
mod tests {
    use super::*;
    use ricemath_orthopoly::MAX_ORDER;
    use std::{ffi::CStr, ptr::null_mut};

    macro_rules! check {
        ($t:ty; $($module:ident, $p:ident, $d:ident, $a:ident => $fp:ident, $fd:ident, $fa:ident;)*) => {
            #[test]
            fn evaluations_and_errors() {
                $(
                use ricemath_orthopoly::$module::{$p, $d, $a};
                let mut detail = blank(99);
                let (mut value, mut derivative) = (17.0 as $t, 19.0 as $t);
                // SAFETY: all pointers below are null or refer to distinct live local storage.
                unsafe {
                    for n in [0, 1, 5, 20] {
                        for x in [-0.75 as $t, 0.3 as $t, 2.5 as $t] {
                            assert_eq!($fp(n, x, &mut value, &mut detail), 0);
                            assert_eq!(value.to_bits(), $p(n, x).unwrap().to_bits());
                            assert_eq!(detail, blank(0));
                            assert_eq!($fd(n, x, &mut value, &mut derivative, &mut detail), 0);
                            let (v, d) = $d(n, x).unwrap();
                            assert_eq!((value.to_bits(), derivative.to_bits()), (v.to_bits(), d.to_bits()));
                            let (mut out, mut expected) = ([0.0 as $t; 21], [0.0 as $t; 21]);
                            assert_eq!($fa(x, out.as_mut_ptr(), n + 1, &mut detail), 0);
                            $a(x, &mut expected[..=n]).unwrap();
                            for k in 0..=n { assert_eq!(out[k].to_bits(), expected[k].to_bits()); }
                            let mut without = 0.0 as $t;
                            assert_eq!($fp(n, x, &mut without, null_mut()), 0);
                            assert_eq!(without.to_bits(), value.to_bits());
                            assert_eq!($fd(n, x, &mut value, &mut derivative, null_mut()), 0);
                            assert_eq!($fa(x, out.as_mut_ptr(), n + 1, null_mut()), 0);
                        }
                    }
                    assert_eq!($fp(1, 0.3, null_mut(), &mut detail), 6);
                    assert_eq!(detail, blank(6));
                    assert_eq!($fd(1, 0.3, null_mut(), &mut derivative, &mut detail), 6);
                    assert_eq!($fd(1, 0.3, &mut value, null_mut(), &mut detail), 6);
                    assert_eq!($fa(0.3, null_mut(), 0, &mut detail), 4);
                    assert_eq!(detail.name, text_bytes("out"));
                    assert_eq!($fa(0.3, null_mut(), 3, &mut detail), 6);
                    value = 17.0;
                    assert_eq!($fp(1, <$t>::NAN, &mut value, &mut detail), 1);
                    assert_eq!(detail.name, text_bytes("x"));
                    assert_eq!(detail.reason, text_bytes("must be finite"));
                    assert_eq!(value, 17.0);
                    assert_eq!($fp(1, <$t>::NAN, &mut value, null_mut()), 1);
                    assert_eq!($fd(1, <$t>::NAN, &mut value, &mut derivative, &mut detail), 1);
                    assert_eq!(value, 17.0);
                    assert_eq!($fp(MAX_ORDER + 1, 0.3, &mut value, &mut detail), 2);
                    assert_eq!(detail.name, text_bytes("n"));
                    assert_eq!(detail.value, (MAX_ORDER + 1) as u64);
                    assert_eq!(detail.limit, MAX_ORDER as u64);
                }
                )*
            }
        };
    }
    mod f64_tests {
        use super::*;
        check!(f64;
            legendre, legendre_p, legendre_p_with_derivative, legendre_p_all => rm_orthopoly_legendre_p, rm_orthopoly_legendre_p_with_derivative, rm_orthopoly_legendre_p_all;
            chebyshev, chebyshev_t, chebyshev_t_with_derivative, chebyshev_t_all => rm_orthopoly_chebyshev_t, rm_orthopoly_chebyshev_t_with_derivative, rm_orthopoly_chebyshev_t_all;
            chebyshev, chebyshev_u, chebyshev_u_with_derivative, chebyshev_u_all => rm_orthopoly_chebyshev_u, rm_orthopoly_chebyshev_u_with_derivative, rm_orthopoly_chebyshev_u_all;
            hermite, hermite_h, hermite_h_with_derivative, hermite_h_all => rm_orthopoly_hermite_h, rm_orthopoly_hermite_h_with_derivative, rm_orthopoly_hermite_h_all;
            hermite, hermite_he, hermite_he_with_derivative, hermite_he_all => rm_orthopoly_hermite_he, rm_orthopoly_hermite_he_with_derivative, rm_orthopoly_hermite_he_all;
            laguerre, laguerre_l, laguerre_l_with_derivative, laguerre_l_all => rm_orthopoly_laguerre_l, rm_orthopoly_laguerre_l_with_derivative, rm_orthopoly_laguerre_l_all;
        );
    }
    mod f32_tests {
        use super::*;
        check!(f32;
            legendre, legendre_p, legendre_p_with_derivative, legendre_p_all => rm_orthopoly_legendre_p_f32, rm_orthopoly_legendre_p_with_derivative_f32, rm_orthopoly_legendre_p_all_f32;
            chebyshev, chebyshev_t, chebyshev_t_with_derivative, chebyshev_t_all => rm_orthopoly_chebyshev_t_f32, rm_orthopoly_chebyshev_t_with_derivative_f32, rm_orthopoly_chebyshev_t_all_f32;
            chebyshev, chebyshev_u, chebyshev_u_with_derivative, chebyshev_u_all => rm_orthopoly_chebyshev_u_f32, rm_orthopoly_chebyshev_u_with_derivative_f32, rm_orthopoly_chebyshev_u_all_f32;
            hermite, hermite_h, hermite_h_with_derivative, hermite_h_all => rm_orthopoly_hermite_h_f32, rm_orthopoly_hermite_h_with_derivative_f32, rm_orthopoly_hermite_h_all_f32;
            hermite, hermite_he, hermite_he_with_derivative, hermite_he_all => rm_orthopoly_hermite_he_f32, rm_orthopoly_hermite_he_with_derivative_f32, rm_orthopoly_hermite_he_all_f32;
            laguerre, laguerre_l, laguerre_l_with_derivative, laguerre_l_all => rm_orthopoly_laguerre_l_f32, rm_orthopoly_laguerre_l_with_derivative_f32, rm_orthopoly_laguerre_l_all_f32;
        );
    }
    #[test]
    fn metadata_layout_and_text() {
        for (status, name) in [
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
        ]
        .iter()
        .enumerate()
        {
            // SAFETY: status_name returns a static nul-terminated string.
            assert_eq!(
                unsafe { CStr::from_ptr(rm_orthopoly_status_name(status as i32)) }
                    .to_str()
                    .unwrap(),
                *name
            );
        }
        // SAFETY: metadata exports return static nul-terminated strings.
        unsafe {
            assert_eq!(
                CStr::from_ptr(rm_orthopoly_status_name(99))
                    .to_str()
                    .unwrap(),
                "unknown"
            );
            assert_eq!(
                CStr::from_ptr(rm_orthopoly_version()).to_str().unwrap(),
                ricemath_orthopoly::VERSION
            );
        }
        assert_eq!(rm_orthopoly_max_order(), 1048576);
        assert_eq!(size_of::<RmOrthopolyError>(), 104);
        assert_eq!(core::mem::offset_of!(RmOrthopolyError, value), 0);
        assert_eq!(core::mem::offset_of!(RmOrthopolyError, limit), 8);
        assert_eq!(core::mem::offset_of!(RmOrthopolyError, status), 16);
        assert_eq!(core::mem::offset_of!(RmOrthopolyError, name), 20);
        assert_eq!(core::mem::offset_of!(RmOrthopolyError, reason), 40);
        let bytes = text_bytes::<20>("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa");
        assert_eq!(&bytes[..19], &[b'a' as c_char; 19]);
        assert_eq!(bytes[19], 0);
    }
}
