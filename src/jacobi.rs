//! Jacobi polynomials P_n^(alpha, beta): value, value with first derivative, all orders at once.
//!
//! Status: planned. Row `GEGENBAUER-AND-JACOBI-EVALUATION` writes this module and its test file
//! `tests/gegenbauer_jacobi.rs`, and sets `status: implemented` in the spec files named below.
//! Nothing else is in this file yet.
//!
//! Routines to write (keep each signature exactly; the spec file holds the formula, the
//! method, the input rules, the citations and the routes):
//!
//! ```text
//! pub fn jacobi_p<T: Float>(n: usize, alpha: T, beta: T, x: T) -> Result<T, Error>
//! pub fn jacobi_p_with_derivative<T: Float>(n: usize, alpha: T, beta: T, x: T) -> Result<(T, T), Error>
//! pub fn jacobi_p_all<T: Float>(alpha: T, beta: T, x: T, out: &mut [T]) -> Result<(), Error>
//! ```
//!
//! | Spec | Routines | Fixture |
//! |---|---|---|
//! | `spec/jacobi_p.yaml` | `jacobi_p`, `jacobi_p_with_derivative`, `jacobi_p_all` | `eval.tsv jacobi_p` |
//!
//! Each routine checks its inputs first, in this order: `crate::error::check_order("n", n)`
//! (fill form: `check_slice("out", out.len(), 1)`), the family parameters
//! (`crate::Family::check`), then `crate::error::check_finite("x", x)`. It then calls
//! `crate::recur::value`, `value_and_derivative` or `fill` with a closure
//! `k -> (A_k, B_k, C_k)` of the recurrence in the spec (integer factors with
//! `T::from_usize`), as `src/legendre.rs` does. Design points O3, O5 and O6 of `PLAN.md`.
