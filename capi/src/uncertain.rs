//! Optional C uncertainty ABI: the lower-level `_propagate` exports.
//!
//! Inputs are `const` arrays of value, standard deviation and an optional row-major correlation
//! matrix, in the order of the plain function (parameters, then `x`). Outputs are arrays of value,
//! standard deviation, note and an optional row-major gradient (one row per output). Status 0
//! writes every output; any other status leaves all output memory untouched. An output with no
//! valid standard deviation (note kind 2) has NaN value, standard deviation and gradient while
//! another output remains; when no output remains the call fails with status 12.
//!
//! Note encoding: `kind | (input_index + 1) << 8`. Kind 0 is no note, 1 is `near_limit`, 2 is
//! unavailable. `rm_orthopoly_note_text` gives static text.
use super::RM_ORTHOPOLY_UNKNOWN_FAMILY;
use super::{
    RM_ORTHOPOLY_NULL_POINTER, RM_ORTHOPOLY_OK, RM_ORTHOPOLY_PANIC, RM_ORTHOPOLY_UNKNOWN_ERROR,
    RmOrthopolyError, blank, error_detail, finish, text_bytes,
};
use core::ffi::c_char;
use core::panic::AssertUnwindSafe;
use ricemath_orthopoly::{
    Float, Propagated, Unavailable, UncertainError, WarningKind, chebyshev_t_propagate,
    chebyshev_t_with_derivative_propagate, chebyshev_u_with_derivative_propagate,
    gegenbauer_c_propagate, gegenbauer_c_with_derivative_propagate, gen_laguerre_l_propagate,
    gen_laguerre_l_with_derivative_propagate, hermite_h_propagate,
    hermite_h_with_derivative_propagate, hermite_he_propagate,
    hermite_he_with_derivative_propagate, jacobi_p_propagate, jacobi_p_with_derivative_propagate,
    laguerre_l_propagate, laguerre_l_with_derivative_propagate, legendre_p_propagate,
    legendre_p_with_derivative_propagate, recurrence_coefficients_propagate,
};
use std::panic::catch_unwind;

/// A standard deviation is negative, infinite or NaN; the detail name is `std_dev`.
pub const RM_ORTHOPOLY_BAD_STD_DEV: i32 = 10;
/// The correlation matrix is not symmetric, has a diagonal other than 1 or is not positive semidefinite.
pub const RM_ORTHOPOLY_BAD_CORRELATION: i32 = 11;
/// No output has a valid standard deviation.
pub const RM_ORTHOPOLY_UNAVAILABLE: i32 = 12;

/// Note kind: no note.
pub const RM_ORTHOPOLY_NOTE_NONE: u32 = 0;
/// Note kind: an input interval reaches its limit or a corner.
pub const RM_ORTHOPOLY_NOTE_NEAR_LIMIT: u32 = 1;
/// Note kind: the output is unavailable.
pub const RM_ORTHOPOLY_NOTE_UNAVAILABLE: u32 = 2;

fn note_of(kind: u32, index: usize) -> u32 {
    kind | ((u32::try_from(index).unwrap_or(0) + 1) << 8)
}

struct Out<T, const N: usize> {
    v: T,
    s: T,
    note: u32,
    g: [T; N],
}

fn to_out<T: Float, const N: usize>(
    r: Result<Propagated<T, N>, Unavailable>,
    names: &[&str; N],
) -> Out<T, N> {
    if let Ok(p) = r {
        let mut note = RM_ORTHOPOLY_NOTE_NONE;
        match p.output.warning {
            Some(w) if w.kind == WarningKind::NearLimit => {
                let i = names.iter().position(|n| *n == w.input).unwrap_or(0);
                note = note_of(RM_ORTHOPOLY_NOTE_NEAR_LIMIT, i);
            }
            _ => {}
        }
        return Out {
            v: p.output.value,
            s: p.output.std_dev,
            note,
            g: p.gradient,
        };
    }
    let nan = T::from_f64(f64::NAN);
    Out {
        v: nan,
        s: nan,
        note: note_of(RM_ORTHOPOLY_NOTE_UNAVAILABLE, 0),
        g: [nan; N],
    }
}

/// Copies two parts into a zero-terminated reason array without heap memory.
/// Same result as `text_bytes` of the joined text: at most 63 bytes, then a zero.
fn text_pair(first: &str, second: &str) -> [c_char; 64] {
    let mut bytes = [0; 64];
    for (dst, src) in bytes
        .iter_mut()
        .take(63)
        .zip(first.bytes().chain(second.bytes()))
    {
        *dst = c_char::from_ne_bytes([src]);
    }
    bytes
}

