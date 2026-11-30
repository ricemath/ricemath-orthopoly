//! Gauss-Lobatto (both ends) and Gauss-Radau (left end -1) rules for the Legendre weight.
//!
//! Status: planned. Row `GAUSS-RADAU-AND-GAUSS-LOBATTO-LEGENDRE` writes this module and its test file
//! `tests/gauss_lobatto.rs`, and sets `status: implemented` in the spec files named below.
//! Nothing else is in this file yet.
//!
//! Routines to write (keep each signature exactly; the spec file holds the formula, the
//! method, the input rules, the citations and the routes):
//!
//! ```text
//! pub fn gauss_lobatto_legendre<T: Float>(nodes: &mut [T], weights: &mut [T]) -> Result<(), Error>
//! pub fn gauss_radau_legendre<T: Float>(nodes: &mut [T], weights: &mut [T]) -> Result<(), Error>
//! ```
//!
//! | Spec | Routines | Fixture |
//! |---|---|---|
//! | `spec/gauss_lobatto.yaml` | `gauss_lobatto_legendre`, `gauss_radau_legendre` | `gauss.tsv gauss_lobatto_legendre` |
//!
//! Each routine checks its inputs first (design point O3 of `PLAN.md`) with the helpers of
//! `crate::error` and computes nothing before they pass. It allocates nothing: every array is a
//! slice of the caller, and the length of `nodes` is the order of the rule.
