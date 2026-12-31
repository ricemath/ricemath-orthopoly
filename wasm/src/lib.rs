//! WebAssembly C ABI over `ricemath-orthopoly-capi`, with no host imports.
//! Routines: 0 Legendre P, 1 Chebyshev T, 2 Chebyshev U, 3 Hermite H,
//! 4 Hermite He, 5 Laguerre L, 6 generalized Laguerre (a = alpha),
//! 7 Gegenbauer (a = lambda), 8 Jacobi (a = alpha, b = beta).
//! Families: 0 Legendre, 1 Chebyshev T, 2 Chebyshev U, 3 Hermite H, 4 Hermite He,
//! 5 Laguerre (a = alpha), 6 Gegenbauer (a = lambda), 7 Jacobi (a = alpha, b = beta).
//! Series: 0 Chebyshev, 1 Legendre. Discrete: 0 Stieltjes, 1 Lanczos.
//! Gauss: 0 Legendre, 1 Chebyshev T, 2 Chebyshev U, 3 Lobatto Legendre,
//! 4 Radau Legendre, 5 Hermite, 6 Hermite E, 7 Laguerre, 8 generalized Laguerre
//! (a = alpha), 9 Gegenbauer (a = lambda), 10 Jacobi (a = alpha, b = beta).
//!
//! Each instance is for one thread; serialize all calls and buffer access.
//! Scalars use slot 0; derivatives add slot 1. Support and recurrence use both slots.
//! Only success changes scalar results; each routine replaces the shared error record.
//! Array contents on error follow the C API contract. Unknown selectors return
//! 100 and clear all error fields except status, without calling the C API.
//! A Rust panic traps (`WebAssembly.RuntimeError`). Allocation alignment is 8; use matching free.
use core::alloc::Layout;
use core::{cell::UnsafeCell, ffi::c_char};
use ricemath_orthopoly_capi::{self as capi, RmOrthopolyError};
use std::alloc::{alloc, dealloc};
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
macro_rules! metadata {
    ($($name:ident($($arg:ident: $ty:ty),*) -> $ret:ty; $doc:literal; $body:block)*) => {$(
        #[doc = $doc]
        #[unsafe(no_mangle)]
        pub extern "C" fn $name($($arg: $ty),*) -> $ret { $body }
    )*};
}
metadata! {
    rm_orthopoly_wasm_alloc(bytes: usize) -> *mut u8; "Allocates bytes aligned to 8; zero, invalid size or failure returns null."; {
        if bytes == 0 { return core::ptr::null_mut(); }
        let Ok(layout) = Layout::from_size_align(bytes,8) else { return core::ptr::null_mut(); };
        // SAFETY: layout is valid and has nonzero size.
        unsafe { alloc(layout) }
    }
    rm_orthopoly_wasm_result_ptr() -> *const f64; "Returns f64 results; serialize reads with routine calls."; { BUFFERS.wide.get().cast() }
    rm_orthopoly_wasm_result_ptr_f32() -> *const f32; "Returns f32 results; serialize reads with routine calls."; { BUFFERS.narrow.get().cast() }
    rm_orthopoly_wasm_error_ptr() -> *const RmOrthopolyError; "Returns error details; serialize reads with routine calls."; { BUFFERS.error.get() }
    rm_orthopoly_wasm_status_name(status: i32) -> *const c_char; "Returns a static zero-terminated status name."; {
        if status == 100 { c"unknown_routine".as_ptr() } else { capi::rm_orthopoly_status_name(status) }
    }
    rm_orthopoly_wasm_version() -> *const c_char; "Returns the static zero-terminated version."; { capi::rm_orthopoly_version() }
    rm_orthopoly_wasm_max_order() -> usize; "Returns the maximum supported order."; { capi::rm_orthopoly_max_order() }
}
macro_rules! boundary {
    ($f:ident($($arg:ident: $ty:ty),*); $doc:literal; $detail:ident; $body:block) => {
        #[doc = $doc]
        /// # Safety
        /// Serialize calls and buffer access. Arrays must satisfy the C API alignment,
        /// length and non-overlap rules, and must not overlap the static buffers.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f($($arg: $ty),*) -> i32 {
            // SAFETY: local outputs are exclusive; caller ensures valid arrays and serialization.
            unsafe { let $detail = BUFFERS.error.get(); $body }
        }
    };
}
macro_rules! exports {
    ($t:ty, $field:ident, $c:ident; $v:ident, $d:ident, $all:ident, $check:ident, $support:ident, $sym:ident, $rc:ident, $rt:ident, $series:ident, $gauss:ident, $from:ident, $discrete:ident) => {
        boundary!($v(routine: u32, n: usize, a: $t, b: $t, x: $t); "Dispatches value; returns a C API status or 100 for an unknown selector."; detail; {
            let mut v = 0.0;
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
                _ => { detail.write(blank(RM_ORTHOPOLY_WASM_UNKNOWN_ROUTINE)); return RM_ORTHOPOLY_WASM_UNKNOWN_ROUTINE; }
            };
            if status == 0 { (*BUFFERS.$field.get())[0] = v; }
            status
        });
        boundary!($d(routine: u32, n: usize, a: $t, b: $t, x: $t); "Dispatches value with derivative; returns a C API status or 100 for an unknown selector."; detail; {
            let (mut v, mut d) = (0.0, 0.0);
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
                _ => { detail.write(blank(RM_ORTHOPOLY_WASM_UNKNOWN_ROUTINE)); return RM_ORTHOPOLY_WASM_UNKNOWN_ROUTINE; }
            };
            if status == 0 { *BUFFERS.$field.get() = [v, d]; }
            status
        });
        boundary!($all(routine: u32, a: $t, b: $t, x: $t, out: *mut $t, len: usize); "Dispatches value all; returns a C API status or 100 for an unknown selector."; detail; {
            match routine {
                0 => $c::legendre_p_all(x, out, len, detail),
                1 => $c::chebyshev_t_all(x, out, len, detail),
                2 => $c::chebyshev_u_all(x, out, len, detail),
                3 => $c::hermite_h_all(x, out, len, detail),
                4 => $c::hermite_he_all(x, out, len, detail),
                5 => $c::laguerre_l_all(x, out, len, detail),
                6 => $c::gen_laguerre_l_all(a, x, out, len, detail),
                7 => $c::gegenbauer_c_all(a, x, out, len, detail),
                8 => $c::jacobi_p_all(a, b, x, out, len, detail),
                _ => { detail.write(blank(RM_ORTHOPOLY_WASM_UNKNOWN_ROUTINE)); return RM_ORTHOPOLY_WASM_UNKNOWN_ROUTINE; }
            }
        });
        boundary!($check(family: i32, a: $t, b: $t); "Checks family parameters; unknown families return 9."; detail; {
            $c::family_check(family, a, b, detail)
        });
        boundary!($support(family: i32, a: $t, b: $t); "Returns support endpoints; unknown families return 9."; detail; {
            let (mut v, mut d) = (0.0, 0.0);
            let status = $c::family_support(family, a, b, &mut v, &mut d);
            detail.write(blank(status));
            if status == 0 { *BUFFERS.$field.get() = [v, d]; }
            status
        });
        boundary!($sym(family: i32, a: $t, b: $t); "Returns 1 for symmetry, otherwise 0; unknown families return 9."; detail; {
            let mut v = 0;
            let status = $c::family_is_symmetric(family, a, b, &mut v);
            detail.write(blank(status));
            if status == 0 { (*BUFFERS.$field.get())[0] = if v == 0 { 0.0 } else { 1.0 }; }
            status
        });
        boundary!($rc(family: i32, a: $t, b: $t, k: usize); "Returns recurrence coefficients; unknown families return 9."; detail; {
            let (mut v, mut d) = (0.0, 0.0);
            let status = $c::recurrence_coefficients(family, a, b, k, &mut v, &mut d, detail);
            if status == 0 { *BUFFERS.$field.get() = [v, d]; }
            status
        });
        boundary!($rt(family: i32, a: $t, b: $t, alpha: *mut $t, beta: *mut $t, len: usize); "Fills the recurrence table; unknown families return 9."; detail; {
            $c::recurrence_table(family, a, b, alpha, beta, len, detail)
        });
        boundary!($series(kind: u32, coeffs: *const $t, len: usize, x: $t); "Dispatches series; returns a C API status or 100 for an unknown selector."; detail; {
            let mut v = 0.0;
            let status = match kind {
                0 => $c::chebyshev_series(coeffs, len, x, &mut v, detail),
                1 => $c::legendre_series(coeffs, len, x, &mut v, detail),
                _ => { detail.write(blank(RM_ORTHOPOLY_WASM_UNKNOWN_ROUTINE)); return RM_ORTHOPOLY_WASM_UNKNOWN_ROUTINE; }
            };
            if status == 0 { (*BUFFERS.$field.get())[0] = v; }
            status
        });
        boundary!($gauss(rule: u32, a: $t, b: $t, nodes: *mut $t, weights: *mut $t, work: *mut $t, n: usize); "Dispatches gauss; returns a C API status or 100 for an unknown selector."; detail; {
            match rule {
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
                _ => { detail.write(blank(RM_ORTHOPOLY_WASM_UNKNOWN_ROUTINE)); return RM_ORTHOPOLY_WASM_UNKNOWN_ROUTINE; }
            }
        });
        boundary!($from(alpha: *const $t, beta: *const $t, nodes: *mut $t, weights: *mut $t, work: *mut $t, n: usize); "Builds a Gauss rule from monic recurrence coefficients."; detail; {
            $c::gauss_from_recurrence(alpha, beta, nodes, weights, work, n, detail)
        });
        boundary!($discrete(method: u32, nodes: *const $t, weights: *const $t, n: usize, alpha: *mut $t, beta: *mut $t, m: usize, work: *mut $t); "Dispatches discrete; returns a C API status or 100 for an unknown selector."; detail; {
            match method {
                0 => $c::stieltjes(nodes, weights, n, alpha, beta, m, work, detail),
                1 => $c::lanczos(nodes, weights, n, alpha, beta, m, work, detail),
                _ => { detail.write(blank(RM_ORTHOPOLY_WASM_UNKNOWN_ROUTINE)); return RM_ORTHOPOLY_WASM_UNKNOWN_ROUTINE; }
            }
        });
    };
}
macro_rules! aliases {
    ($($name:ident => $wide:ident, $narrow:ident;)*) => {
        mod c_f64 { $(pub(super) use crate::capi::$wide as $name;)* }
        mod c_f32 { $(pub(super) use crate::capi::$narrow as $name;)* }
    };
}
aliases! {
    chebyshev_series => rm_orthopoly_chebyshev_series, rm_orthopoly_chebyshev_series_f32; legendre_series => rm_orthopoly_legendre_series, rm_orthopoly_legendre_series_f32;
    chebyshev_t => rm_orthopoly_chebyshev_t, rm_orthopoly_chebyshev_t_f32; chebyshev_t_all => rm_orthopoly_chebyshev_t_all, rm_orthopoly_chebyshev_t_all_f32; chebyshev_t_with_derivative => rm_orthopoly_chebyshev_t_with_derivative, rm_orthopoly_chebyshev_t_with_derivative_f32;
    chebyshev_u => rm_orthopoly_chebyshev_u, rm_orthopoly_chebyshev_u_f32; chebyshev_u_all => rm_orthopoly_chebyshev_u_all, rm_orthopoly_chebyshev_u_all_f32; chebyshev_u_with_derivative => rm_orthopoly_chebyshev_u_with_derivative, rm_orthopoly_chebyshev_u_with_derivative_f32;
    family_check => rm_orthopoly_family_check, rm_orthopoly_family_check_f32; family_is_symmetric => rm_orthopoly_family_is_symmetric, rm_orthopoly_family_is_symmetric_f32; family_support => rm_orthopoly_family_support, rm_orthopoly_family_support_f32;
    gauss_chebyshev_t => rm_orthopoly_gauss_chebyshev_t, rm_orthopoly_gauss_chebyshev_t_f32; gauss_chebyshev_u => rm_orthopoly_gauss_chebyshev_u, rm_orthopoly_gauss_chebyshev_u_f32; gauss_from_recurrence => rm_orthopoly_gauss_from_recurrence, rm_orthopoly_gauss_from_recurrence_f32; gauss_gegenbauer => rm_orthopoly_gauss_gegenbauer, rm_orthopoly_gauss_gegenbauer_f32;
    gauss_gen_laguerre => rm_orthopoly_gauss_gen_laguerre, rm_orthopoly_gauss_gen_laguerre_f32; gauss_hermite => rm_orthopoly_gauss_hermite, rm_orthopoly_gauss_hermite_f32; gauss_hermite_e => rm_orthopoly_gauss_hermite_e, rm_orthopoly_gauss_hermite_e_f32; gauss_jacobi => rm_orthopoly_gauss_jacobi, rm_orthopoly_gauss_jacobi_f32;
    gauss_laguerre => rm_orthopoly_gauss_laguerre, rm_orthopoly_gauss_laguerre_f32; gauss_legendre => rm_orthopoly_gauss_legendre, rm_orthopoly_gauss_legendre_f32; gauss_lobatto_legendre => rm_orthopoly_gauss_lobatto_legendre, rm_orthopoly_gauss_lobatto_legendre_f32; gauss_radau_legendre => rm_orthopoly_gauss_radau_legendre, rm_orthopoly_gauss_radau_legendre_f32;
    gegenbauer_c => rm_orthopoly_gegenbauer_c, rm_orthopoly_gegenbauer_c_f32; gegenbauer_c_all => rm_orthopoly_gegenbauer_c_all, rm_orthopoly_gegenbauer_c_all_f32; gegenbauer_c_with_derivative => rm_orthopoly_gegenbauer_c_with_derivative, rm_orthopoly_gegenbauer_c_with_derivative_f32;
    gen_laguerre_l => rm_orthopoly_gen_laguerre_l, rm_orthopoly_gen_laguerre_l_f32; gen_laguerre_l_all => rm_orthopoly_gen_laguerre_l_all, rm_orthopoly_gen_laguerre_l_all_f32; gen_laguerre_l_with_derivative => rm_orthopoly_gen_laguerre_l_with_derivative, rm_orthopoly_gen_laguerre_l_with_derivative_f32;
    hermite_h => rm_orthopoly_hermite_h, rm_orthopoly_hermite_h_f32; hermite_h_all => rm_orthopoly_hermite_h_all, rm_orthopoly_hermite_h_all_f32; hermite_h_with_derivative => rm_orthopoly_hermite_h_with_derivative, rm_orthopoly_hermite_h_with_derivative_f32;
    hermite_he => rm_orthopoly_hermite_he, rm_orthopoly_hermite_he_f32; hermite_he_all => rm_orthopoly_hermite_he_all, rm_orthopoly_hermite_he_all_f32; hermite_he_with_derivative => rm_orthopoly_hermite_he_with_derivative, rm_orthopoly_hermite_he_with_derivative_f32;
    jacobi_p => rm_orthopoly_jacobi_p, rm_orthopoly_jacobi_p_f32; jacobi_p_all => rm_orthopoly_jacobi_p_all, rm_orthopoly_jacobi_p_all_f32; jacobi_p_with_derivative => rm_orthopoly_jacobi_p_with_derivative, rm_orthopoly_jacobi_p_with_derivative_f32;
    laguerre_l => rm_orthopoly_laguerre_l, rm_orthopoly_laguerre_l_f32; laguerre_l_all => rm_orthopoly_laguerre_l_all, rm_orthopoly_laguerre_l_all_f32; laguerre_l_with_derivative => rm_orthopoly_laguerre_l_with_derivative, rm_orthopoly_laguerre_l_with_derivative_f32;
    lanczos => rm_orthopoly_lanczos, rm_orthopoly_lanczos_f32; stieltjes => rm_orthopoly_stieltjes, rm_orthopoly_stieltjes_f32;
    legendre_p => rm_orthopoly_legendre_p, rm_orthopoly_legendre_p_f32; legendre_p_all => rm_orthopoly_legendre_p_all, rm_orthopoly_legendre_p_all_f32; legendre_p_with_derivative => rm_orthopoly_legendre_p_with_derivative, rm_orthopoly_legendre_p_with_derivative_f32;
    recurrence_coefficients => rm_orthopoly_recurrence_coefficients, rm_orthopoly_recurrence_coefficients_f32; recurrence_table => rm_orthopoly_recurrence_table, rm_orthopoly_recurrence_table_f32;
}
exports!(f64, wide, c_f64; rm_orthopoly_wasm_value, rm_orthopoly_wasm_value_with_derivative, rm_orthopoly_wasm_value_all, rm_orthopoly_wasm_family_check, rm_orthopoly_wasm_family_support, rm_orthopoly_wasm_family_is_symmetric, rm_orthopoly_wasm_recurrence_coefficients, rm_orthopoly_wasm_recurrence_table, rm_orthopoly_wasm_series, rm_orthopoly_wasm_gauss, rm_orthopoly_wasm_gauss_from_recurrence, rm_orthopoly_wasm_discrete);
exports!(f32, narrow, c_f32; rm_orthopoly_wasm_value_f32, rm_orthopoly_wasm_value_with_derivative_f32, rm_orthopoly_wasm_value_all_f32, rm_orthopoly_wasm_family_check_f32, rm_orthopoly_wasm_family_support_f32, rm_orthopoly_wasm_family_is_symmetric_f32, rm_orthopoly_wasm_recurrence_coefficients_f32, rm_orthopoly_wasm_recurrence_table_f32, rm_orthopoly_wasm_series_f32, rm_orthopoly_wasm_gauss_f32, rm_orthopoly_wasm_gauss_from_recurrence_f32, rm_orthopoly_wasm_discrete_f32);
pub mod special;