fn uerror_detail(e: UncertainError) -> RmOrthopolyError {
    let mut d = blank(RM_ORTHOPOLY_UNKNOWN_ERROR);
    match e {
        UncertainError::BadStdDev { input } => {
            d.status = RM_ORTHOPOLY_BAD_STD_DEV;
            d.name = text_bytes("std_dev");
            d.reason = text_pair(input, " is negative, infinite or NaN");
        }
        UncertainError::BadCorrelation { reason } => {
            d.status = RM_ORTHOPOLY_BAD_CORRELATION;
            d.name = text_bytes("corr");
            d.reason = text_bytes(reason);
        }
        UncertainError::Unavailable(u) => {
            d.status = RM_ORTHOPOLY_UNAVAILABLE;
            d.reason = text_bytes(u.reason);
        }
        UncertainError::Plain(p) => d = error_detail(p),
        _ => {}
    }
    d
}

type Call<'a, T, const N: usize, const K: usize> =
    &'a dyn Fn(&[T; N], &[T; N], Option<&[[T; N]; N]>) -> Result<[Out<T, N>; K], UncertainError>;

struct Io<T> {
    value: *const T,
    std_dev: *const T,
    corr: *const T,
    out_value: *mut T,
    out_std_dev: *mut T,
    out_note: *mut u32,
    out_grad: *mut T,
}

/// Runs one propagation; nothing is written unless the whole call succeeds.
unsafe fn run<T: Float, const N: usize, const K: usize>(
    detail: *mut RmOrthopolyError,
    io: &Io<T>,
    call: Call<'_, T, N, K>,
) -> i32 {
    let missing = io.value.is_null()
        || io.std_dev.is_null()
        || io.out_value.is_null()
        || io.out_std_dev.is_null()
        || io.out_note.is_null();
    if missing {
        // SAFETY: detail satisfies the caller's C boundary contract.
        return unsafe { finish(detail, blank(RM_ORTHOPOLY_NULL_POINTER)) };
    }
    let result = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: the caller guarantees `value` and `std_dev` hold N items.
        let vs = unsafe { core::slice::from_raw_parts(io.value, N) };
        // SAFETY: as above.
        let ss = unsafe { core::slice::from_raw_parts(io.std_dev, N) };
        let cs = if io.corr.is_null() {
            None
        } else {
            // SAFETY: the caller guarantees a non-null `corr` holds N*N items, row-major.
            Some(unsafe { core::slice::from_raw_parts(io.corr, N * N) })
        };
        let at = |a: &[T], i: usize| a.get(i).copied().unwrap_or(T::ZERO);
        let v: [T; N] = core::array::from_fn(|i| at(vs, i));
        let s: [T; N] = core::array::from_fn(|i| at(ss, i));
        let c: Option<[[T; N]; N]> =
            cs.map(|m| core::array::from_fn(|i| core::array::from_fn(|j| at(m, i * N + j))));
        match call(&v, &s, c.as_ref()) {
            Ok(outs) => {
                // SAFETY: the caller guarantees K items in each output array.
                let ov = unsafe { core::slice::from_raw_parts_mut(io.out_value, K) };
                // SAFETY: as above.
                let os = unsafe { core::slice::from_raw_parts_mut(io.out_std_dev, K) };
                // SAFETY: as above.
                let on = unsafe { core::slice::from_raw_parts_mut(io.out_note, K) };
                let mut og: &mut [T] = &mut [];
                if !io.out_grad.is_null() {
                    // SAFETY: the caller guarantees K*N gradient items when non-null.
                    og = unsafe { core::slice::from_raw_parts_mut(io.out_grad, K * N) };
                }
                for (k, o) in outs.iter().enumerate() {
                    for (dst, src) in ov.iter_mut().skip(k).zip([o.v]) {
                        *dst = src;
                    }
                    for (dst, src) in os.iter_mut().skip(k).zip([o.s]) {
                        *dst = src;
                    }
                    for (dst, src) in on.iter_mut().skip(k).zip([o.note]) {
                        *dst = src;
                    }
                    for (dst, src) in og.iter_mut().skip(k * N).zip(o.g) {
                        *dst = src;
                    }
                }
                blank(RM_ORTHOPOLY_OK)
            }
            Err(e) => uerror_detail(e),
        }
    }));
    let result = result.unwrap_or_else(|_| blank(RM_ORTHOPOLY_PANIC));
    // SAFETY: detail satisfies the caller's C boundary contract.
    unsafe { finish(detail, result) }
}

