//! Recurrence coefficients of a discrete measure (nodes and positive weights): the discrete Stieltjes procedure and the Lanczos method.
//!
//! Status: planned. Row `DISCRETE-STIELTJES-AND-LANCZOS` writes this module and its test file
//! `tests/discrete.rs`, and sets `status: implemented` in the spec files named below.
//! Nothing else is in this file yet.
//!
//! Routines to write (keep each signature exactly; the spec file holds the formula, the
//! method, the input rules, the citations and the routes):
//!
//! ```text
//! pub fn stieltjes<T: Float>(nodes: &[T], weights: &[T], alpha: &mut [T], beta: &mut [T], work: &mut [T]) -> Result<(), Error>
//! pub fn lanczos<T: Float>(nodes: &[T], weights: &[T], alpha: &mut [T], beta: &mut [T], work: &mut [T]) -> Result<(), Error>
//! ```
//!
//! | Spec | Routines | Fixture |
//! |---|---|---|
//! | `spec/stieltjes.yaml` | `stieltjes` | `discrete.tsv stieltjes` |
//! | `spec/lanczos.yaml` | `lanczos` | `discrete.tsv lanczos` |
//!
//! Each routine checks its inputs first (design point O3 of `PLAN.md`) with the helpers of
//! `crate::error` and computes nothing before they pass. It allocates nothing: every array is a
//! slice of the caller, and the length of `nodes` is the order of the rule.
