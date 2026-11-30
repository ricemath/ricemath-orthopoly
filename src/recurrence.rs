//! The monic recurrence coefficients alpha_k, beta_k of each classical family (beta_0 = the integral of the weight).
//!
//! Status: planned. Row `MONIC-RECURRENCE-COEFFICIENTS` writes this module and its test file
//! `tests/recurrence.rs`, and sets `status: implemented` in the spec files named below.
//! Nothing else is in this file yet.
//!
//! Routines to write (keep each signature exactly; the spec file holds the formula, the
//! method, the input rules, the citations and the routes):
//!
//! ```text
//! pub fn recurrence_coefficients<T: Float>(family: Family<T>, k: usize) -> Result<(T, T), Error>
//! pub fn recurrence_table<T: Float>(family: Family<T>, alpha: &mut [T], beta: &mut [T]) -> Result<(), Error>
//! ```
//!
//! | Spec | Routines | Fixture |
//! |---|---|---|
//! | `spec/recurrence_coefficients.yaml` | `recurrence_coefficients`, `recurrence_table` | `recurrence.tsv all` |
//!
//! Each routine checks its inputs first (design point O3 of `PLAN.md`) with the helpers of
//! `crate::error` and computes nothing before they pass. It allocates nothing: every array is a
//! slice of the caller, and the length of `nodes` is the order of the rule.