macro_rules! export_one {
    ($t:ty, $name:ident, $n:literal, $k:literal, |$v:ident, $s:ident, $c:ident, $ord:ident| $body:expr) => {
        /// Propagates uncertainty; see the header for the arrays and the note encoding.
        /// # Safety
        /// Non-null pointers must be aligned and valid for the documented item counts; outputs must not overlap inputs.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            n: usize,
            value: *const $t,
            std_dev: *const $t,
            corr: *const $t,
            out_value: *mut $t,
            out_std_dev: *mut $t,
            out_note: *mut u32,
            out_grad: *mut $t,
            detail: *mut RmOrthopolyError,
        ) -> i32 {
            let io = Io {
                value,
                std_dev,
                corr,
                out_value,
                out_std_dev,
                out_note,
                out_grad,
            };
            // SAFETY: pointers satisfy the documented C boundary contract.
            unsafe {
                run::<$t, $n, $k>(detail, &io, &|$v, $s, $c| {
                    let $ord = n;
                    $body
                })
            }
        }
    };
}

macro_rules! single {
    ($f:ident, $n64:ident, $n32:ident, $n:literal, [$($nm:literal),+]) => {
        export_one!(f64, $n64, $n, 1, |v, s, c, ord| $f(ord, v, s, c).map(|p| [to_out(Ok(p), &[$($nm),+])]));
        export_one!(f32, $n32, $n, 1, |v, s, c, ord| $f(ord, v, s, c).map(|p| [to_out(Ok(p), &[$($nm),+])]));
    };
}
macro_rules! double {
    ($f:ident, $n64:ident, $n32:ident, $n:literal, [$($nm:literal),+]) => {
        export_one!(f64, $n64, $n, 2, |v, s, c, ord| $f(ord, v, s, c).map(|p| [to_out(p.value, &[$($nm),+]), to_out(p.derivative, &[$($nm),+])]));
        export_one!(f32, $n32, $n, 2, |v, s, c, ord| $f(ord, v, s, c).map(|p| [to_out(p.value, &[$($nm),+]), to_out(p.derivative, &[$($nm),+])]));
    };
}

export_one!(
    f64,
    rm_orthopoly_chebyshev_u_propagate,
    1,
    1,
    |v, s, c, ord| {
        chebyshev_u_with_derivative_propagate(ord, v, s, c)
            .and_then(|p| p.value.map_err(UncertainError::Unavailable))
            .map(|p| [to_out(Ok(p), &["x"])])
    }
);
export_one!(
    f32,
    rm_orthopoly_chebyshev_u_propagate_f32,
    1,
    1,
    |v, s, c, ord| {
        chebyshev_u_with_derivative_propagate(ord, v, s, c)
            .and_then(|p| p.value.map_err(UncertainError::Unavailable))
            .map(|p| [to_out(Ok(p), &["x"])])
    }
);
single!(
    chebyshev_t_propagate,
    rm_orthopoly_chebyshev_t_propagate,
    rm_orthopoly_chebyshev_t_propagate_f32,
    1,
    ["x"]
);
single!(
    legendre_p_propagate,
    rm_orthopoly_legendre_p_propagate,
    rm_orthopoly_legendre_p_propagate_f32,
    1,
    ["x"]
);
single!(
    hermite_h_propagate,
    rm_orthopoly_hermite_h_propagate,
    rm_orthopoly_hermite_h_propagate_f32,
    1,
    ["x"]
);
single!(
    hermite_he_propagate,
    rm_orthopoly_hermite_he_propagate,
    rm_orthopoly_hermite_he_propagate_f32,
    1,
    ["x"]
);
single!(
    laguerre_l_propagate,
    rm_orthopoly_laguerre_l_propagate,
    rm_orthopoly_laguerre_l_propagate_f32,
    1,
    ["x"]
);
single!(
    gegenbauer_c_propagate,
    rm_orthopoly_gegenbauer_c_propagate,
    rm_orthopoly_gegenbauer_c_propagate_f32,
    2,
    ["lambda", "x"]
);
single!(
    gen_laguerre_l_propagate,
    rm_orthopoly_gen_laguerre_l_propagate,
    rm_orthopoly_gen_laguerre_l_propagate_f32,
    2,
    ["alpha", "x"]
);
single!(
    jacobi_p_propagate,
    rm_orthopoly_jacobi_p_propagate,
    rm_orthopoly_jacobi_p_propagate_f32,
    3,
    ["alpha", "beta", "x"]
);
double!(
    chebyshev_t_with_derivative_propagate,
    rm_orthopoly_chebyshev_t_with_derivative_propagate,
    rm_orthopoly_chebyshev_t_with_derivative_propagate_f32,
    1,
    ["x"]
);
double!(
    legendre_p_with_derivative_propagate,
    rm_orthopoly_legendre_p_with_derivative_propagate,
    rm_orthopoly_legendre_p_with_derivative_propagate_f32,
    1,
    ["x"]
);
double!(
    hermite_h_with_derivative_propagate,
    rm_orthopoly_hermite_h_with_derivative_propagate,
    rm_orthopoly_hermite_h_with_derivative_propagate_f32,
    1,
    ["x"]
);
double!(
    hermite_he_with_derivative_propagate,
    rm_orthopoly_hermite_he_with_derivative_propagate,
    rm_orthopoly_hermite_he_with_derivative_propagate_f32,
    1,
    ["x"]
);
double!(
    laguerre_l_with_derivative_propagate,
    rm_orthopoly_laguerre_l_with_derivative_propagate,
    rm_orthopoly_laguerre_l_with_derivative_propagate_f32,
    1,
    ["x"]
);
double!(
    gegenbauer_c_with_derivative_propagate,
    rm_orthopoly_gegenbauer_c_with_derivative_propagate,
    rm_orthopoly_gegenbauer_c_with_derivative_propagate_f32,
    2,
    ["lambda", "x"]
);
double!(
    gen_laguerre_l_with_derivative_propagate,
    rm_orthopoly_gen_laguerre_l_with_derivative_propagate,
    rm_orthopoly_gen_laguerre_l_with_derivative_propagate_f32,
    2,
    ["alpha", "x"]
);
double!(
    jacobi_p_with_derivative_propagate,
    rm_orthopoly_jacobi_p_with_derivative_propagate,
    rm_orthopoly_jacobi_p_with_derivative_propagate_f32,
    3,
    ["alpha", "beta", "x"]
);
double!(
    chebyshev_u_with_derivative_propagate,
    rm_orthopoly_chebyshev_u_with_derivative_propagate,
    rm_orthopoly_chebyshev_u_with_derivative_propagate_f32,
    1,
    ["x"]
);