/// Signature of a C propagate export.
type Propagate<T> = unsafe extern "C" fn(
    usize,
    *const T,
    *const T,
    *const T,
    *mut T,
    *mut T,
    *mut u32,
    *mut T,
    *mut RmOrthopolyError,
) -> i32;
/// Propagates the two family parameters (a, b) through the recurrence coefficients of `family` at order `k`.
/// # Safety
/// Serialize calls. Pointers must be valid for the item counts of the C uncertainty ABI (2 inputs, 2 outputs, 4 gradient slots); `corr` may be null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orthopoly_wasm_recurrence_propagate(
    family: i32,
    k: usize,
    value: *const f64,
    std_dev: *const f64,
    corr: *const f64,
    ov: *mut f64,
    os: *mut f64,
    on: *mut u32,
    og: *mut f64,
) -> i32 {
    let detail = BUFFERS.error.get();
    // SAFETY: the caller guarantees valid arrays and serialization.
    unsafe {
        capi::uncertain::rm_orthopoly_recurrence_coefficients_propagate(
            family, k, value, std_dev, corr, ov, os, on, og, detail,
        )
    }
}
/// Propagates the two family parameters (a, b) through the recurrence coefficients of `family` at order `k`.
/// # Safety
/// Serialize calls. Pointers must be valid for the item counts of the C uncertainty ABI (2 inputs, 2 outputs, 4 gradient slots); `corr` may be null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orthopoly_wasm_recurrence_propagate_f32(
    family: i32,
    k: usize,
    value: *const f32,
    std_dev: *const f32,
    corr: *const f32,
    ov: *mut f32,
    os: *mut f32,
    on: *mut u32,
    og: *mut f32,
) -> i32 {
    let detail = BUFFERS.error.get();
    // SAFETY: the caller guarantees valid arrays and serialization.
    unsafe {
        capi::uncertain::rm_orthopoly_recurrence_coefficients_propagate_f32(
            family, k, value, std_dev, corr, ov, os, on, og, detail,
        )
    }
}
/// Propagates measured inputs (parameters, then x) through routine 0 to 8; `deriv` nonzero adds the derivative output.
/// # Safety
/// Serialize calls. Pointers must be valid for the item counts of the C uncertainty ABI; `corr` and `og` may be null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orthopoly_wasm_propagate(
    routine: u32,
    deriv: u32,
    n: usize,
    value: *const f64,
    std_dev: *const f64,
    corr: *const f64,
    ov: *mut f64,
    os: *mut f64,
    on: *mut u32,
    og: *mut f64,
) -> i32 {
    let table: [Propagate<f64>; 18] = [
        capi::uncertain::rm_orthopoly_legendre_p_propagate,
        capi::uncertain::rm_orthopoly_legendre_p_with_derivative_propagate,
        capi::uncertain::rm_orthopoly_chebyshev_t_propagate,
        capi::uncertain::rm_orthopoly_chebyshev_t_with_derivative_propagate,
        capi::uncertain::rm_orthopoly_chebyshev_u_propagate,
        capi::uncertain::rm_orthopoly_chebyshev_u_with_derivative_propagate,
        capi::uncertain::rm_orthopoly_hermite_h_propagate,
        capi::uncertain::rm_orthopoly_hermite_h_with_derivative_propagate,
        capi::uncertain::rm_orthopoly_hermite_he_propagate,
        capi::uncertain::rm_orthopoly_hermite_he_with_derivative_propagate,
        capi::uncertain::rm_orthopoly_laguerre_l_propagate,
        capi::uncertain::rm_orthopoly_laguerre_l_with_derivative_propagate,
        capi::uncertain::rm_orthopoly_gen_laguerre_l_propagate,
        capi::uncertain::rm_orthopoly_gen_laguerre_l_with_derivative_propagate,
        capi::uncertain::rm_orthopoly_gegenbauer_c_propagate,
        capi::uncertain::rm_orthopoly_gegenbauer_c_with_derivative_propagate,
        capi::uncertain::rm_orthopoly_jacobi_p_propagate,
        capi::uncertain::rm_orthopoly_jacobi_p_with_derivative_propagate,
    ];
    let index = routine as usize * 2 + usize::from(deriv != 0);
    let detail = BUFFERS.error.get();
    if let Some(f) = table.get(index) {
        // SAFETY: the caller guarantees valid arrays and serialization.
        return unsafe { f(n, value, std_dev, corr, ov, os, on, og, detail) };
    }
    // SAFETY: the static error record is valid for writes.
    unsafe {
        detail.write(blank(RM_ORTHOPOLY_WASM_UNKNOWN_ROUTINE));
        RM_ORTHOPOLY_WASM_UNKNOWN_ROUTINE
    }
}
/// Propagates measured inputs (parameters, then x) through routine 0 to 8; `deriv` nonzero adds the derivative output.
/// # Safety
/// Serialize calls. Pointers must be valid for the item counts of the C uncertainty ABI; `corr` and `og` may be null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_orthopoly_wasm_propagate_f32(
    routine: u32,
    deriv: u32,
    n: usize,
    value: *const f32,
    std_dev: *const f32,
    corr: *const f32,
    ov: *mut f32,
    os: *mut f32,
    on: *mut u32,
    og: *mut f32,
) -> i32 {
    let table: [Propagate<f32>; 18] = [
        capi::uncertain::rm_orthopoly_legendre_p_propagate_f32,
        capi::uncertain::rm_orthopoly_legendre_p_with_derivative_propagate_f32,
        capi::uncertain::rm_orthopoly_chebyshev_t_propagate_f32,
        capi::uncertain::rm_orthopoly_chebyshev_t_with_derivative_propagate_f32,
        capi::uncertain::rm_orthopoly_chebyshev_u_propagate_f32,
        capi::uncertain::rm_orthopoly_chebyshev_u_with_derivative_propagate_f32,
        capi::uncertain::rm_orthopoly_hermite_h_propagate_f32,
        capi::uncertain::rm_orthopoly_hermite_h_with_derivative_propagate_f32,
        capi::uncertain::rm_orthopoly_hermite_he_propagate_f32,
        capi::uncertain::rm_orthopoly_hermite_he_with_derivative_propagate_f32,
        capi::uncertain::rm_orthopoly_laguerre_l_propagate_f32,
        capi::uncertain::rm_orthopoly_laguerre_l_with_derivative_propagate_f32,
        capi::uncertain::rm_orthopoly_gen_laguerre_l_propagate_f32,
        capi::uncertain::rm_orthopoly_gen_laguerre_l_with_derivative_propagate_f32,
        capi::uncertain::rm_orthopoly_gegenbauer_c_propagate_f32,
        capi::uncertain::rm_orthopoly_gegenbauer_c_with_derivative_propagate_f32,
        capi::uncertain::rm_orthopoly_jacobi_p_propagate_f32,
        capi::uncertain::rm_orthopoly_jacobi_p_with_derivative_propagate_f32,
    ];
    let index = routine as usize * 2 + usize::from(deriv != 0);
    let detail = BUFFERS.error.get();
    if let Some(f) = table.get(index) {
        // SAFETY: the caller guarantees valid arrays and serialization.
        return unsafe { f(n, value, std_dev, corr, ov, os, on, og, detail) };
    }
    // SAFETY: the static error record is valid for writes.
    unsafe {
        detail.write(blank(RM_ORTHOPOLY_WASM_UNKNOWN_ROUTINE));
        RM_ORTHOPOLY_WASM_UNKNOWN_ROUTINE
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ricemath_orthopoly::*;
    use std::ffi::CStr;
    fn error_record() -> RmOrthopolyError {
        // SAFETY: this single test serializes access to the initialized static error record.
        unsafe { rm_orthopoly_wasm_error_ptr().read() }
    }

    fn error_name() -> Vec<u8> {
        let record = error_record();
        // SAFETY: the C API writes a zero-terminated name into the fixed record array.
        unsafe { CStr::from_ptr(record.name.as_ptr()) }
            .to_bytes()
            .to_vec()
    }

    macro_rules! evaluations {
        ($t:ty, $ptr:ident, $v:ident, $d:ident, $all:ident, $a:expr, $b:expr, $x:expr; $($code:literal => $cv:ident, $cd:ident, $ca:ident($($param:expr),*);)*) => {$( {
            let expected: $t = $cv(5,$($param,)*$x).unwrap();
            assert_eq!({
                // SAFETY: the single test serializes buffers; arrays are distinct and valid or null for a rejected selector.
                unsafe { $v($code,5,$a,$b,$x) }
            },0); assert_eq!(pair()[0].to_bits(),expected.to_bits());
            let (value,derivative): ($t,$t) = $cd(5,$($param,)*$x).unwrap();
            assert_eq!({
                // SAFETY: the single test serializes buffers; arrays are distinct and valid or null for a rejected selector.
                unsafe { $d($code,5,$a,$b,$x) }
            },0);
            assert_eq!(pair()[0].to_bits(),value.to_bits()); assert_eq!(pair()[1].to_bits(),derivative.to_bits());
            let (mut out,mut expected): ([$t;6],[$t;6]) = ([0.0;6],[0.0;6]);
            $ca($($param,)*$x,&mut expected).unwrap(); assert_eq!({
                // SAFETY: the single test serializes buffers; arrays are distinct and valid or null for a rejected selector.
                unsafe { $all($code,$a,$b,$x,out.as_mut_ptr(),6) }
            },0);
            for (got,want) in out.iter().zip(expected) { assert_eq!(got.to_bits(),want.to_bits()); }
        } )*};
    }
    macro_rules! check {
        ($t:ty, $ptr:ident; $v:ident, $d:ident, $all:ident, $check:ident, $support:ident, $sym:ident, $rc:ident, $rt:ident, $series:ident, $gauss:ident, $from:ident, $discrete:ident) => {{

            fn pair() -> [$t; 2] {
                let ptr = $ptr();
                // SAFETY: the exported pointer names two initialized slots, accessed by this single test.
                unsafe { ptr.cast::<[$t; 2]>().read() }
            }
            fn evaluation_checks() {
                let (a, b, x): ($t, $t, $t) =
                    (0.5, -0.25, 0.3);

                // Given each routine code, when evaluated, then all three forms match core bits.
                evaluations!($t,$ptr,$v,$d,$all,a,b,x;
                    0 => legendre_p, legendre_p_with_derivative, legendre_p_all();
                    1 => chebyshev_t, chebyshev_t_with_derivative, chebyshev_t_all();
                    2 => chebyshev_u, chebyshev_u_with_derivative, chebyshev_u_all();
                    3 => hermite_h, hermite_h_with_derivative, hermite_h_all();
                    4 => hermite_he, hermite_he_with_derivative, hermite_he_all();
                    5 => laguerre_l, laguerre_l_with_derivative, laguerre_l_all();
                    6 => gen_laguerre_l, gen_laguerre_l_with_derivative, gen_laguerre_l_all(a);
                    7 => gegenbauer_c, gegenbauer_c_with_derivative, gegenbauer_c_all(a);
                    8 => jacobi_p, jacobi_p_with_derivative, jacobi_p_all(a,b);
                );
            }
            fn family_checks() {
                let (a, b): ($t, $t) = (0.5, -0.25);
                let bits = |xs: &[$t]| xs.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
                for code in 0..8 {
                    let f = match code {
                        0 => Family::Legendre,
                        1 => Family::ChebyshevT,
                        2 => Family::ChebyshevU,
                        3 => Family::HermiteH,
                        4 => Family::HermiteHe,
                        5 => Family::Laguerre { alpha: a },
                        6 => Family::Gegenbauer { lambda: a },
                        _ => Family::Jacobi { alpha: a, beta: b },
                    };
                    f.check().unwrap();
                    assert_eq!(
                        {
                            // SAFETY: the single test serializes buffers; arrays are distinct and valid or null for a rejected selector.
                            unsafe { $check(code, a, b) }
                        },
                        0
                    );
                    assert_eq!(
                        {
                            // SAFETY: the single test serializes buffers; arrays are distinct and valid or null for a rejected selector.
                            unsafe { $support(code, a, b) }
                        },
                        0
                    );
                    let (lo, hi) = f.support();
                    assert_eq!(bits(&pair()), bits(&[lo, hi]));
                    assert_eq!(
                        {
                            // SAFETY: the single test serializes buffers; arrays are distinct and valid or null for a rejected selector.
                            unsafe { $sym(code, a, b) }
                        },
                        0
                    );
                    assert_eq!(
                        pair()[0].to_bits(),
                        <$t>::from(u8::from(f.is_symmetric())).to_bits()
                    );
                    let (al, be) = recurrence_coefficients(f, 3).unwrap();
                    assert_eq!(
                        {
                            // SAFETY: the single test serializes buffers; arrays are distinct and valid or null for a rejected selector.
                            unsafe { $rc(code, a, b, 3) }
                        },
                        0
                    );
                    assert_eq!(bits(&pair()), bits(&[al, be]));
                    let (mut al, mut be, mut ea, mut eb) = ([0.0; 8], [0.0; 8], [0.0; 8], [0.0; 8]);
                    recurrence_table(f, &mut ea, &mut eb).unwrap();
                    assert_eq!(
                        {
                            // SAFETY: the single test serializes buffers; arrays are distinct and valid or null for a rejected selector.
                            unsafe { $rt(code, a, b, al.as_mut_ptr(), be.as_mut_ptr(), 8) }
                        },
                        0
                    );
                    assert_eq!(bits(&al), bits(&ea));
                    assert_eq!(bits(&be), bits(&eb));
                }
            }
            fn series_checks() {
                for kind in 0..2 {
                    let coeffs: [$t; 3] = [1.0, 2.0, 3.0];
                    let expected = if kind == 0 {
                        chebyshev_series(&coeffs, 0.5)
                    } else {
                        legendre_series(&coeffs, 0.5)
                    }
                    .unwrap();
                    assert_eq!(
                        {
                            // SAFETY: the single test serializes buffers; arrays are distinct and valid or null for a rejected selector.
                            unsafe { $series(kind, coeffs.as_ptr(), 3, 0.5) }
                        },
                        0
                    );
                    assert_eq!(pair()[0].to_bits(), expected.to_bits());
                }
            }
            fn quadrature_checks() {
                let (a, b): ($t, $t) = (0.5, -0.25);
                let bits = |xs: &[$t]| xs.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
                let (mut nodes, mut weights, mut work, mut en, mut ew, mut scratch) =
                    ([0.0; 5], [0.0; 5], [0.0; 5], [0.0; 5], [0.0; 5], [0.0; 5]);
                for rule in 0..11 {
                    match rule {
                        0 => gauss_legendre(&mut en, &mut ew),
                        1 => gauss_chebyshev_t(&mut en, &mut ew),
                        2 => gauss_chebyshev_u(&mut en, &mut ew),
                        3 => gauss_lobatto_legendre(&mut en, &mut ew),
                        4 => gauss_radau_legendre(&mut en, &mut ew),
                        5 => gauss_hermite(&mut en, &mut ew, &mut scratch),
                        6 => gauss_hermite_e(&mut en, &mut ew, &mut scratch),
                        7 => gauss_laguerre(&mut en, &mut ew, &mut scratch),
                        8 => gauss_gen_laguerre(a, &mut en, &mut ew, &mut scratch),
                        9 => gauss_gegenbauer(a, &mut en, &mut ew, &mut scratch),
                        10 => gauss_jacobi(a, b, &mut en, &mut ew, &mut scratch),
                        _ => unreachable!(),
                    }
                    .unwrap();
                    let wp = if rule < 5 {
                        core::ptr::null_mut()
                    } else {
                        work.as_mut_ptr()
                    };
                    assert_eq!(
                        {
                            // SAFETY: the single test serializes buffers; arrays are distinct and valid or null for a rejected selector.
                            unsafe {
                                $gauss(
                                    rule,
                                    a,
                                    b,
                                    nodes.as_mut_ptr(),
                                    weights.as_mut_ptr(),
                                    wp,
                                    5,
                                )
                            }
                        },
                        0
                    );
                    assert_eq!(bits(&nodes), bits(&en));
                    assert_eq!(bits(&weights), bits(&ew));
                }
                let (mut al, mut be) = ([0.0; 5], [0.0; 5]);
                recurrence_table(Family::Legendre, &mut al, &mut be).unwrap();
                gauss_from_recurrence(&al, &be, &mut en, &mut ew, &mut scratch).unwrap();
                assert_eq!(
                    {
                        // SAFETY: the single test serializes buffers; arrays are distinct and valid or null for a rejected selector.
                        unsafe {
                            $from(
                                al.as_ptr(),
                                be.as_ptr(),
                                nodes.as_mut_ptr(),
                                weights.as_mut_ptr(),
                                work.as_mut_ptr(),
                                5,
                            )
                        }
                    },
                    0
                );
                assert_eq!(bits(&nodes), bits(&en));
                assert_eq!(bits(&weights), bits(&ew));
            }
            fn discrete_checks() {
                let (mut nodes, mut weights, mut al, mut be): (
                    [$t; 5],
                    [$t; 5],
                    [$t; 5],
                    [$t; 5],
                ) = ([0.0; 5], [0.0; 5], [0.0; 5], [0.0; 5]);
                let bits = |xs: &[$t]| xs.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
                gauss_legendre(&mut nodes, &mut weights).unwrap();
                for method in 0..2 {
                    let (mut ea, mut eb, mut work, mut scratch) =
                        ([0.0; 5], [0.0; 5], [0.0; 10], [0.0; 10]);
                    if method == 0 {
                        stieltjes(&nodes, &weights, &mut ea, &mut eb, &mut scratch)
                    } else {
                        lanczos(&nodes, &weights, &mut ea, &mut eb, &mut scratch)
                    }
                    .unwrap();
                    assert_eq!(
                        {
                            // SAFETY: the single test serializes buffers; arrays are distinct and valid or null for a rejected selector.
                            unsafe {
                                $discrete(
                                    method,
                                    nodes.as_ptr(),
                                    weights.as_ptr(),
                                    5,
                                    al.as_mut_ptr(),
                                    be.as_mut_ptr(),
                                    5,
                                    work.as_mut_ptr(),
                                )
                            }
                        },
                        0
                    );
                    assert_eq!(bits(&al), bits(&ea));
                    assert_eq!(bits(&be), bits(&eb));
                }
            }
            fn rejection_checks() {
                let (a, b, x): ($t, $t, $t) =
                    (0.5, -0.25, 0.3);
                let bits = |xs: &[$t]| xs.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
                // Given rejected selectors or NaN, then results persist and details describe the failure.
                let old = bits(&pair());
                for selector in 0..6 {
                    let status = match selector {
                        0 => {
                            // SAFETY: the single test serializes buffers; arrays are distinct and valid or null for a rejected selector.
                            unsafe { $v(9, 5, a, b, x) }
                        }
                        1 => {
                            // SAFETY: the single test serializes buffers; arrays are distinct and valid or null for a rejected selector.
                            unsafe { $d(9, 5, a, b, x) }
                        }
                        2 => {
                            // SAFETY: the single test serializes buffers; arrays are distinct and valid or null for a rejected selector.
                            unsafe { $all(9, a, b, x, core::ptr::null_mut(), 0) }
                        }
                        3 => {
                            // SAFETY: the single test serializes buffers; arrays are distinct and valid or null for a rejected selector.
                            unsafe { $series(2, core::ptr::null(), 0, x) }
                        }
                        4 => {
                            // SAFETY: the single test serializes buffers; arrays are distinct and valid or null for a rejected selector.
                            unsafe {
                                $gauss(
                                    11,
                                    a,
                                    b,
                                    core::ptr::null_mut(),
                                    core::ptr::null_mut(),
                                    core::ptr::null_mut(),
                                    5,
                                )
                            }
                        }
                        _ => {
                            // SAFETY: the single test serializes buffers; arrays are distinct and valid or null for a rejected selector.
                            unsafe {
                                $discrete(
                                    2,
                                    core::ptr::null(),
                                    core::ptr::null(),
                                    5,
                                    core::ptr::null_mut(),
                                    core::ptr::null_mut(),
                                    5,
                                    core::ptr::null_mut(),
                                )
                            }
                        }
                    };
                    assert_eq!(status, 100);
                    assert_eq!(bits(&pair()), old);
                    assert_eq!(error_record(), blank(100));
                }
                assert_eq!(
                    {
                        // SAFETY: the single test serializes buffers; arrays are distinct and valid or null for a rejected selector.
                        unsafe { $v(0, 5, a, b, <$t>::NAN) }
                    },
                    1
                );
                assert_eq!(bits(&pair()), old);
                assert_eq!((error_record()).status, 1);
                assert_eq!(error_name().as_slice(), b"x");
            }
            fn memory_and_metadata_checks() {
                let p = rm_orthopoly_wasm_alloc(64);
                assert!(!p.is_null());
                assert_eq!(p as usize % 8, 0);
                {
                    // SAFETY: the live allocation has 64 writable bytes.
                    unsafe { core::ptr::write_bytes(p, 0xa5, 64) }
                };
                assert_eq!(
                    {
                        // SAFETY: byte 63 lies within the live 64-byte allocation.
                        let last = unsafe { p.add(63) };
                        // SAFETY: the allocation was initialized above.
                        unsafe { last.read() }
                    },
                    0xa5
                );
                {
                    // SAFETY: the pointer matches the live allocation, or is null.
                    unsafe { rm_orthopoly_wasm_free(p, 64) }
                };
                assert!(rm_orthopoly_wasm_alloc(0).is_null());
                {
                    // SAFETY: the pointer matches the live allocation, or is null.
                    unsafe { rm_orthopoly_wasm_free(core::ptr::null_mut(), 64) }
                };
                {
                    // SAFETY: the pointer matches the live allocation, or is null.
                    unsafe { rm_orthopoly_wasm_free(core::ptr::null_mut(), 0) }
                };
                for (status, name) in [(0, "ok"), (1, "invalid_input"), (100, "unknown_routine")] {
                    assert_eq!(
                        {
                            // SAFETY: the metadata pointer names a static zero-terminated string.
                            unsafe { CStr::from_ptr(rm_orthopoly_wasm_status_name(status)) }
                        }
                        .to_str()
                        .unwrap(),
                        name
                    );
                }
                assert_eq!(
                    {
                        // SAFETY: the metadata pointer names a static zero-terminated string.
                        unsafe { CStr::from_ptr(rm_orthopoly_wasm_version()) }
                    }
                    .to_str()
                    .unwrap(),
                    VERSION
                );
                assert_eq!(rm_orthopoly_wasm_max_order(), 1_048_576);
            }
            evaluation_checks();
            family_checks();
            series_checks();
            quadrature_checks();
            discrete_checks();
            rejection_checks();
            memory_and_metadata_checks();
        }};
    }
    #[test]
    fn exports_match_core_and_boundary_contract() {
        check!(f64, rm_orthopoly_wasm_result_ptr; rm_orthopoly_wasm_value, rm_orthopoly_wasm_value_with_derivative, rm_orthopoly_wasm_value_all, rm_orthopoly_wasm_family_check, rm_orthopoly_wasm_family_support, rm_orthopoly_wasm_family_is_symmetric, rm_orthopoly_wasm_recurrence_coefficients, rm_orthopoly_wasm_recurrence_table, rm_orthopoly_wasm_series, rm_orthopoly_wasm_gauss, rm_orthopoly_wasm_gauss_from_recurrence, rm_orthopoly_wasm_discrete);
        check!(f32, rm_orthopoly_wasm_result_ptr_f32; rm_orthopoly_wasm_value_f32, rm_orthopoly_wasm_value_with_derivative_f32, rm_orthopoly_wasm_value_all_f32, rm_orthopoly_wasm_family_check_f32, rm_orthopoly_wasm_family_support_f32, rm_orthopoly_wasm_family_is_symmetric_f32, rm_orthopoly_wasm_recurrence_coefficients_f32, rm_orthopoly_wasm_recurrence_table_f32, rm_orthopoly_wasm_series_f32, rm_orthopoly_wasm_gauss_f32, rm_orthopoly_wasm_gauss_from_recurrence_f32, rm_orthopoly_wasm_discrete_f32);
    }
}
