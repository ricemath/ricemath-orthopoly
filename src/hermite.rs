//! Hermite polynomials H_n (physicists) and He_n (probabilists): value, value with first derivative, all orders at once.
//!
//! Status: planned. Row `HERMITE-H-AND-HE-EVALUATION` writes this module and its test file
//! `tests/hermite.rs`, and sets `status: implemented` in the spec files named below.
//! Nothing else is in this file yet.
//!
//! Routines to write (keep each signature exactly; the spec file holds the formula, the
//! method, the input rules, the citations and the routes):
//!
//! ```text
//! pub fn hermite_h<T: Float>(n: usize, x: T) -> Result<T, Error>
//! pub fn hermite_h_with_derivative<T: Float>(n: usize, x: T) -> Result<(T, T), Error>
//! pub fn hermite_h_all<T: Float>(x: T, out: &mut [T]) -> Result<(), Error>
//! pub fn hermite_he<T: Float>(n: usize, x: T) -> Result<T, Error>
//! pub fn hermite_he_with_derivative<T: Float>(n: usize, x: T) -> Result<(T, T), Error>
//! pub fn hermite_he_all<T: Float>(x: T, out: &mut [T]) -> Result<(), Error>
//! ```
//!
//! | Spec | Routines | Fixture |
//! |---|---|---|
//! | `spec/hermite_h.yaml` | `hermite_h`, `hermite_h_with_derivative`, `hermite_h_all` | `eval.tsv hermite_h` |
//! | `spec/hermite_he.yaml` | `hermite_he`, `hermite_he_with_derivative`, `hermite_he_all` | `eval.tsv hermite_he` |
//!
//! Each routine checks its inputs first, in this order: `crate::error::check_order("n", n)`
//! (fill form: `check_slice("out", out.len(), 1)`), the family parameters
//! (`crate::Family::check`), then `crate::error::check_finite("x", x)`. It then calls
//! `crate::recur::value`, `value_and_derivative` or `fill` with a closure
//! `k -> (A_k, B_k, C_k)` of the recurrence in the spec (integer factors with
//! `T::from_usize`), as `src/legendre.rs` does. Design points O3, O5 and O6 of `PLAN.md`.