macro_rules! recurrence_export {
    ($t:ty, $name:ident) => {
        /// Propagates uncertainty of `recurrence_coefficients`. Inputs: the two family parameters `a`, `b`
        /// (a parameter the family does not use is exact); outputs: `alpha_k` then `beta_k`, and an optional
        /// 2 x 2 row-major gradient (one row per output). Status 9 for an unknown family.
        /// # Safety
        /// Non-null pointers must be aligned and valid for the documented item counts; outputs must not overlap inputs.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            family_code: i32,
            k: usize,
            value: *const $t,
            std_dev: *const $t,
            corr: *const $t,
            out_value: *mut $t,
            out_std_dev: *mut $t,
            out_note: *mut u32,
            out_grad: *mut $t,
            detail: *mut RmOrthopolyError,
        ) -> i32 {
            if super::family::<$t>(family_code, <$t>::default(), <$t>::default()).is_none() {
                // SAFETY: detail satisfies the caller's C boundary contract.
                return unsafe { finish(detail, blank(RM_ORTHOPOLY_UNKNOWN_FAMILY)) };
            }
            let io = Io {
                value,
                std_dev,
                corr,
                out_value,
                out_std_dev,
                out_note,
                out_grad,
            };
            // SAFETY: pointers satisfy the documented C boundary contract.
            unsafe {
                run::<$t, 2, 2>(detail, &io, &|v, s, c| {
                    let names = ["alpha", "beta"];
                    match super::family(family_code, v[0], v[1]) {
                        Some(f) => recurrence_coefficients_propagate(f, k, s, c)
                            .map(|p| [to_out(p.alpha, &names), to_out(p.beta, &names)]),
                        None => Err(UncertainError::Plain(
                            ricemath_orthopoly::Error::InvalidInput {
                                name: "family",
                                reason: "unknown family",
                            },
                        )),
                    }
                })
            }
        }
    };
}
recurrence_export!(f64, rm_orthopoly_recurrence_coefficients_propagate);
recurrence_export!(f32, rm_orthopoly_recurrence_coefficients_propagate_f32);

const TEXTS: [&str; 7] = [
    "no note\0",
    "near_limit: input 1 is within 2 standard deviations of its limit or a corner\0",
    "near_limit: input 2 is within 2 standard deviations of its limit or a corner\0",
    "near_limit: input 3 is within 2 standard deviations of its limit or a corner\0",
    "unavailable: this output has no valid standard deviation\0",
    "unknown note\0",
    "jump: the output changes by more than its uncertainty across a seam\0",
];

/// Static text for an encoded note; never null, never freed.
#[unsafe(no_mangle)]
pub extern "C" fn rm_orthopoly_note_text(note: u32) -> *const c_char {
    let kind = note & 0xff;
    let input = (note >> 8) as usize;
    let i = match (kind, input) {
        (RM_ORTHOPOLY_NOTE_NONE, 0) => 0,
        (RM_ORTHOPOLY_NOTE_NEAR_LIMIT, 1..=3) => input,
        (RM_ORTHOPOLY_NOTE_UNAVAILABLE, _) => 4,
        (3, _) => 6,
        _ => 5,
    };
    TEXTS.get(i).unwrap_or(&TEXTS[5]).as_ptr().cast()
}
