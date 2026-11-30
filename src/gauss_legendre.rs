//! The Gauss-Legendre rule: nodes and weights written into caller slices.
//!
//! Status: planned. Row `GAUSS-LEGENDRE-AND-GAUSS-CHEBYSHEV-RULES` writes this module and its test file
//! `tests/gauss_legendre_chebyshev.rs`, and sets `status: implemented` in the spec files named below.
//! Nothing else is in this file yet.
//!
//! Routines to write (keep each signature exactly; the spec file holds the formula, the
//! method, the input rules, the citations and the routes):
//!
//! ```text
//! pub fn gauss_legendre<T: Float>(nodes: &mut [T], weights: &mut [T]) -> Result<(), Error>
//! ```
//!
//! | Spec | Routines | Fixture |
//! |---|---|---|
//! | `spec/gauss_legendre.yaml` | `gauss_legendre` | `gauss.tsv gauss_legendre` |
//!
//! Each routine checks its inputs first (design point O3 of `PLAN.md`) with the helpers of
//! `crate::error` and computes nothing before they pass. It allocates nothing: every array is a
//! slice of the caller, and the length of `nodes` is the order of the rule.
