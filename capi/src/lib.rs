//! C ABI for polynomial evaluation, without allocation or mutable global state.
//!
//! Null scalar `out`, `value`, or `derivative` returns 6 without calling the core.
//! Arrays use a pointer and len: zero length reads no pointer and passes an empty
//! slice to the core (status 4); positive length with a null pointer returns 6.
//! Detail may be null. Status 0 writes outputs; other statuses leave scalar outputs
//! unchanged, and output array contents are undefined. Every core call is inside
//! `catch_unwind(AssertUnwindSafe(..))`; a caught panic returns 7.
pub mod measured;
pub mod special;
pub use special::*;
pub mod number_forms;
mod number_forms_generated;
pub mod uncertain;
use core::ffi::c_char;
use core::panic::AssertUnwindSafe;
pub use number_forms::RmRatio;
pub use number_forms_generated::*;
use ricemath_orthopoly::{Error, Family, Float};
use std::panic::catch_unwind;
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
        *dst = c_char::from_ne_bytes([src]);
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
        pub unsafe extern "C" fn $fd(n: usize, $($param: $t,)+ x: $t, value: *mut $t, derivative: *mut $t, detail: *mut RmOrthopolyError) -> i32 {
            // SAFETY: pointers satisfy the documented C boundary contract.
            unsafe { guarded(detail, value.is_null() || derivative.is_null(), || {
                let (v, d) = ricemath_orthopoly::$module::$d(n, $($param,)+ x)?;
                value.write(v);
                derivative.write(d);
                Ok(())
            }) }
        }
        /// Evaluates orders zero through len minus one with family parameters.
        /// # Safety
        /// Non-null pointers must be aligned and valid: out for len items, detail for one.
        /// The output array must not overlap any other argument.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $fa($($param: $t,)+ x: $t, out: *mut $t, len: usize, detail: *mut RmOrthopolyError) -> i32 {
            // SAFETY: pointers satisfy the documented C boundary contract.
            unsafe { guarded(detail, len > 0 && out.is_null(), || {
                ricemath_orthopoly::$module::$a($($param,)+ x, output_slice(out, len))
            }) }
        }
    )*};
}
parameter_exports!(f64;
    laguerre, gen_laguerre_l, gen_laguerre_l_with_derivative, gen_laguerre_l_all, (alpha) => rm_orthopoly_gen_laguerre_l, rm_orthopoly_gen_laguerre_l_with_derivative, rm_orthopoly_gen_laguerre_l_all;
    gegenbauer, gegenbauer_c, gegenbauer_c_with_derivative, gegenbauer_c_all, (lambda) => rm_orthopoly_gegenbauer_c, rm_orthopoly_gegenbauer_c_with_derivative, rm_orthopoly_gegenbauer_c_all;
    jacobi, jacobi_p, jacobi_p_with_derivative, jacobi_p_all, (alpha, beta) => rm_orthopoly_jacobi_p, rm_orthopoly_jacobi_p_with_derivative, rm_orthopoly_jacobi_p_all;
);
parameter_exports!(f32;
    laguerre, gen_laguerre_l, gen_laguerre_l_with_derivative, gen_laguerre_l_all, (alpha) => rm_orthopoly_gen_laguerre_l_f32, rm_orthopoly_gen_laguerre_l_with_derivative_f32, rm_orthopoly_gen_laguerre_l_all_f32;
    gegenbauer, gegenbauer_c, gegenbauer_c_with_derivative, gegenbauer_c_all, (lambda) => rm_orthopoly_gegenbauer_c_f32, rm_orthopoly_gegenbauer_c_with_derivative_f32, rm_orthopoly_gegenbauer_c_all_f32;
    jacobi, jacobi_p, jacobi_p_with_derivative, jacobi_p_all, (alpha, beta) => rm_orthopoly_jacobi_p_f32, rm_orthopoly_jacobi_p_with_derivative_f32, rm_orthopoly_jacobi_p_all_f32;
);
macro_rules! family_exports {
    ($t:ty; $fc:ident, $fs:ident, $fy:ident, $rc:ident, $rt:ident; $($series:ident => $sum:ident;)*) => {
        /// Checks the family parameters; an unknown family returns 9 before calling the core.
        /// # Safety
        /// Non-null detail must be aligned and valid for one exclusive item.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $fc(code: i32, a: $t, b: $t, detail: *mut RmOrthopolyError) -> i32 {
            // SAFETY: detail satisfies the documented C boundary contract.
            unsafe { guarded_family(code, a, b, detail, false, |f| f.check()) }
        }
        /// Writes support endpoints without checking family parameters; returns 0, 6 or 9.
        /// # Safety
        /// Non-null pointers must be aligned, valid for one item, and must not overlap.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $fs(code: i32, a: $t, b: $t, lo: *mut $t, hi: *mut $t) -> i32 {
            // SAFETY: pointers satisfy the documented C boundary contract.
            unsafe { guarded_family(code, a, b, core::ptr::null_mut(), lo.is_null() || hi.is_null(), |f| {
                let (l, h) = f.support();
                lo.write(l); hi.write(h);
                Ok(())
            }) }
        }
        /// Writes 1 for a symmetric family, otherwise 0; returns 0, 6 or 9.
        /// # Safety
        /// Non-null out must be aligned and valid for one exclusive item.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $fy(code: i32, a: $t, b: $t, out: *mut i32) -> i32 {
            // SAFETY: out satisfies the documented C boundary contract.
            unsafe { guarded_family(code, a, b, core::ptr::null_mut(), out.is_null(), |f| {
                out.write(i32::from(f.is_symmetric()));
                Ok(())
            }) }
        }
        /// Writes one pair of monic recurrence coefficients, following the crate's status rules.
        /// # Safety
        /// Non-null pointers must be aligned, valid for one item, and must not overlap.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $rc(code: i32, a: $t, b: $t, k: usize, alpha: *mut $t, beta: *mut $t, detail: *mut RmOrthopolyError) -> i32 {
            // SAFETY: pointers satisfy the documented C boundary contract.
            unsafe { guarded_family(code, a, b, detail, alpha.is_null() || beta.is_null(), |f| {
                let (al, be) = ricemath_orthopoly::recurrence::recurrence_coefficients(f, k)?;
                alpha.write(al); beta.write(be);
                Ok(())
            }) }
        }
        /// Writes len pairs of monic recurrence coefficients; zero length reads no pointer.
        /// # Safety
        /// Non-null pointers must be aligned and valid: alpha and beta for len items,
        /// detail for one. These storage regions must not overlap.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $rt(code: i32, a: $t, b: $t, alpha: *mut $t, beta: *mut $t, len: usize, detail: *mut RmOrthopolyError) -> i32 {
            // SAFETY: pointers satisfy the documented C boundary contract.
            unsafe { guarded_family(code, a, b, detail, len > 0 && (alpha.is_null() || beta.is_null()), |f| {
                ricemath_orthopoly::recurrence::recurrence_table(f, output_slice(alpha, len), output_slice(beta, len))
            }) }
        }
        $(
        /// Sums a polynomial series; zero length reads no coeffs pointer and returns 4.
        /// # Safety
        /// Non-null pointers must be aligned and valid: coeffs for len readable items,
        /// out and detail for one writable item each. These regions must not overlap.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $sum(coeffs: *const $t, len: usize, x: $t, out: *mut $t, detail: *mut RmOrthopolyError) -> i32 {
            // SAFETY: pointers satisfy the documented C boundary contract; empty input uses no pointer.
            unsafe { guarded(detail, out.is_null() || (len > 0 && coeffs.is_null()), || {
                let input = if len == 0 { &[] } else { core::slice::from_raw_parts(coeffs, len) };
                let result = ricemath_orthopoly::series::$series(input, x)?;
                out.write(result);
                Ok(())
            }) }
        }
        )*
    };
}
family_exports!(f64; rm_orthopoly_family_check, rm_orthopoly_family_support, rm_orthopoly_family_is_symmetric, rm_orthopoly_recurrence_coefficients, rm_orthopoly_recurrence_table;
    chebyshev_series => rm_orthopoly_chebyshev_series; legendre_series => rm_orthopoly_legendre_series;
);
family_exports!(f32; rm_orthopoly_family_check_f32, rm_orthopoly_family_support_f32, rm_orthopoly_family_is_symmetric_f32, rm_orthopoly_recurrence_coefficients_f32, rm_orthopoly_recurrence_table_f32;
    chebyshev_series => rm_orthopoly_chebyshev_series_f32; legendre_series => rm_orthopoly_legendre_series_f32;
);
unsafe fn input_slice<'a, T>(input: *const T, len: usize) -> &'a [T] {
    if len == 0 {
        return &[];
    }
    // SAFETY: caller guarantees aligned readable storage valid for len items.
    unsafe { core::slice::from_raw_parts(input, len) }
}
macro_rules! rule_exports {
    ($t:ty; $($module:ident, $core:ident, $c:ident, ($($param:ident),*), ($($work:ident)?);)*) => {$(
        /// Writes a Gauss rule into caller arrays; follows the crate's status and output rules.
        /// Zero n reads no array pointer; positive n with a null array returns 6.
        /// # Safety
        /// Non-null arrays must be aligned and valid for n writable items and must not overlap.
        /// Non-null detail must be valid for one exclusive item, separate from all arrays.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $c($($param: $t,)* nodes: *mut $t, weights: *mut $t, $($work: *mut $t,)? n: usize, detail: *mut RmOrthopolyError) -> i32 {
            // SAFETY: pointers satisfy the documented C boundary contract; empty arrays use no pointer.
            unsafe { guarded(detail, n > 0 && (nodes.is_null() || weights.is_null() $(|| $work.is_null())?), || {
                ricemath_orthopoly::$module::$core($($param,)* output_slice(nodes, n), output_slice(weights, n) $(, output_slice($work, n))?)
            }) }
        }
    )*};
}
macro_rules! measure_exports {
    ($t:ty; $from:ident; $($method:ident => $c:ident;)*) => {
        /// Writes a Gauss rule from n monic recurrence coefficients, following crate status rules.
        /// Zero n reads no array pointer; positive n with a null array returns 6.
        /// # Safety
        /// Arrays must be aligned, valid for n items, and must not overlap.
        /// Alpha and beta are readable; nodes, weights and work are writable.
        /// Non-null detail must be valid for one exclusive item, separate from all arrays.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $from(alpha: *const $t, beta: *const $t, nodes: *mut $t, weights: *mut $t, work: *mut $t, n: usize, detail: *mut RmOrthopolyError) -> i32 {
            // SAFETY: pointers satisfy the documented C boundary contract; empty arrays use no pointer.
            unsafe { guarded(detail, n > 0 && (alpha.is_null() || beta.is_null() || nodes.is_null() || weights.is_null() || work.is_null()), || {
                ricemath_orthopoly::golub_welsch::gauss_from_recurrence(input_slice(alpha, n), input_slice(beta, n), output_slice(nodes, n), output_slice(weights, n), output_slice(work, n))
            }) }
        }
        $(
        /// Writes m discrete-measure recurrence coefficients, following crate status and output rules.
        /// Zero lengths use empty slices; a positive length with a null array returns 6.
        /// Workspace length overflow returns 2 before accessing any array.
        /// # Safety
        /// Arrays must be aligned and must not overlap: nodes and weights are readable for n
        /// items, alpha and beta writable for m items, and work writable for 2*n items.
        /// Non-null detail must be valid for one exclusive item, separate from all arrays.
        /// On workspace length overflow, no array storage is required.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $c(nodes: *const $t, weights: *const $t, n: usize, alpha: *mut $t, beta: *mut $t, m: usize, work: *mut $t, detail: *mut RmOrthopolyError) -> i32 {
            let Some(work_len) = n.checked_mul(2) else {
                let error = Error::OrderTooLarge { name: "nodes", value: n, max: ricemath_orthopoly::MAX_ORDER };
                // SAFETY: detail satisfies the documented C boundary contract; arrays are not accessed.
                return unsafe { finish(detail, error_detail(error)) };
            };
            let null_array = (n > 0 && (nodes.is_null() || weights.is_null() || work.is_null()))
                || (m > 0 && (alpha.is_null() || beta.is_null()));
            // SAFETY: pointers satisfy the documented C boundary contract; empty arrays use no pointer.
            unsafe { guarded(detail, null_array, || {
                ricemath_orthopoly::discrete::$method(input_slice(nodes, n), input_slice(weights, n), output_slice(alpha, m), output_slice(beta, m), output_slice(work, work_len))
            }) }
        }
        )*
    };
}
rule_exports!(f64;
    gauss_legendre, gauss_legendre, rm_orthopoly_gauss_legendre, (), ();
    gauss_chebyshev, gauss_chebyshev_t, rm_orthopoly_gauss_chebyshev_t, (), ();
    gauss_chebyshev, gauss_chebyshev_u, rm_orthopoly_gauss_chebyshev_u, (), ();
    gauss_lobatto, gauss_lobatto_legendre, rm_orthopoly_gauss_lobatto_legendre, (), ();
    gauss_lobatto, gauss_radau_legendre, rm_orthopoly_gauss_radau_legendre, (), ();
    gauss_classical, gauss_hermite, rm_orthopoly_gauss_hermite, (), (work);
    gauss_classical, gauss_hermite_e, rm_orthopoly_gauss_hermite_e, (), (work);
    gauss_classical, gauss_laguerre, rm_orthopoly_gauss_laguerre, (), (work);
    gauss_classical, gauss_gen_laguerre, rm_orthopoly_gauss_gen_laguerre, (alpha), (work);
    gauss_classical, gauss_gegenbauer, rm_orthopoly_gauss_gegenbauer, (lambda), (work);
    gauss_classical, gauss_jacobi, rm_orthopoly_gauss_jacobi, (alpha, beta), (work);
);
measure_exports!(f64; rm_orthopoly_gauss_from_recurrence;
    stieltjes => rm_orthopoly_stieltjes; lanczos => rm_orthopoly_lanczos;
);
rule_exports!(f32;
    gauss_legendre, gauss_legendre, rm_orthopoly_gauss_legendre_f32, (), ();
    gauss_chebyshev, gauss_chebyshev_t, rm_orthopoly_gauss_chebyshev_t_f32, (), ();
    gauss_chebyshev, gauss_chebyshev_u, rm_orthopoly_gauss_chebyshev_u_f32, (), ();
    gauss_lobatto, gauss_lobatto_legendre, rm_orthopoly_gauss_lobatto_legendre_f32, (), ();
    gauss_lobatto, gauss_radau_legendre, rm_orthopoly_gauss_radau_legendre_f32, (), ();
    gauss_classical, gauss_hermite, rm_orthopoly_gauss_hermite_f32, (), (work);
    gauss_classical, gauss_hermite_e, rm_orthopoly_gauss_hermite_e_f32, (), (work);
    gauss_classical, gauss_laguerre, rm_orthopoly_gauss_laguerre_f32, (), (work);
    gauss_classical, gauss_gen_laguerre, rm_orthopoly_gauss_gen_laguerre_f32, (alpha), (work);
    gauss_classical, gauss_gegenbauer, rm_orthopoly_gauss_gegenbauer_f32, (lambda), (work);
    gauss_classical, gauss_jacobi, rm_orthopoly_gauss_jacobi_f32, (alpha, beta), (work);
);
measure_exports!(f32; rm_orthopoly_gauss_from_recurrence_f32;
    stieltjes => rm_orthopoly_stieltjes_f32; lanczos => rm_orthopoly_lanczos_f32;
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
        let mut source = ricemath_orthopoly::VERSION.as_bytes();
        assert!(source.len() < 32);
        let mut bytes = [0; 32];
        let mut destination: &mut [u8] = &mut bytes;
        while let (Some((src, rest)), Some((dst, remaining))) =
            (source.split_first(), destination.split_first_mut())
        {
            *dst = *src;
            source = rest;
            destination = remaining;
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
    /// One unsafe call of the C API on distinct live local storage.
    macro_rules! call {
        ($e:expr) => {
            // SAFETY: pointers refer to distinct live local storage.
            unsafe { $e }
        };
    }
    use super::*;
    /// Float type that a test literal converts to.
    trait Lit {
        fn from_f64(x: f64) -> Self;
    }
    impl Lit for f64 {
        fn from_f64(x: f64) -> Self {
            x
        }
    }
    impl Lit for f32 {
        fn from_f64(x: f64) -> Self {
            format!("{x}").parse().unwrap()
        }
    }
    fn lit<T: Lit>(x: f64) -> T {
        T::from_f64(x)
    }
    use core::{ffi::CStr, ptr::null_mut};
    use ricemath_orthopoly::MAX_ORDER;
    macro_rules! check_rules {
        ($test:ident, $t:ty, $from:ident, $lobatto:ident, $laguerre:ident;
         $($method:ident => $discrete:ident;)* @rules
         $($module:ident, $core:ident, $c:ident, ($($param:expr),*), ($($work:ident)?);)*) => {
            #[test]
            fn $test() {
                type Core = fn(&mut [$t], &mut [$t], &mut [$t]) -> Result<(), Error>;
                type CRule = unsafe fn(*mut $t, *mut $t, *mut $t, usize, *mut RmOrthopolyError) -> i32;
                let rules: &[(Core, CRule, bool, bool)] = &[$((
                    |x, w, _work| ricemath_orthopoly::$module::$core($($param,)* x, w $(, { let $work = _work; $work })?),
                    // SAFETY: the table caller provides distinct valid arrays or null pointers.
                    |x, w, _work, n, d| unsafe { $c($($param,)* x, w $(, { let $work = _work; $work })?, n, d) },
                    stringify!($core) == "gauss_lobatto_legendre",
                    !stringify!($($work)?).is_empty(),
                ),)*];
                let mut detail = blank(99);
                // Given valid arrays, when any rule runs, then status and output bits match the core.
                // SAFETY: arrays are distinct and sufficiently sized; null pointers test boundary rejection.
                unsafe {
                    for &(core, c, lobatto, has_work) in rules {
                        for n in if lobatto { [2, 3, 5, 16] } else { [1, 2, 5, 16] } {
                            let (mut x, mut w, mut work) = ([lit::<$t>(0.0); 16], [lit::<$t>(0.0); 16], [lit::<$t>(0.0); 16]);
                            let (mut ex, mut ew, mut scratch) = (x, w, work);
                            assert_eq!(c(x.as_mut_ptr(), w.as_mut_ptr(), work.as_mut_ptr(), n, &mut detail), 0);
                            assert_eq!(detail, blank(0));
                            core(&mut ex[..n], &mut ew[..n], &mut scratch[..n]).unwrap();
                            for k in 0..n { assert_eq!((x[k].to_bits(), w[k].to_bits()), (ex[k].to_bits(), ew[k].to_bits())); }
                            assert_eq!(c(x.as_mut_ptr(), w.as_mut_ptr(), work.as_mut_ptr(), n, null_mut()), 0);
                        }
                        assert_eq!(c(null_mut(), null_mut(), null_mut(), 0, &mut detail), 4);
                        assert_eq!(detail.name, text_bytes("nodes"));
                        let (mut x, mut w, mut work) = ([lit::<$t>(0.0); 3], [lit::<$t>(0.0); 3], [lit::<$t>(0.0); 3]);
                        assert_eq!(c(null_mut(), w.as_mut_ptr(), work.as_mut_ptr(), 3, &mut detail), 6);
                        assert_eq!(detail, blank(6));
                        assert_eq!(c(x.as_mut_ptr(), null_mut(), work.as_mut_ptr(), 3, &mut detail), 6);
                        if has_work { assert_eq!(c(x.as_mut_ptr(), w.as_mut_ptr(), null_mut(), 3, &mut detail), 6); }
                    }
                    let (mut x, mut w, mut work) = ([lit::<$t>(0.0); 5], [lit::<$t>(0.0); 5], [lit::<$t>(0.0); 5]);
                    let (mut a, mut b) = ([lit::<$t>(0.0); 5], [lit::<$t>(0.0); 5]);
                    ricemath_orthopoly::recurrence::recurrence_table(Family::Legendre, &mut a, &mut b).unwrap();
                    let (mut ex, mut ew, mut scratch) = (x, w, work);
                    assert_eq!($from(a.as_ptr(), b.as_ptr(), x.as_mut_ptr(), w.as_mut_ptr(), work.as_mut_ptr(), 5, &mut detail), 0);
                    ricemath_orthopoly::golub_welsch::gauss_from_recurrence(&a, &b, &mut ex, &mut ew, &mut scratch).unwrap();
                    for k in 0..5 { assert_eq!((x[k].to_bits(), w[k].to_bits()), (ex[k].to_bits(), ew[k].to_bits())); }
                    b[1] = 0.0;
                    assert_eq!($from(a.as_ptr(), b.as_ptr(), x.as_mut_ptr(), w.as_mut_ptr(), work.as_mut_ptr(), 5, &mut detail), 1);
                    assert_eq!(detail.name, text_bytes("beta"));
                    assert_eq!($from(core::ptr::null(), core::ptr::null(), null_mut(), null_mut(), null_mut(), 0, &mut detail), 4);
                    assert_eq!(detail.name, text_bytes("nodes"));
                    assert_eq!($from(a.as_ptr(), b.as_ptr(), null_mut(), w.as_mut_ptr(), work.as_mut_ptr(), 3, &mut detail), 6);
                    for missing in 0..5 {
                        let inputs = [a.as_ptr(), b.as_ptr()];
                        let outputs = [x.as_mut_ptr(), w.as_mut_ptr(), work.as_mut_ptr()];
                        assert_eq!($from(if missing == 0 { core::ptr::null() } else { inputs[0] }, if missing == 1 { core::ptr::null() } else { inputs[1] }, if missing == 2 { null_mut() } else { outputs[0] }, if missing == 3 { null_mut() } else { outputs[1] }, if missing == 4 { null_mut() } else { outputs[2] }, 3, &mut detail), 6);
                        assert_eq!(detail, blank(6));
                    }
                    assert_eq!($lobatto(x.as_mut_ptr(), w.as_mut_ptr(), 1, &mut detail), 1);
                    assert_eq!(detail.name, text_bytes("nodes"));
                    assert_eq!($laguerre(-1.0, x.as_mut_ptr(), w.as_mut_ptr(), work.as_mut_ptr(), 5, &mut detail), 1);
                    assert_eq!(detail.name, text_bytes("alpha"));
                    $(
                        let nodes = [lit::<$t>(-1.0), 1.0];
                        let mut weights = [lit::<$t>(1.0); 2];
                        let (mut a, mut b, mut work) = ([lit::<$t>(0.0); 3], [lit::<$t>(0.0); 3], [lit::<$t>(0.0); 4]);
                        let (mut ea, mut eb, mut scratch) = (a, b, work);
                        assert_eq!($discrete(nodes.as_ptr(), weights.as_ptr(), 2, a.as_mut_ptr(), b.as_mut_ptr(), 2, work.as_mut_ptr(), &mut detail), 0);
                        ricemath_orthopoly::discrete::$method(&nodes, &weights, &mut ea[..2], &mut eb[..2], &mut scratch).unwrap();
                        for k in 0..2 { assert_eq!((a[k].to_bits(), b[k].to_bits()), (ea[k].to_bits(), eb[k].to_bits())); }
                        for m in [0, 3] {
                            assert_eq!($discrete(nodes.as_ptr(), weights.as_ptr(), 2, a.as_mut_ptr(), b.as_mut_ptr(), m, work.as_mut_ptr(), &mut detail), 3);
                            assert_eq!((detail.name, detail.value, detail.limit), (text_bytes("alpha"), m as u64, 2));
                        }
                        assert_eq!($discrete(nodes.as_ptr(), weights.as_ptr(), 2, a.as_mut_ptr(), b.as_mut_ptr(), 2, work.as_mut_ptr(), null_mut()), 0);
                        assert_eq!($discrete(core::ptr::null(), core::ptr::null(), 0, null_mut(), null_mut(), 0, null_mut(), &mut detail), 4);
                        assert_eq!(detail.name, text_bytes("nodes"));
                        assert_eq!($discrete(nodes.as_ptr(), weights.as_ptr(), 2, null_mut(), null_mut(), 0, work.as_mut_ptr(), &mut detail), 3);
                        for missing in 0..5 {
                            assert_eq!($discrete(if missing == 0 { core::ptr::null() } else { nodes.as_ptr() }, if missing == 1 { core::ptr::null() } else { weights.as_ptr() }, 2, if missing == 2 { null_mut() } else { a.as_mut_ptr() }, if missing == 3 { null_mut() } else { b.as_mut_ptr() }, 2, if missing == 4 { null_mut() } else { work.as_mut_ptr() }, &mut detail), 6);
                            assert_eq!(detail, blank(6));
                        }
                        weights[0] = 0.0;
                        assert_eq!($discrete(nodes.as_ptr(), weights.as_ptr(), 2, a.as_mut_ptr(), b.as_mut_ptr(), 2, work.as_mut_ptr(), &mut detail), 1);
                        assert_eq!(detail.name, text_bytes("weights"));
                        assert_eq!($discrete(core::ptr::null(), core::ptr::null(), usize::MAX, null_mut(), null_mut(), 1, null_mut(), &mut detail), 2);
                        assert_eq!((detail.name, detail.value, detail.limit), (text_bytes("nodes"), usize::MAX as u64, MAX_ORDER as u64));
                    )*
                }
            }
        };
    }
    check_rules!(rules_f64, f64, rm_orthopoly_gauss_from_recurrence, rm_orthopoly_gauss_lobatto_legendre, rm_orthopoly_gauss_gen_laguerre;
        stieltjes => rm_orthopoly_stieltjes; lanczos => rm_orthopoly_lanczos; @rules
        gauss_legendre, gauss_legendre, rm_orthopoly_gauss_legendre, (), ();
        gauss_chebyshev, gauss_chebyshev_t, rm_orthopoly_gauss_chebyshev_t, (), ();
        gauss_chebyshev, gauss_chebyshev_u, rm_orthopoly_gauss_chebyshev_u, (), ();
        gauss_lobatto, gauss_lobatto_legendre, rm_orthopoly_gauss_lobatto_legendre, (), ();
        gauss_lobatto, gauss_radau_legendre, rm_orthopoly_gauss_radau_legendre, (), ();
        gauss_classical, gauss_hermite, rm_orthopoly_gauss_hermite, (), (work);
        gauss_classical, gauss_hermite_e, rm_orthopoly_gauss_hermite_e, (), (work);
        gauss_classical, gauss_laguerre, rm_orthopoly_gauss_laguerre, (), (work);
        gauss_classical, gauss_gen_laguerre, rm_orthopoly_gauss_gen_laguerre, (0.5), (work);
        gauss_classical, gauss_gegenbauer, rm_orthopoly_gauss_gegenbauer, (0.75), (work);
        gauss_classical, gauss_jacobi, rm_orthopoly_gauss_jacobi, (0.5, -0.25), (work);
    );
    check_rules!(rules_f32, f32, rm_orthopoly_gauss_from_recurrence_f32, rm_orthopoly_gauss_lobatto_legendre_f32, rm_orthopoly_gauss_gen_laguerre_f32;
        stieltjes => rm_orthopoly_stieltjes_f32; lanczos => rm_orthopoly_lanczos_f32; @rules
        gauss_legendre, gauss_legendre, rm_orthopoly_gauss_legendre_f32, (), ();
        gauss_chebyshev, gauss_chebyshev_t, rm_orthopoly_gauss_chebyshev_t_f32, (), ();
        gauss_chebyshev, gauss_chebyshev_u, rm_orthopoly_gauss_chebyshev_u_f32, (), ();
        gauss_lobatto, gauss_lobatto_legendre, rm_orthopoly_gauss_lobatto_legendre_f32, (), ();
        gauss_lobatto, gauss_radau_legendre, rm_orthopoly_gauss_radau_legendre_f32, (), ();
        gauss_classical, gauss_hermite, rm_orthopoly_gauss_hermite_f32, (), (work);
        gauss_classical, gauss_hermite_e, rm_orthopoly_gauss_hermite_e_f32, (), (work);
        gauss_classical, gauss_laguerre, rm_orthopoly_gauss_laguerre_f32, (), (work);
        gauss_classical, gauss_gen_laguerre, rm_orthopoly_gauss_gen_laguerre_f32, (0.5), (work);
        gauss_classical, gauss_gegenbauer, rm_orthopoly_gauss_gegenbauer_f32, (0.75), (work);
        gauss_classical, gauss_jacobi, rm_orthopoly_gauss_jacobi_f32, (0.5, -0.25), (work);
    );
    macro_rules! check {
        ($t:ty; $($module:ident, $p:ident, $d:ident, $a:ident => $fp:ident, $fd:ident, $fa:ident;)*) => {
            #[test]
            fn evaluations_and_errors() {
                $({
                use ricemath_orthopoly::$module::{$p, $d, $a};
                let mut detail = blank(99);
                let (mut value, mut derivative) = (lit::<$t>(17.0), lit::<$t>(19.0));
                // SAFETY: all pointers below are null or refer to distinct live local storage.
                unsafe {
                    for n in [0, 1, 5, 20] {
                        for x in [lit::<$t>(-0.75), lit::<$t>(0.3), lit::<$t>(2.5)] {
                            assert_eq!($fp(n, x, &mut value, &mut detail), 0);
                            assert_eq!(value.to_bits(), $p(n, x).unwrap().to_bits());
                            assert_eq!(detail, blank(0));
                            assert_eq!($fd(n, x, &mut value, &mut derivative, &mut detail), 0);
                            let (v, d) = $d(n, x).unwrap();
                            assert_eq!((value.to_bits(), derivative.to_bits()), (v.to_bits(), d.to_bits()));
                            let (mut out, mut expected) = ([lit::<$t>(0.0); 21], [lit::<$t>(0.0); 21]);
                            assert_eq!($fa(x, out.as_mut_ptr(), n + 1, &mut detail), 0);
                            $a(x, &mut expected[..=n]).unwrap();
                            for k in 0..=n { assert_eq!(out[k].to_bits(), expected[k].to_bits()); }
                            let mut without = lit::<$t>(0.0);
                            assert_eq!($fp(n, x, &mut without, null_mut()), 0);
                            assert_eq!(without.to_bits(), value.to_bits());
                            assert_eq!($fd(n, x, &mut value, &mut derivative, null_mut()), 0);
                            assert_eq!((value.to_bits(), derivative.to_bits()), (v.to_bits(), d.to_bits()));
                            assert_eq!($fa(x, out.as_mut_ptr(), n + 1, null_mut()), 0);
                            for k in 0..=n { assert_eq!(out[k].to_bits(), expected[k].to_bits()); }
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
                    derivative = 19.0;
                    assert_eq!($fp(1, <$t>::NAN, &mut value, &mut detail), 1);
                    assert_eq!(detail.name, text_bytes("x"));
                    assert_eq!(detail.reason, text_bytes("must be finite"));
                    assert_eq!(value, 17.0);
                    assert_eq!($fp(1, <$t>::NAN, &mut value, null_mut()), 1);
                    assert_eq!($fd(1, <$t>::NAN, &mut value, &mut derivative, &mut detail), 1);
                    assert_eq!(value, 17.0);
                    assert_eq!(derivative, 19.0);
                    assert_eq!($fp(MAX_ORDER + 1, 0.3, &mut value, &mut detail), 2);
                    assert_eq!(detail.name, text_bytes("n"));
                    assert_eq!(detail.value, (MAX_ORDER + 1) as u64);
                    assert_eq!(detail.limit, MAX_ORDER as u64);
                }
                })*
            }
        };
    }
    macro_rules! check_parameterized {
        ($t:ty; $fc:ident, $fs:ident, $fy:ident, $rc:ident, $rt:ident;
         $($module:ident, $p:ident, $d:ident, $a:ident, ($($param:expr),+) => $fp:ident, $fd:ident, $fa:ident;)*
         @series: $($series:ident => $sum:ident;)*) => {
            #[test]
            fn parameterized_evaluations() {
                let (mut v, mut d, mut detail) = (lit::<$t>(17.0), lit::<$t>(19.0), blank(99));
                // SAFETY: pointers are null or refer to distinct live storage of the stated length.
                unsafe { $(
                    for n in [0, 1, 5, 20] {
                        for x in [lit::<$t>(-0.75), lit::<$t>(0.3), lit::<$t>(2.5)] {
                            assert_eq!($fp(n, $($param,)+ x, &mut v, &mut detail), 0);
                            assert_eq!(v.to_bits(), ricemath_orthopoly::$module::$p(n, $($param,)+ x).unwrap().to_bits());
                            assert_eq!(detail, blank(0));
                            assert_eq!($fd(n, $($param,)+ x, &mut v, &mut d, null_mut()), 0);
                            let (ev, ed) = ricemath_orthopoly::$module::$d(n, $($param,)+ x).unwrap();
                            assert_eq!((v.to_bits(), d.to_bits()), (ev.to_bits(), ed.to_bits()));
                            let (mut out, mut expected) = ([lit::<$t>(0.0); 21], [lit::<$t>(0.0); 21]);
                            assert_eq!($fa($($param,)+ x, out.as_mut_ptr(), n + 1, &mut detail), 0);
                            ricemath_orthopoly::$module::$a($($param,)+ x, &mut expected[..=n]).unwrap();
                            for k in 0..=n { assert_eq!(out[k].to_bits(), expected[k].to_bits()); }
                        }
                    }
                    assert_eq!($fp(1, $($param,)+ 0.3, null_mut(), &mut detail), 6);
                    assert_eq!(detail, blank(6));
                    assert_eq!($fd(1, $($param,)+ 0.3, null_mut(), &mut d, &mut detail), 6);
                    assert_eq!($fd(1, $($param,)+ 0.3, &mut v, null_mut(), &mut detail), 6);
                    assert_eq!($fa($($param,)+ 0.3, null_mut(), 0, &mut detail), 4);
                    assert_eq!(detail.name, text_bytes("out"));
                    assert_eq!($fa($($param,)+ 0.3, null_mut(), 3, &mut detail), 6);
                    v = 17.0; d = 19.0;
                    assert_eq!($fd(1, $($param,)+ <$t>::NAN, &mut v, &mut d, &mut detail), 1);
                    assert_eq!((v, d), (17.0, 19.0));
                )* }
            }
            #[test]
            fn family_recurrence_and_series() {
                use ricemath_orthopoly::{Family, recurrence::{recurrence_coefficients, recurrence_table}, series};
                let (mut v, mut d, mut sym, mut detail) = (lit::<$t>(17.0), lit::<$t>(19.0), 23, blank(99));
                let families = [Family::Legendre, Family::ChebyshevT, Family::ChebyshevU,
                    Family::HermiteH, Family::HermiteHe, Family::Laguerre { alpha: lit::<$t>(0.5) },
                    Family::Gegenbauer { lambda: lit::<$t>(0.5) }, Family::Jacobi { alpha: lit::<$t>(0.5), beta: lit::<$t>(-0.25) }];
                let codes = [RM_ORTHOPOLY_FAMILY_LEGENDRE, RM_ORTHOPOLY_FAMILY_CHEBYSHEV_T,
                    RM_ORTHOPOLY_FAMILY_CHEBYSHEV_U, RM_ORTHOPOLY_FAMILY_HERMITE_H, RM_ORTHOPOLY_FAMILY_HERMITE_HE,
                    RM_ORTHOPOLY_FAMILY_LAGUERRE, RM_ORTHOPOLY_FAMILY_GEGENBAUER, RM_ORTHOPOLY_FAMILY_JACOBI];
                // SAFETY: pointers are null or refer to distinct live storage of the stated length.
                unsafe {
                    for (code, f) in families.into_iter().enumerate() {
                        assert_eq!(codes[code], i32::try_from(code).unwrap());
                        let code = i32::try_from(code).unwrap();
                        assert_eq!($fc(code, 0.5, -0.25, &mut detail), 0);
                        assert_eq!(f.check(), Ok(()));
                        assert_eq!(detail, blank(0));
                        assert_eq!($fs(code, 0.5, -0.25, &mut v, &mut d), 0);
                        let (lo, hi) = f.support();
                        assert_eq!((v.to_bits(), d.to_bits()), (lo.to_bits(), hi.to_bits()));
                        assert_eq!($fy(code, 0.5, -0.25, &mut sym), 0);
                        assert_eq!(sym, i32::from(f.is_symmetric()));
                        for k in [0, 1, 2, 10] {
                            assert_eq!($rc(code, 0.5, -0.25, k, &mut v, &mut d, &mut detail), 0);
                            let (a, b) = recurrence_coefficients(f, k).unwrap();
                            assert_eq!((v.to_bits(), d.to_bits()), (a.to_bits(), b.to_bits()));
                        }
                        let (mut a, mut b, mut ea, mut eb) = ([lit::<$t>(0.0); 8], [lit::<$t>(0.0); 8], [lit::<$t>(0.0); 8], [lit::<$t>(0.0); 8]);
                        assert_eq!($rt(code, 0.5, -0.25, a.as_mut_ptr(), b.as_mut_ptr(), 8, &mut detail), 0);
                        recurrence_table(f, &mut ea, &mut eb).unwrap();
                        for k in 0..8 { assert_eq!((a[k].to_bits(), b[k].to_bits()), (ea[k].to_bits(), eb[k].to_bits())); }
                    }
                    for code in [8, -1] {
                        v = 17.0; d = 19.0; sym = 23;
                        assert_eq!($fc(code, 0.5, -0.25, &mut detail), 9);
                        assert_eq!(detail, blank(9));
                        assert_eq!($fs(code, 0.5, -0.25, &mut v, &mut d), 9);
                        assert_eq!($fy(code, 0.5, -0.25, &mut sym), 9);
                        assert_eq!($rc(code, 0.5, -0.25, 0, &mut v, &mut d, &mut detail), 9);
                        assert_eq!(detail, blank(9));
                        let (mut a, mut b) = ([lit::<$t>(17.0); 4], [lit::<$t>(19.0); 4]);
                        assert_eq!($rt(code, 0.5, -0.25, a.as_mut_ptr(), b.as_mut_ptr(), 4, &mut detail), 9);
                        assert_eq!(detail, blank(9));
                        assert_eq!((a, b), ([17.0; 4], [19.0; 4]));
                        assert_eq!((v, d, sym), (17.0, 19.0, 23));
                    }
                    for code in 0..5 {
                        assert_eq!($fc(code, <$t>::NAN, <$t>::INFINITY, null_mut()), 0);
                    }
                    v = 17.0; d = 19.0;
                    assert_eq!($fc(6, 0.0, 0.0, &mut detail), 1);
                    assert_eq!(detail.name, text_bytes("lambda"));
                    assert_eq!($rc(7, 0.5, -1.0, 0, &mut v, &mut d, &mut detail), 1);
                    assert_eq!(detail.name, text_bytes("beta"));
                    assert_eq!((v, d), (17.0, 19.0));
                    assert_eq!($fs(5, <$t>::NAN, 0.0, &mut v, &mut d), 0);
                    assert_eq!((v, d), (0.0, <$t>::INFINITY));
                    assert_eq!($fy(7, 2.0, 2.0, &mut sym), 0); assert_eq!(sym, 1);
                    assert_eq!($fy(7, 0.5, -0.5, &mut sym), 0); assert_eq!(sym, 0);
                    assert_eq!($fs(0, 0.0, 0.0, null_mut(), &mut d), 6);
                    assert_eq!($fs(0, 0.0, 0.0, &mut v, null_mut()), 6);
                    assert_eq!($fy(0, 0.0, 0.0, null_mut()), 6);
                    assert_eq!($rc(0, 0.0, 0.0, 0, null_mut(), &mut d, &mut detail), 6);
                    assert_eq!($rc(0, 0.0, 0.0, 0, &mut v, null_mut(), &mut detail), 6);
                    let mut array = [lit::<$t>(0.0); 4];
                    assert_eq!($rt(0, 0.0, 0.0, null_mut(), array.as_mut_ptr(), 4, &mut detail), 6);
                    assert_eq!($rt(0, 0.0, 0.0, array.as_mut_ptr(), null_mut(), 4, &mut detail), 6);
                    assert_eq!($rt(0, 0.0, 0.0, null_mut(), null_mut(), 0, &mut detail), 4);
                    assert_eq!(detail.name, text_bytes("alpha"));
                    $(
                        let coeffs = [lit::<$t>(1.0), 2.0, 3.0];
                        assert_eq!($sum(coeffs.as_ptr(), 3, 0.5, &mut v, &mut detail), 0);
                        assert_eq!(v.to_bits(), series::$series(&coeffs, 0.5).unwrap().to_bits());
                        assert_eq!($sum(core::ptr::null(), 0, 0.5, &mut v, &mut detail), 4);
                        assert_eq!(detail.name, text_bytes("coeffs"));
                        assert_eq!($sum(core::ptr::null(), 3, 0.5, &mut v, &mut detail), 6);
                        assert_eq!($sum(coeffs.as_ptr(), 3, 0.5, null_mut(), &mut detail), 6);
                        v = 17.0;
                        assert_eq!($sum(coeffs.as_ptr(), 3, <$t>::NAN, &mut v, &mut detail), 1);
                        assert_eq!(v, 17.0);
                    )*
                }
            }
        };
    }
    mod f64_tests {
        use super::*;
        check_parameterized!(f64; rm_orthopoly_family_check, rm_orthopoly_family_support, rm_orthopoly_family_is_symmetric, rm_orthopoly_recurrence_coefficients, rm_orthopoly_recurrence_table;
            laguerre, gen_laguerre_l, gen_laguerre_l_with_derivative, gen_laguerre_l_all, (0.5) => rm_orthopoly_gen_laguerre_l, rm_orthopoly_gen_laguerre_l_with_derivative, rm_orthopoly_gen_laguerre_l_all;
            gegenbauer, gegenbauer_c, gegenbauer_c_with_derivative, gegenbauer_c_all, (0.75) => rm_orthopoly_gegenbauer_c, rm_orthopoly_gegenbauer_c_with_derivative, rm_orthopoly_gegenbauer_c_all;
            jacobi, jacobi_p, jacobi_p_with_derivative, jacobi_p_all, (0.5, -0.25) => rm_orthopoly_jacobi_p, rm_orthopoly_jacobi_p_with_derivative, rm_orthopoly_jacobi_p_all;
            @series: chebyshev_series => rm_orthopoly_chebyshev_series; legendre_series => rm_orthopoly_legendre_series;
        );
        #[test]
        fn parameter_errors() {
            let (mut v, mut detail) = (17.0_f64, blank(99));
            {
                assert_eq!(
                    call!(rm_orthopoly_gegenbauer_c(
                        1,
                        0.0,
                        0.3,
                        &raw mut v,
                        &raw mut detail
                    )),
                    1
                );
                assert_eq!(detail.name, text_bytes("lambda"));
                assert_eq!(
                    detail.reason,
                    text_bytes("must be finite, greater than -1/2 and not 0")
                );
                assert_eq!(
                    call!(rm_orthopoly_jacobi_p(
                        1,
                        0.5,
                        -1.0,
                        0.3,
                        &raw mut v,
                        &raw mut detail
                    )),
                    1
                );
                assert_eq!(detail.name, text_bytes("beta"));
            }
            assert_eq!(v, 17.0);
        }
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
        check_parameterized!(f32; rm_orthopoly_family_check_f32, rm_orthopoly_family_support_f32, rm_orthopoly_family_is_symmetric_f32, rm_orthopoly_recurrence_coefficients_f32, rm_orthopoly_recurrence_table_f32;
            laguerre, gen_laguerre_l, gen_laguerre_l_with_derivative, gen_laguerre_l_all, (0.5) => rm_orthopoly_gen_laguerre_l_f32, rm_orthopoly_gen_laguerre_l_with_derivative_f32, rm_orthopoly_gen_laguerre_l_all_f32;
            gegenbauer, gegenbauer_c, gegenbauer_c_with_derivative, gegenbauer_c_all, (0.75) => rm_orthopoly_gegenbauer_c_f32, rm_orthopoly_gegenbauer_c_with_derivative_f32, rm_orthopoly_gegenbauer_c_all_f32;
            jacobi, jacobi_p, jacobi_p_with_derivative, jacobi_p_all, (0.5, -0.25) => rm_orthopoly_jacobi_p_f32, rm_orthopoly_jacobi_p_with_derivative_f32, rm_orthopoly_jacobi_p_all_f32;
            @series: chebyshev_series => rm_orthopoly_chebyshev_series_f32; legendre_series => rm_orthopoly_legendre_series_f32;
        );
        #[test]
        fn parameter_errors() {
            let (mut v, mut detail) = (17.0_f32, blank(99));
            {
                assert_eq!(
                    call!(rm_orthopoly_gegenbauer_c_f32(
                        1,
                        0.0,
                        0.3,
                        &raw mut v,
                        &raw mut detail
                    )),
                    1
                );
                assert_eq!(detail.name, text_bytes("lambda"));
                assert_eq!(
                    detail.reason,
                    text_bytes("must be finite, greater than -1/2 and not 0")
                );
                assert_eq!(
                    call!(rm_orthopoly_jacobi_p_f32(
                        1,
                        0.5,
                        -1.0,
                        0.3,
                        &raw mut v,
                        &raw mut detail
                    )),
                    1
                );
                assert_eq!(detail.name, text_bytes("beta"));
            }
            assert_eq!(v, 17.0);
        }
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
        .chain([(99, &"unknown")])
        {
            let code = i32::try_from(status).unwrap();
            // SAFETY: status_name returns a static nul-terminated string.
            let text = unsafe { CStr::from_ptr(rm_orthopoly_status_name(code)) };
            assert_eq!(text.to_str().unwrap(), *name);
        }
        // SAFETY: metadata exports return static nul-terminated strings.
        unsafe {
            assert_eq!(
                CStr::from_ptr(rm_orthopoly_version()).to_str().unwrap(),
                ricemath_orthopoly::VERSION
            );
        }
        assert_eq!(rm_orthopoly_max_order(), 1_048_576);
        assert_eq!(size_of::<RmOrthopolyError>(), 104);
        assert_eq!(core::mem::offset_of!(RmOrthopolyError, value), 0);
        assert_eq!(core::mem::offset_of!(RmOrthopolyError, limit), 8);
        assert_eq!(core::mem::offset_of!(RmOrthopolyError, status), 16);
        assert_eq!(core::mem::offset_of!(RmOrthopolyError, name), 20);
        assert_eq!(core::mem::offset_of!(RmOrthopolyError, reason), 40);
        let bytes = text_bytes::<20>("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa");
        assert_eq!(&bytes[..19], &[c_char::from_ne_bytes(*b"a"); 19]);
        assert_eq!(bytes[19], 0);
    }
}
