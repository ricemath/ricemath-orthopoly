//! Gauss-Hermite, Gauss-Laguerre, generalized Gauss-Laguerre, Gauss-Gegenbauer and Gauss-Jacobi rules.
//!
//! Status: planned. Row `GAUSS-HERMITE-LAGUERRE-GEGENBAUER-JACOBI-RULES` writes this module and its test file
//! `tests/gauss_classical.rs`, and sets `status: implemented` in the spec files named below.
//! Nothing else is in this file yet.
//!
//! Routines to write (keep each signature exactly; the spec file holds the formula, the
//! method, the input rules, the citations and the routes):
//!
//! ```text
//! pub fn gauss_hermite<T: Float>(nodes: &mut [T], weights: &mut [T], work: &mut [T]) -> Result<(), Error>
//! pub fn gauss_hermite_e<T: Float>(nodes: &mut [T], weights: &mut [T], work: &mut [T]) -> Result<(), Error>
//! pub fn gauss_laguerre<T: Float>(nodes: &mut [T], weights: &mut [T], work: &mut [T]) -> Result<(), Error>
//! pub fn gauss_gen_laguerre<T: Float>(alpha: T, nodes: &mut [T], weights: &mut [T], work: &mut [T]) -> Result<(), Error>
//! pub fn gauss_gegenbauer<T: Float>(lambda: T, nodes: &mut [T], weights: &mut [T], work: &mut [T]) -> Result<(), Error>
//! pub fn gauss_jacobi<T: Float>(alpha: T, beta: T, nodes: &mut [T], weights: &mut [T], work: &mut [T]) -> Result<(), Error>
//! ```
//!
//! | Spec | Routines | Fixture |
//! |---|---|---|
//! | `spec/gauss_hermite.yaml` | `gauss_hermite`, `gauss_hermite_e` | `gauss.tsv gauss_hermite` |
//! | `spec/gauss_laguerre.yaml` | `gauss_laguerre`, `gauss_gen_laguerre` | `gauss.tsv gauss_laguerre` |
//! | `spec/gauss_gegenbauer.yaml` | `gauss_gegenbauer` | `gauss.tsv gauss_gegenbauer` |
//! | `spec/gauss_jacobi.yaml` | `gauss_jacobi` | `gauss.tsv gauss_jacobi` |
//!
//! Each routine checks its inputs first (design point O3 of `PLAN.md`) with the helpers of
//! `crate::error` and computes nothing before they pass. It allocates nothing: every array is a
//! slice of the caller, and the length of `nodes` is the order of the rule.
