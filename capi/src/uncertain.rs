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
use super::{
    RM_ORTHOPOLY_INVALID_INPUT, RM_ORTHOPOLY_NULL_POINTER, RM_ORTHOPOLY_PANIC, RmOrthopolyError,
    blank, error_detail, finish, text_bytes,
};
use core::ffi::c_char;
use core::panic::AssertUnwindSafe;
use ricemath_orthopoly::{
    Float, Propagated, Unavailable, UncertainError, WarningKind, chebyshev_t_propagate,
    chebyshev_t_with_derivative_propagate, chebyshev_u_with_derivative_propagate,
    gegenbauer_c_propagate, gegenbauer_c_with_derivative_propagate, gen_laguerre_l_propagate,
    gen_laguerre_l_with_derivative_propagate, hermite_h_propagate,
    hermite_h_with_derivative_propagate, hermite_he_propagate, hermite_he_with_derivative_propagate,
    jacobi_p_propagate, jacobi_p_with_derivative_propagate, laguerre_l_propagate,
    laguerre_l_with_derivative_propagate, legendre_p_propagate,
    legendre_p_with_derivative_propagate,
};
use std::panic::catch_unwind;

codes_u! {}
