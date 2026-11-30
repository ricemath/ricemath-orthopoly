//! Clenshaw summation of Chebyshev and Legendre series.
//!
//! Status: planned. Row `CLENSHAW-CHEBYSHEV-AND-LEGENDRE-SERIES` writes this module and its test file
//! `tests/series.rs`, and sets `status: implemented` in the spec files named below.
//! Nothing else is in this file yet.
//!
//! Routines to write (keep each signature exactly; the spec file holds the formula, the
//! method, the input rules, the citations and the routes):
//!
//! ```text
//! pub fn chebyshev_series<T: Float>(coeffs: &[T], x: T) -> Result<T, Error>
//! pub fn legendre_series<T: Float>(coeffs: &[T], x: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Routines | Fixture |
//! |---|---|---|
//! | `spec/chebyshev_series.yaml` | `chebyshev_series` | `series.tsv chebyshev_series` |
//! | `spec/legendre_series.yaml` | `legendre_series` | `series.tsv legendre_series` |
//!
//! Each routine checks its inputs first (design point O3 of `PLAN.md`) with the helpers of
//! `crate::error` and computes nothing before they pass. It allocates nothing: every array is a
//! slice of the caller, and the length of `nodes` is the order of the rule.
