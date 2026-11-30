//! WebAssembly C ABI over `ricemath-orthopoly-capi`, with no host imports.
//!
//! Routine codes: 0 Legendre P, 1 Chebyshev T, 2 Chebyshev U, 3 Hermite H,
//! 4 Hermite He, 5 Laguerre L, 6 generalized Laguerre (a = alpha),
//! 7 Gegenbauer (a = lambda), 8 Jacobi (a = alpha, b = beta).
//! Family codes: 0 Legendre, 1 Chebyshev T, 2 Chebyshev U, 3 Hermite H,
//! 4 Hermite He, 5 Laguerre (a = alpha), 6 Gegenbauer (a = lambda),
//! 7 Jacobi (a = alpha, b = beta). Series kinds: 0 Chebyshev, 1 Legendre.
//! Gauss rules: 0 Legendre, 1 Chebyshev T, 2 Chebyshev U, 3 Lobatto Legendre,
//! 4 Radau Legendre, 5 Hermite, 6 Hermite E, 7 Laguerre,
//! 8 generalized Laguerre (a = alpha), 9 Gegenbauer (a = lambda),
//! 10 Jacobi (a = alpha, b = beta). Discrete methods: 0 Stieltjes, 1 Lanczos.
//!
//! Each instance is for one thread; serialize all calls and buffer access.
//! Scalar results occupy slots 0 (value, sum, symmetry) and 1 (derivative),
//! or both slots (support endpoints, recurrence alpha and beta). Only success
//! changes scalar results; each routine replaces the shared error record.
//! Array contents on error follow the C API contract. Unknown selectors return
//! 100 and clear all error fields except status, without calling the C API.
//! A Rust panic in WebAssembly is a trap: JavaScript receives a
//! `WebAssembly.RuntimeError`. Allocation uses alignment 8 and a matching free.
use core::{cell::UnsafeCell, ffi::c_char};
use ricemath_orthopoly_capi::{self as capi, RmOrthopolyError};
use std::alloc::{Layout, alloc, dealloc};
/// Unrecognized routine, series kind, quadrature rule or discrete method.
pub const RM_ORTHOPOLY_WASM_UNKNOWN_ROUTINE: i32 = 100;
const fn blank(status: i32) -> RmOrthopolyError {
    RmOrthopolyError {
        value: 0,
        limit: 0,
        status,
        name: [0; 20],
        reason: [0; 64],
    }
}
struct Buffers {
    wide: UnsafeCell<[f64; 2]>,
    narrow: UnsafeCell<[f32; 2]>,
    error: UnsafeCell<RmOrthopolyError>,
}
// SAFETY: callers serialize mutation and access under the single-thread instance contract.
unsafe impl Sync for Buffers {}
static BUFFERS: Buffers = Buffers {
    wide: UnsafeCell::new([0.0; 2]),
    narrow: UnsafeCell::new([0.0; 2]),
    error: UnsafeCell::new(blank(0)),
};
/// Allocates bytes with alignment 8; zero, invalid size or allocation failure returns null.
#[unsafe(no_mangle)]
pub extern "C" fn rm_orthopoly_wasm_alloc(bytes: usize) -> *mut u8 {
    if bytes == 0 {
        return core::ptr::null_mut();
    }
    let Ok(layout) = Layout::from_size_align(bytes, 8) else {
        return core::ptr::null_mut();
    };
    // SAFETY: layout is valid and has nonzero size.
    unsafe { alloc(layout) }
}
/// Frees an allocation; null or zero bytes is a no-op.
/// # Safety
/// The pointer and byte count must match a live allocation from this module.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orthopoly_wasm_free(ptr: *mut u8, bytes: usize) {
    if ptr.is_null() || bytes == 0 {
        return;
    }
    if let Ok(layout) = Layout::from_size_align(bytes, 8) {
        // SAFETY: the caller supplies the matching live allocation and layout.
        unsafe { dealloc(ptr, layout) };
    }
}
/// Returns the f64 result buffer address; access must be serialized with routine calls.
#[unsafe(no_mangle)]
pub extern "C" fn rm_orthopoly_wasm_result_ptr() -> *const f64 {
    BUFFERS.wide.get().cast()
}
/// Returns the f32 result buffer address; access must be serialized with routine calls.
#[unsafe(no_mangle)]
pub extern "C" fn rm_orthopoly_wasm_result_ptr_f32() -> *const f32 {
    BUFFERS.narrow.get().cast()
}
/// Returns the shared error address; access must be serialized with routine calls.
#[unsafe(no_mangle)]
pub extern "C" fn rm_orthopoly_wasm_error_ptr() -> *const RmOrthopolyError {
    BUFFERS.error.get()
}
/// Returns a static zero-terminated status name.
#[unsafe(no_mangle)]
pub extern "C" fn rm_orthopoly_wasm_status_name(status: i32) -> *const c_char {
    if status == 100 {
        c"unknown_routine".as_ptr()
    } else {
        capi::rm_orthopoly_status_name(status)
    }
}
/// Returns the static zero-terminated library version.
#[unsafe(no_mangle)]
pub extern "C" fn rm_orthopoly_wasm_version() -> *const c_char {
    capi::rm_orthopoly_version()
}
/// Returns the maximum supported order.
#[unsafe(no_mangle)]
pub extern "C" fn rm_orthopoly_wasm_max_order() -> usize {
    capi::rm_orthopoly_max_order()
}
macro_rules! exports {
    ($t:ty, $field:ident, $c:ident; $v:ident, $d:ident, $all:ident, $check:ident, $support:ident, $sym:ident, $rc:ident, $rt:ident, $series:ident, $gauss:ident, $from:ident, $discrete:ident) => {
        /// Dispatches value; returns a C API status or 100 for an unknown selector.
        /// # Safety
        /// Serialize calls and buffer reads. Arrays must satisfy the C API alignment,
        /// length and non-overlap rules, and must not overlap the static buffers.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $v(routine: u32, n: usize, a: $t, b: $t, x: $t) -> i32 {
            let detail = BUFFERS.error.get();
            let (mut v, mut d) = (0.0, 0.0);
            // SAFETY: local outputs are exclusive; caller guarantees array validity and serialization.
            unsafe {
                let status = match routine {
                    0 => $c::legendre_p(n, x, &mut v, detail),
                    1 => $c::chebyshev_t(n, x, &mut v, detail),
                    2 => $c::chebyshev_u(n, x, &mut v, detail),
                    3 => $c::hermite_h(n, x, &mut v, detail),
                    4 => $c::hermite_he(n, x, &mut v, detail),
                    5 => $c::laguerre_l(n, x, &mut v, detail),
                    6 => $c::gen_laguerre_l(n, a, x, &mut v, detail),
                    7 => $c::gegenbauer_c(n, a, x, &mut v, detail),
                    8 => $c::jacobi_p(n, a, b, x, &mut v, detail),
                    _ => {
                        detail.write(blank(RM_ORTHOPOLY_WASM_UNKNOWN_ROUTINE));
                        return RM_ORTHOPOLY_WASM_UNKNOWN_ROUTINE;
                    }
                };
                if status == 0 {
                    (*BUFFERS.$field.get())[0] = v;
                }
                status
            }
        }
        /// Dispatches value with derivative; returns a C API status or 100 for an unknown selector.
        /// # Safety
        /// Serialize calls and buffer reads. Arrays must satisfy the C API alignment,
        /// length and non-overlap rules, and must not overlap the static buffers.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $d(routine: u32, n: usize, a: $t, b: $t, x: $t) -> i32 {
            let detail = BUFFERS.error.get();
            let (mut v, mut d) = (0.0, 0.0);
            // SAFETY: local outputs are exclusive; caller guarantees array validity and serialization.
            unsafe {
                let status = match routine {
                    0 => $c::legendre_p_with_derivative(n, x, &mut v, &mut d, detail),
                    1 => $c::chebyshev_t_with_derivative(n, x, &mut v, &mut d, detail),
                    2 => $c::chebyshev_u_with_derivative(n, x, &mut v, &mut d, detail),
                    3 => $c::hermite_h_with_derivative(n, x, &mut v, &mut d, detail),
                    4 => $c::hermite_he_with_derivative(n, x, &mut v, &mut d, detail),
                    5 => $c::laguerre_l_with_derivative(n, x, &mut v, &mut d, detail),
                    6 => $c::gen_laguerre_l_with_derivative(n, a, x, &mut v, &mut d, detail),
                    7 => $c::gegenbauer_c_with_derivative(n, a, x, &mut v, &mut d, detail),
                    8 => $c::jacobi_p_with_derivative(n, a, b, x, &mut v, &mut d, detail),
                    _ => {
                        detail.write(blank(RM_ORTHOPOLY_WASM_UNKNOWN_ROUTINE));
                        return RM_ORTHOPOLY_WASM_UNKNOWN_ROUTINE;
                    }
                };
                if status == 0 {
                    *BUFFERS.$field.get() = [v, d];
                }
                status
            }
        }
        /// Dispatches value all; returns a C API status or 100 for an unknown selector.
        /// # Safety
        /// Serialize calls and buffer reads. Arrays must satisfy the C API alignment,
        /// length and non-overlap rules, and must not overlap the static buffers.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $all(
            routine: u32,
            a: $t,
            b: $t,
            x: $t,
            out: *mut $t,
            len: usize,
        ) -> i32 {
            let detail = BUFFERS.error.get();
            // SAFETY: local outputs are exclusive; caller guarantees array validity and serialization.
            unsafe {
                let status = match routine {
                    0 => $c::legendre_p_all(x, out, len, detail),
                    1 => $c::chebyshev_t_all(x, out, len, detail),
                    2 => $c::chebyshev_u_all(x, out, len, detail),
                    3 => $c::hermite_h_all(x, out, len, detail),
                    4 => $c::hermite_he_all(x, out, len, detail),
                    5 => $c::laguerre_l_all(x, out, len, detail),
                    6 => $c::gen_laguerre_l_all(a, x, out, len, detail),
                    7 => $c::gegenbauer_c_all(a, x, out, len, detail),
                    8 => $c::jacobi_p_all(a, b, x, out, len, detail),
                    _ => {
                        detail.write(blank(RM_ORTHOPOLY_WASM_UNKNOWN_ROUTINE));
                        return RM_ORTHOPOLY_WASM_UNKNOWN_ROUTINE;
                    }
                };
                status
            }
        }
        /// Dispatches family check; returns a C API status or 100 for an unknown selector.
        /// # Safety
        /// Serialize calls and buffer reads. Arrays must satisfy the C API alignment,
        /// length and non-overlap rules, and must not overlap the static buffers.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $check(family: i32, a: $t, b: $t) -> i32 {
            let detail = BUFFERS.error.get();
            // SAFETY: local outputs are exclusive; caller guarantees array validity and serialization.
            unsafe {
                let status = $c::family_check(family, a, b, detail);
                status
            }
        }
        /// Dispatches family support; returns a C API status or 100 for an unknown selector.
        /// # Safety
        /// Serialize calls and buffer reads. Arrays must satisfy the C API alignment,
        /// length and non-overlap rules, and must not overlap the static buffers.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $support(family: i32, a: $t, b: $t) -> i32 {
            let detail = BUFFERS.error.get();
            let (mut v, mut d) = (0.0, 0.0);
            // SAFETY: local outputs are exclusive; caller guarantees array validity and serialization.
            unsafe {
                let status = $c::family_support(family, a, b, &mut v, &mut d);
                detail.write(blank(status));
                if status == 0 {
                    *BUFFERS.$field.get() = [v, d];
                }
                status
            }
        }
        /// Dispatches family is symmetric; returns a C API status or 100 for an unknown selector.
        /// # Safety
        /// Serialize calls and buffer reads. Arrays must satisfy the C API alignment,
        /// length and non-overlap rules, and must not overlap the static buffers.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $sym(family: i32, a: $t, b: $t) -> i32 {
            let detail = BUFFERS.error.get();
            let mut v = 0;
            // SAFETY: local outputs are exclusive; caller guarantees array validity and serialization.
            unsafe {
                let status = $c::family_is_symmetric(family, a, b, &mut v);
                detail.write(blank(status));
                if status == 0 {
                    (*BUFFERS.$field.get())[0] = v as $t;
                }
                status
            }
        }
        /// Dispatches recurrence coefficients; returns a C API status or 100 for an unknown selector.
        /// # Safety
        /// Serialize calls and buffer reads. Arrays must satisfy the C API alignment,
        /// length and non-overlap rules, and must not overlap the static buffers.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $rc(family: i32, a: $t, b: $t, k: usize) -> i32 {
            let detail = BUFFERS.error.get();
            let (mut v, mut d) = (0.0, 0.0);
            // SAFETY: local outputs are exclusive; caller guarantees array validity and serialization.
            unsafe {
                let status = $c::recurrence_coefficients(family, a, b, k, &mut v, &mut d, detail);
                if status == 0 {
                    *BUFFERS.$field.get() = [v, d];
                }
                status
            }
        }
        /// Dispatches recurrence table; returns a C API status or 100 for an unknown selector.
        /// # Safety
        /// Serialize calls and buffer reads. Arrays must satisfy the C API alignment,
        /// length and non-overlap rules, and must not overlap the static buffers.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $rt(
            family: i32,
            a: $t,
            b: $t,
            alpha: *mut $t,
            beta: *mut $t,
            len: usize,
        ) -> i32 {
            let detail = BUFFERS.error.get();
            // SAFETY: local outputs are exclusive; caller guarantees array validity and serialization.
            unsafe {
                let status = $c::recurrence_table(family, a, b, alpha, beta, len, detail);
                status
            }
        }
        /// Dispatches series; returns a C API status or 100 for an unknown selector.
        /// # Safety
        /// Serialize calls and buffer reads. Arrays must satisfy the C API alignment,
        /// length and non-overlap rules, and must not overlap the static buffers.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $series(kind: u32, coeffs: *const $t, len: usize, x: $t) -> i32 {
            let detail = BUFFERS.error.get();
            let mut v = 0.0;
            // SAFETY: local outputs are exclusive; caller guarantees array validity and serialization.
            unsafe {
                let status = match kind {
                    0 => $c::chebyshev_series(coeffs, len, x, &mut v, detail),
                    1 => $c::legendre_series(coeffs, len, x, &mut v, detail),
                    _ => {
                        detail.write(blank(RM_ORTHOPOLY_WASM_UNKNOWN_ROUTINE));
                        return RM_ORTHOPOLY_WASM_UNKNOWN_ROUTINE;
                    }
                };
                if status == 0 {
                    (*BUFFERS.$field.get())[0] = v;
                }
                status
            }
        }
        /// Dispatches gauss; returns a C API status or 100 for an unknown selector.
        /// # Safety
        /// Serialize calls and buffer reads. Arrays must satisfy the C API alignment,
        /// length and non-overlap rules, and must not overlap the static buffers.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $gauss(
            rule: u32,
            a: $t,
            b: $t,
            nodes: *mut $t,
            weights: *mut $t,
            work: *mut $t,
            n: usize,
        ) -> i32 {
            let detail = BUFFERS.error.get();
            // SAFETY: local outputs are exclusive; caller guarantees array validity and serialization.
            unsafe {
                let status = match rule {
                    0 => $c::gauss_legendre(nodes, weights, n, detail),
                    1 => $c::gauss_chebyshev_t(nodes, weights, n, detail),
                    2 => $c::gauss_chebyshev_u(nodes, weights, n, detail),
                    3 => $c::gauss_lobatto_legendre(nodes, weights, n, detail),
                    4 => $c::gauss_radau_legendre(nodes, weights, n, detail),
                    5 => $c::gauss_hermite(nodes, weights, work, n, detail),
                    6 => $c::gauss_hermite_e(nodes, weights, work, n, detail),
                    7 => $c::gauss_laguerre(nodes, weights, work, n, detail),
                    8 => $c::gauss_gen_laguerre(a, nodes, weights, work, n, detail),
                    9 => $c::gauss_gegenbauer(a, nodes, weights, work, n, detail),
                    10 => $c::gauss_jacobi(a, b, nodes, weights, work, n, detail),
                    _ => {
                        detail.write(blank(RM_ORTHOPOLY_WASM_UNKNOWN_ROUTINE));
                        return RM_ORTHOPOLY_WASM_UNKNOWN_ROUTINE;
                    }
                };
                status
            }
        }
        /// Dispatches gauss from recurrence; returns a C API status or 100 for an unknown selector.
        /// # Safety
        /// Serialize calls and buffer reads. Arrays must satisfy the C API alignment,
        /// length and non-overlap rules, and must not overlap the static buffers.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $from(
            alpha: *const $t,
            beta: *const $t,
            nodes: *mut $t,
            weights: *mut $t,
            work: *mut $t,
            n: usize,
        ) -> i32 {
            let detail = BUFFERS.error.get();
            // SAFETY: local outputs are exclusive; caller guarantees array validity and serialization.
            unsafe {
                let status =
                    $c::gauss_from_recurrence(alpha, beta, nodes, weights, work, n, detail);
                status
            }
        }
        /// Dispatches discrete; returns a C API status or 100 for an unknown selector.
        /// # Safety
        /// Serialize calls and buffer reads. Arrays must satisfy the C API alignment,
        /// length and non-overlap rules, and must not overlap the static buffers.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $discrete(
            method: u32,
            nodes: *const $t,
            weights: *const $t,
            n: usize,
            alpha: *mut $t,
            beta: *mut $t,
            m: usize,
            work: *mut $t,
        ) -> i32 {
            let detail = BUFFERS.error.get();
            // SAFETY: local outputs are exclusive; caller guarantees array validity and serialization.
            unsafe {
                let status = match method {
                    0 => $c::stieltjes(nodes, weights, n, alpha, beta, m, work, detail),
                    1 => $c::lanczos(nodes, weights, n, alpha, beta, m, work, detail),
                    _ => {
                        detail.write(blank(RM_ORTHOPOLY_WASM_UNKNOWN_ROUTINE));
                        return RM_ORTHOPOLY_WASM_UNKNOWN_ROUTINE;
                    }
                };
                status
            }
        }
    };
}
mod c_f64 {
    pub(super) use crate::capi::{
        rm_orthopoly_chebyshev_series as chebyshev_series, rm_orthopoly_chebyshev_t as chebyshev_t,
        rm_orthopoly_chebyshev_t_all as chebyshev_t_all,
        rm_orthopoly_chebyshev_t_with_derivative as chebyshev_t_with_derivative,
        rm_orthopoly_chebyshev_u as chebyshev_u, rm_orthopoly_chebyshev_u_all as chebyshev_u_all,
        rm_orthopoly_chebyshev_u_with_derivative as chebyshev_u_with_derivative,
        rm_orthopoly_family_check as family_check,
        rm_orthopoly_family_is_symmetric as family_is_symmetric,
        rm_orthopoly_family_support as family_support,
        rm_orthopoly_gauss_chebyshev_t as gauss_chebyshev_t,
        rm_orthopoly_gauss_chebyshev_u as gauss_chebyshev_u,
        rm_orthopoly_gauss_from_recurrence as gauss_from_recurrence,
        rm_orthopoly_gauss_gegenbauer as gauss_gegenbauer,
        rm_orthopoly_gauss_gen_laguerre as gauss_gen_laguerre,
        rm_orthopoly_gauss_hermite as gauss_hermite,
        rm_orthopoly_gauss_hermite_e as gauss_hermite_e, rm_orthopoly_gauss_jacobi as gauss_jacobi,
        rm_orthopoly_gauss_laguerre as gauss_laguerre,
        rm_orthopoly_gauss_legendre as gauss_legendre,
        rm_orthopoly_gauss_lobatto_legendre as gauss_lobatto_legendre,
        rm_orthopoly_gauss_radau_legendre as gauss_radau_legendre,
        rm_orthopoly_gegenbauer_c as gegenbauer_c,
        rm_orthopoly_gegenbauer_c_all as gegenbauer_c_all,
        rm_orthopoly_gegenbauer_c_with_derivative as gegenbauer_c_with_derivative,
        rm_orthopoly_gen_laguerre_l as gen_laguerre_l,
        rm_orthopoly_gen_laguerre_l_all as gen_laguerre_l_all,
        rm_orthopoly_gen_laguerre_l_with_derivative as gen_laguerre_l_with_derivative,
        rm_orthopoly_hermite_h as hermite_h, rm_orthopoly_hermite_h_all as hermite_h_all,
        rm_orthopoly_hermite_h_with_derivative as hermite_h_with_derivative,
        rm_orthopoly_hermite_he as hermite_he, rm_orthopoly_hermite_he_all as hermite_he_all,
        rm_orthopoly_hermite_he_with_derivative as hermite_he_with_derivative,
        rm_orthopoly_jacobi_p as jacobi_p, rm_orthopoly_jacobi_p_all as jacobi_p_all,
        rm_orthopoly_jacobi_p_with_derivative as jacobi_p_with_derivative,
        rm_orthopoly_laguerre_l as laguerre_l, rm_orthopoly_laguerre_l_all as laguerre_l_all,
        rm_orthopoly_laguerre_l_with_derivative as laguerre_l_with_derivative,
        rm_orthopoly_lanczos as lanczos, rm_orthopoly_legendre_p as legendre_p,
        rm_orthopoly_legendre_p_all as legendre_p_all,
        rm_orthopoly_legendre_p_with_derivative as legendre_p_with_derivative,
        rm_orthopoly_legendre_series as legendre_series,
        rm_orthopoly_recurrence_coefficients as recurrence_coefficients,
        rm_orthopoly_recurrence_table as recurrence_table, rm_orthopoly_stieltjes as stieltjes,
    };
}
exports!(f64, wide, c_f64; rm_orthopoly_wasm_value, rm_orthopoly_wasm_value_with_derivative, rm_orthopoly_wasm_value_all, rm_orthopoly_wasm_family_check, rm_orthopoly_wasm_family_support, rm_orthopoly_wasm_family_is_symmetric, rm_orthopoly_wasm_recurrence_coefficients, rm_orthopoly_wasm_recurrence_table, rm_orthopoly_wasm_series, rm_orthopoly_wasm_gauss, rm_orthopoly_wasm_gauss_from_recurrence, rm_orthopoly_wasm_discrete);
mod c_f32 {
    pub(super) use crate::capi::{
        rm_orthopoly_chebyshev_series_f32 as chebyshev_series,
        rm_orthopoly_chebyshev_t_all_f32 as chebyshev_t_all,
        rm_orthopoly_chebyshev_t_f32 as chebyshev_t,
        rm_orthopoly_chebyshev_t_with_derivative_f32 as chebyshev_t_with_derivative,
        rm_orthopoly_chebyshev_u_all_f32 as chebyshev_u_all,
        rm_orthopoly_chebyshev_u_f32 as chebyshev_u,
        rm_orthopoly_chebyshev_u_with_derivative_f32 as chebyshev_u_with_derivative,
        rm_orthopoly_family_check_f32 as family_check,
        rm_orthopoly_family_is_symmetric_f32 as family_is_symmetric,
        rm_orthopoly_family_support_f32 as family_support,
        rm_orthopoly_gauss_chebyshev_t_f32 as gauss_chebyshev_t,
        rm_orthopoly_gauss_chebyshev_u_f32 as gauss_chebyshev_u,
        rm_orthopoly_gauss_from_recurrence_f32 as gauss_from_recurrence,
        rm_orthopoly_gauss_gegenbauer_f32 as gauss_gegenbauer,
        rm_orthopoly_gauss_gen_laguerre_f32 as gauss_gen_laguerre,
        rm_orthopoly_gauss_hermite_e_f32 as gauss_hermite_e,
        rm_orthopoly_gauss_hermite_f32 as gauss_hermite,
        rm_orthopoly_gauss_jacobi_f32 as gauss_jacobi,
        rm_orthopoly_gauss_laguerre_f32 as gauss_laguerre,
        rm_orthopoly_gauss_legendre_f32 as gauss_legendre,
        rm_orthopoly_gauss_lobatto_legendre_f32 as gauss_lobatto_legendre,
        rm_orthopoly_gauss_radau_legendre_f32 as gauss_radau_legendre,
        rm_orthopoly_gegenbauer_c_all_f32 as gegenbauer_c_all,
        rm_orthopoly_gegenbauer_c_f32 as gegenbauer_c,
        rm_orthopoly_gegenbauer_c_with_derivative_f32 as gegenbauer_c_with_derivative,
        rm_orthopoly_gen_laguerre_l_all_f32 as gen_laguerre_l_all,
        rm_orthopoly_gen_laguerre_l_f32 as gen_laguerre_l,
        rm_orthopoly_gen_laguerre_l_with_derivative_f32 as gen_laguerre_l_with_derivative,
        rm_orthopoly_hermite_h_all_f32 as hermite_h_all, rm_orthopoly_hermite_h_f32 as hermite_h,
        rm_orthopoly_hermite_h_with_derivative_f32 as hermite_h_with_derivative,
        rm_orthopoly_hermite_he_all_f32 as hermite_he_all,
        rm_orthopoly_hermite_he_f32 as hermite_he,
        rm_orthopoly_hermite_he_with_derivative_f32 as hermite_he_with_derivative,
        rm_orthopoly_jacobi_p_all_f32 as jacobi_p_all, rm_orthopoly_jacobi_p_f32 as jacobi_p,
        rm_orthopoly_jacobi_p_with_derivative_f32 as jacobi_p_with_derivative,
        rm_orthopoly_laguerre_l_all_f32 as laguerre_l_all,
        rm_orthopoly_laguerre_l_f32 as laguerre_l,
        rm_orthopoly_laguerre_l_with_derivative_f32 as laguerre_l_with_derivative,
        rm_orthopoly_lanczos_f32 as lanczos, rm_orthopoly_legendre_p_all_f32 as legendre_p_all,
        rm_orthopoly_legendre_p_f32 as legendre_p,
        rm_orthopoly_legendre_p_with_derivative_f32 as legendre_p_with_derivative,
        rm_orthopoly_legendre_series_f32 as legendre_series,
        rm_orthopoly_recurrence_coefficients_f32 as recurrence_coefficients,
        rm_orthopoly_recurrence_table_f32 as recurrence_table,
        rm_orthopoly_stieltjes_f32 as stieltjes,
    };
}
exports!(f32, narrow, c_f32; rm_orthopoly_wasm_value_f32, rm_orthopoly_wasm_value_with_derivative_f32, rm_orthopoly_wasm_value_all_f32, rm_orthopoly_wasm_family_check_f32, rm_orthopoly_wasm_family_support_f32, rm_orthopoly_wasm_family_is_symmetric_f32, rm_orthopoly_wasm_recurrence_coefficients_f32, rm_orthopoly_wasm_recurrence_table_f32, rm_orthopoly_wasm_series_f32, rm_orthopoly_wasm_gauss_f32, rm_orthopoly_wasm_gauss_from_recurrence_f32, rm_orthopoly_wasm_discrete_f32);
#[cfg(test)]
mod tests {
    use super::*;
    use ricemath_orthopoly::*;
    use std::ffi::CStr;
    macro_rules! check {
        ($t:ty, $ptr:ident; $v:ident, $d:ident, $all:ident, $check:ident, $support:ident, $sym:ident, $rc:ident, $rt:ident, $series:ident, $gauss:ident, $from:ident, $discrete:ident) => {{
            let (a,b,x): ($t,$t,$t) = (0.5,-0.25,0.3);
            let bits = |xs: &[$t]| xs.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
            let result = || *$ptr();
            let pair = || [$ptr().read(), $ptr().add(1).read()];
            // Given each routine code, when evaluated, then all three forms match core bits.
            for code in 0..9 {
                let (expected, derivative) = match code {
                    0 => legendre_p_with_derivative(5,x),
                    1 => chebyshev_t_with_derivative(5,x),
                    2 => chebyshev_u_with_derivative(5,x),
                    3 => hermite_h_with_derivative(5,x),
                    4 => hermite_he_with_derivative(5,x),
                    5 => laguerre_l_with_derivative(5,x),
                    6 => gen_laguerre_l_with_derivative(5,a,x),
                    7 => gegenbauer_c_with_derivative(5,a,x),
                    8 => jacobi_p_with_derivative(5,a,b,x),
                    _ => unreachable!(),
                }.unwrap();
                assert_eq!($v(code,5,a,b,x),0); assert_eq!(result().to_bits(),expected.to_bits());
                assert_eq!($d(code,5,a,b,x),0); assert_eq!(bits(&pair()),bits(&[expected,derivative]));
                let mut out = [0.0;6]; let mut expected = [0.0;6];
                match code {
                    0 => legendre_p_all(x,&mut expected),
                    1 => chebyshev_t_all(x,&mut expected),
                    2 => chebyshev_u_all(x,&mut expected),
                    3 => hermite_h_all(x,&mut expected),
                    4 => hermite_he_all(x,&mut expected),
                    5 => laguerre_l_all(x,&mut expected),
                    6 => gen_laguerre_l_all(a,x,&mut expected),
                    7 => gegenbauer_c_all(a,x,&mut expected),
                    8 => jacobi_p_all(a,b,x,&mut expected),
                    _ => unreachable!(),
                }.unwrap();
                assert_eq!($all(code,a,b,x,out.as_mut_ptr(),6),0); assert_eq!(bits(&out),bits(&expected));
            }
            for code in 0..8 {
                let f = match code { 0=>Family::Legendre,1=>Family::ChebyshevT,2=>Family::ChebyshevU,3=>Family::HermiteH,4=>Family::HermiteHe,5=>Family::Laguerre{alpha:a},6=>Family::Gegenbauer{lambda:a},_=>Family::Jacobi{alpha:a,beta:b} };
                f.check().unwrap(); assert_eq!($check(code,a,b),0);
                assert_eq!($support(code,a,b),0); let (lo,hi) = f.support(); assert_eq!(bits(&pair()),bits(&[lo,hi]));
                assert_eq!($sym(code,a,b),0); assert_eq!(result(),if f.is_symmetric(){1.0}else{0.0});
                let (al,be) = recurrence_coefficients(f,3).unwrap();
                assert_eq!($rc(code,a,b,3),0); assert_eq!(bits(&pair()),bits(&[al,be]));
                let (mut al,mut be,mut ea,mut eb) = ([0.0;8],[0.0;8],[0.0;8],[0.0;8]);
                recurrence_table(f,&mut ea,&mut eb).unwrap();
                assert_eq!($rt(code,a,b,al.as_mut_ptr(),be.as_mut_ptr(),8),0);
                assert_eq!(bits(&al),bits(&ea)); assert_eq!(bits(&be),bits(&eb));
            }
            for kind in 0..2 {
                let coeffs: [$t;3] = [1.0,2.0,3.0];
                let expected = if kind==0 {chebyshev_series(&coeffs,0.5)} else {legendre_series(&coeffs,0.5)}.unwrap();
                assert_eq!($series(kind,coeffs.as_ptr(),3,0.5),0); assert_eq!(result().to_bits(),expected.to_bits());
            }
            let (mut nodes,mut weights,mut work,mut en,mut ew,mut scratch) = ([0.0;5],[0.0;5],[0.0;5],[0.0;5],[0.0;5],[0.0;5]);
            for rule in 0..11 {
                match rule {
                    0 => gauss_legendre(&mut en,&mut ew),
                    1 => gauss_chebyshev_t(&mut en,&mut ew),
                    2 => gauss_chebyshev_u(&mut en,&mut ew),
                    3 => gauss_lobatto_legendre(&mut en,&mut ew),
                    4 => gauss_radau_legendre(&mut en,&mut ew),
                    5 => gauss_hermite(&mut en,&mut ew,&mut scratch),
                    6 => gauss_hermite_e(&mut en,&mut ew,&mut scratch),
                    7 => gauss_laguerre(&mut en,&mut ew,&mut scratch),
                    8 => gauss_gen_laguerre(a,&mut en,&mut ew,&mut scratch),
                    9 => gauss_gegenbauer(a,&mut en,&mut ew,&mut scratch),
                    10 => gauss_jacobi(a,b,&mut en,&mut ew,&mut scratch),
                    _ => unreachable!(),
                }.unwrap();
                let wp = if rule<5 { core::ptr::null_mut() } else {work.as_mut_ptr()};
                assert_eq!($gauss(rule,a,b,nodes.as_mut_ptr(),weights.as_mut_ptr(),wp,5),0);
                assert_eq!(bits(&nodes),bits(&en)); assert_eq!(bits(&weights),bits(&ew));
            }
            let (mut al,mut be) = ([0.0;5],[0.0;5]);
            recurrence_table(Family::Legendre,&mut al,&mut be).unwrap();
            gauss_from_recurrence(&al,&be,&mut en,&mut ew,&mut scratch).unwrap();
            assert_eq!($from(al.as_ptr(),be.as_ptr(),nodes.as_mut_ptr(),weights.as_mut_ptr(),work.as_mut_ptr(),5),0);
            assert_eq!(bits(&nodes),bits(&en)); assert_eq!(bits(&weights),bits(&ew));
            gauss_legendre(&mut nodes,&mut weights).unwrap();
            for method in 0..2 {
                let (mut ea,mut eb,mut work,mut scratch) = ([0.0;5],[0.0;5],[0.0;10],[0.0;10]);
                if method==0 {stieltjes(&nodes,&weights,&mut ea,&mut eb,&mut scratch)} else {lanczos(&nodes,&weights,&mut ea,&mut eb,&mut scratch)}.unwrap();
                assert_eq!($discrete(method,nodes.as_ptr(),weights.as_ptr(),5,al.as_mut_ptr(),be.as_mut_ptr(),5,work.as_mut_ptr()),0);
                assert_eq!(bits(&al),bits(&ea)); assert_eq!(bits(&be),bits(&eb));
            }
            // Given rejected selectors or NaN, then results persist and details describe the failure.
            let old = bits(&pair());
            for status in [$v(9,5,a,b,x),$d(9,5,a,b,x),$all(9,a,b,x,core::ptr::null_mut(),0),$series(2,core::ptr::null(),0,x),$gauss(11,a,b,core::ptr::null_mut(),core::ptr::null_mut(),core::ptr::null_mut(),5),$discrete(2,core::ptr::null(),core::ptr::null(),5,core::ptr::null_mut(),core::ptr::null_mut(),5,core::ptr::null_mut())] {
                assert_eq!(status,100); assert_eq!(bits(&pair()),old);
                assert_eq!(*rm_orthopoly_wasm_error_ptr(),blank(100));
            }
            assert_eq!($v(0,5,a,b,<$t>::NAN),1); assert_eq!(bits(&pair()),old);
            assert_eq!((*rm_orthopoly_wasm_error_ptr()).status,1);
            assert_eq!(CStr::from_ptr((*rm_orthopoly_wasm_error_ptr()).name.as_ptr()).to_bytes(),b"x");
        }};
    }
    #[test]
    fn exports_match_core_and_boundary_contract() {
        // SAFETY: this single test serializes buffers and uses distinct, valid arrays.
        unsafe {
            check!(f64, rm_orthopoly_wasm_result_ptr; rm_orthopoly_wasm_value, rm_orthopoly_wasm_value_with_derivative, rm_orthopoly_wasm_value_all, rm_orthopoly_wasm_family_check, rm_orthopoly_wasm_family_support, rm_orthopoly_wasm_family_is_symmetric, rm_orthopoly_wasm_recurrence_coefficients, rm_orthopoly_wasm_recurrence_table, rm_orthopoly_wasm_series, rm_orthopoly_wasm_gauss, rm_orthopoly_wasm_gauss_from_recurrence, rm_orthopoly_wasm_discrete);
            check!(f32, rm_orthopoly_wasm_result_ptr_f32; rm_orthopoly_wasm_value_f32, rm_orthopoly_wasm_value_with_derivative_f32, rm_orthopoly_wasm_value_all_f32, rm_orthopoly_wasm_family_check_f32, rm_orthopoly_wasm_family_support_f32, rm_orthopoly_wasm_family_is_symmetric_f32, rm_orthopoly_wasm_recurrence_coefficients_f32, rm_orthopoly_wasm_recurrence_table_f32, rm_orthopoly_wasm_series_f32, rm_orthopoly_wasm_gauss_f32, rm_orthopoly_wasm_gauss_from_recurrence_f32, rm_orthopoly_wasm_discrete_f32);
            let p = rm_orthopoly_wasm_alloc(64);
            assert!(!p.is_null());
            assert_eq!(p as usize % 8, 0);
            core::ptr::write_bytes(p, 0xa5, 64);
            assert_eq!(p.add(63).read(), 0xa5);
            rm_orthopoly_wasm_free(p, 64);
            assert!(rm_orthopoly_wasm_alloc(0).is_null());
            rm_orthopoly_wasm_free(core::ptr::null_mut(), 64);
            rm_orthopoly_wasm_free(core::ptr::null_mut(), 0);
            for (status, name) in [(0, "ok"), (1, "invalid_input"), (100, "unknown_routine")] {
                assert_eq!(
                    CStr::from_ptr(rm_orthopoly_wasm_status_name(status))
                        .to_str()
                        .unwrap(),
                    name
                );
            }
            assert_eq!(
                CStr::from_ptr(rm_orthopoly_wasm_version())
                    .to_str()
                    .unwrap(),
                VERSION
            );
            assert_eq!(rm_orthopoly_wasm_max_order(), 1048576);
        }
    }
}
