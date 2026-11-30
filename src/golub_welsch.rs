//! Gauss rules from given recurrence coefficients: the Golub-Welsch method with the implicit QL method, no allocation.
//!
//! Status: planned. Row `GOLUB-WELSCH-IMPLICIT-QL-SOLVER` writes this module and its test file
//! `tests/golub_welsch.rs`, and sets `status: implemented` in the spec files named below.
//! Nothing else is in this file yet.
//!
//! Routines to write (keep each signature exactly; the spec file holds the formula, the
//! method, the input rules, the citations and the routes):
//!
//! ```text
//! pub fn gauss_from_recurrence<T: Float>(alpha: &[T], beta: &[T], nodes: &mut [T], weights: &mut [T], work: &mut [T]) -> Result<(), Error>
//! ```
//!
//! | Spec | Routines | Fixture |
//! |---|---|---|
//! | `spec/gauss_from_recurrence.yaml` | `gauss_from_recurrence` | `gauss.tsv gauss_jacobi` |
//!
//! Each routine checks its inputs first (design point O3 of `PLAN.md`) with the helpers of
//! `crate::error` and computes nothing before they pass. It allocates nothing: every array is a
//! slice of the caller, and the length of `nodes` is the order of the rule.
