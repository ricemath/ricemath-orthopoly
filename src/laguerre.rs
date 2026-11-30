//! Laguerre polynomials L_n and generalized Laguerre polynomials L_n^(alpha): value, value with first derivative, all orders at once.
//!
//! Status: planned. Row `LAGUERRE-AND-GENERALIZED-LAGUERRE-EVALUATION` writes this module and its test file
//! `tests/laguerre.rs`, and sets `status: implemented` in the spec files named below.
//! Nothing else is in this file yet.
//!
//! Routines to write (keep each signature exactly; the spec file holds the formula, the
//! method, the input rules, the citations and the routes):
//!
//! ```text
//! pub fn laguerre_l<T: Float>(n: usize, x: T) -> Result<T, Error>
//! pub fn laguerre_l_with_derivative<T: Float>(n: usize, x: T) -> Result<(T, T), Error>
//! pub fn laguerre_l_all<T: Float>(x: T, out: &mut [T]) -> Result<(), Error>
//! pub fn gen_laguerre_l<T: Float>(n: usize, alpha: T, x: T) -> Result<T, Error>
//! pub fn gen_laguerre_l_with_derivative<T: Float>(n: usize, alpha: T, x: T) -> Result<(T, T), Error>
//! pub fn gen_laguerre_l_all<T: Float>(alpha: T, x: T, out: &mut [T]) -> Result<(), Error>
//! ```
//!
//! | Spec | Routines | Fixture |
//! |---|---|---|
//! | `spec/laguerre_l.yaml` | `laguerre_l`, `laguerre_l_with_derivative`, `laguerre_l_all` | `eval.tsv laguerre_l` |
//! | `spec/gen_laguerre_l.yaml` | `gen_laguerre_l`, `gen_laguerre_l_with_derivative`, `gen_laguerre_l_all` | `eval.tsv gen_laguerre_l` |
//!
//! Each routine checks its inputs first, in this order: `crate::error::check_order("n", n)`
//! (fill form: `check_slice("out", out.len(), 1)`), the family parameters
//! (`crate::Family::check`), then `crate::error::check_finite("x", x)`. It then calls
//! `crate::recur::value`, `value_and_derivative` or `fill` with a closure
//! `k -> (A_k, B_k, C_k)` of the recurrence in the spec (integer factors with
//! `T::from_usize`), as `src/legendre.rs` does. Design points O3, O5 and O6 of `PLAN.md`.
