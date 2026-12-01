//! C ABI for polynomial evaluation, without allocation or mutable global state.
//!
//! Null scalar `out`, `value`, or `derivative` returns 6 without calling the core.
//! Arrays use a pointer and len: zero length reads no pointer and passes an empty
//! slice to the core (status 4); positive length with a null pointer returns 6.
//! Detail may be null. Status 0 writes outputs; other statuses leave scalar outputs
//! unchanged, and output array contents are undefined. Every core call is inside
//! `catch_unwind(AssertUnwindSafe(..))`; a caught panic returns 7.
use core::ffi::c_char;
use ricemath_orthopoly::{Error, Family, Float};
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
unsafe fn guarded(
    detail: *mut RmOrthopolyError,
    null_output: bool,
    call: impl FnOnce() -> Result<(), Error>,
) -> i32 {
    if null_output {
        // SAFETY: detail satisfies the caller's C boundary contract.
        return unsafe { finish(detail, blank(RM_ORTHOPOLY_NULL_POINTER)) };
    }
    let result = match catch_unwind(AssertUnwindSafe(call)) {
        Ok(Ok(())) => blank(RM_ORTHOPOLY_OK),
        Ok(Err(error)) => error_detail(error),
        Err(_) => blank(RM_ORTHOPOLY_PANIC),
    };
    // SAFETY: detail satisfies the caller's C boundary contract.
    unsafe { finish(detail, result) }
}
unsafe fn output_slice<'a, T>(out: *mut T, len: usize) -> &'a mut [T] {
    if len == 0 {
        return &mut [];
    }
    // SAFETY: caller guarantees aligned, exclusive storage valid for len items.
    unsafe { core::slice::from_raw_parts_mut(out, len) }
}
macro_rules! exports {
    ($t:ty; $($module:ident, $p:ident, $d:ident, $a:ident => $fp:ident, $fd:ident, $fa:ident;)*) => {$(
        /// Evaluates a polynomial value.
        /// # Safety
        /// Non-null pointers must be aligned, valid for one item, and must not overlap.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $fp(n: usize, x: $t, out: *mut $t, detail: *mut RmOrthopolyError) -> i32 {
            // SAFETY: pointers satisfy the documented C boundary contract.
            unsafe { guarded(detail, out.is_null(), || {
                let result = ricemath_orthopoly::$module::$p(n, x)?;
                out.write(result);
                Ok(())
            }) }
        }
        /// Evaluates a polynomial value and first derivative.
        /// # Safety
        /// Non-null pointers must be aligned, valid for one item, and must not overlap.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $fd(n: usize, x: $t, value: *mut $t, derivative: *mut $t, detail: *mut RmOrthopolyError) -> i32 {
            // SAFETY: pointers satisfy the documented C boundary contract.
            unsafe { guarded(detail, value.is_null() || derivative.is_null(), || {
                let (v, d) = ricemath_orthopoly::$module::$d(n, x)?;
                value.write(v);
                derivative.write(d);
                Ok(())
            }) }
        }
        /// Evaluates orders zero through len minus one into an array.
        /// # Safety
        /// Non-null pointers must be aligned and valid: out for len items, detail for one.
        /// The output array must not overlap any other argument.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $fa(x: $t, out: *mut $t, len: usize, detail: *mut RmOrthopolyError) -> i32 {
            // SAFETY: pointers satisfy the documented C boundary contract.
            unsafe { guarded(detail, len > 0 && out.is_null(), || {
                ricemath_orthopoly::$module::$a(x, output_slice(out, len))
            }) }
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
codes! {
    RM_ORTHOPOLY_FAMILY_LEGENDRE = 0: "Legendre; a and b are ignored.";
    RM_ORTHOPOLY_FAMILY_CHEBYSHEV_T = 1: "Chebyshev T; a and b are ignored.";
    RM_ORTHOPOLY_FAMILY_CHEBYSHEV_U = 2: "Chebyshev U; a and b are ignored.";
    RM_ORTHOPOLY_FAMILY_HERMITE_H = 3: "Hermite H; a and b are ignored.";
    RM_ORTHOPOLY_FAMILY_HERMITE_HE = 4: "Hermite He; a and b are ignored.";
    RM_ORTHOPOLY_FAMILY_LAGUERRE = 5: "Generalized Laguerre; alpha = a, b is ignored.";
    RM_ORTHOPOLY_FAMILY_GEGENBAUER = 6: "Gegenbauer; lambda = a, b is ignored.";
    RM_ORTHOPOLY_FAMILY_JACOBI = 7: "Jacobi; alpha = a, beta = b.";
}
fn family<T: Float>(code: i32, a: T, b: T) -> Option<Family<T>> {
    Some(match code {
        RM_ORTHOPOLY_FAMILY_LEGENDRE => Family::Legendre,
        RM_ORTHOPOLY_FAMILY_CHEBYSHEV_T => Family::ChebyshevT,
        RM_ORTHOPOLY_FAMILY_CHEBYSHEV_U => Family::ChebyshevU,
        RM_ORTHOPOLY_FAMILY_HERMITE_H => Family::HermiteH,
        RM_ORTHOPOLY_FAMILY_HERMITE_HE => Family::HermiteHe,
        RM_ORTHOPOLY_FAMILY_LAGUERRE => Family::Laguerre { alpha: a },
        RM_ORTHOPOLY_FAMILY_GEGENBAUER => Family::Gegenbauer { lambda: a },
        RM_ORTHOPOLY_FAMILY_JACOBI => Family::Jacobi { alpha: a, beta: b },
        _ => return None,
    })
}
unsafe fn guarded_family<T: Float>(
    code: i32,
    a: T,
    b: T,
    detail: *mut RmOrthopolyError,
    null_output: bool,
    call: impl FnOnce(Family<T>) -> Result<(), Error>,
) -> i32 {
    let Some(f) = family(code, a, b) else {
        // SAFETY: detail satisfies the caller's C boundary contract.
        return unsafe { finish(detail, blank(RM_ORTHOPOLY_UNKNOWN_FAMILY)) };
    };
    // SAFETY: pointers satisfy the caller's C boundary contract.
    unsafe { guarded(detail, null_output, || call(f)) }
}
macro_rules! parameter_exports {
    ($t:ty; $($module:ident, $p:ident, $d:ident, $a:ident, ($($param:ident),+) => $fp:ident, $fd:ident, $fa:ident;)*) => {$(
        /// Evaluates a polynomial with family parameters, following the crate's status rules.
        /// # Safety
        /// Non-null pointers must be aligned, valid for one item, and must not overlap.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $fp(n: usize, $($param: $t,)+ x: $t, out: *mut $t, detail: *mut RmOrthopolyError) -> i32 {
            // SAFETY: pointers satisfy the documented C boundary contract.
            unsafe { guarded(detail, out.is_null(), || {
                let result = ricemath_orthopoly::$module::$p(n, $($param,)+ x)?;
                out.write(result);
                Ok(())
            }) }
        }
        /// Evaluates a polynomial with family parameters and its first derivative.
        /// # Safety
        /// Non-null pointers must be aligned, valid for one item, and must not overlap.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $fd(n: usize, $($param: $t,)+ x: $t, value: *mut $t, derivative: *mut $t, detail: *mut RmOrthopolyError) -
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 44760 bytes)
