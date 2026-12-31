ORTHOPOLY-NUMBER-TYPES notes
Plan: add src/number.rs from the task text, adapt Error calls to src/error.rs, wire mod/pub use in src/lib.rs.
Check num_core Fraction API and Error constructors first; run focused cargo test on number module and cargo clippy on it.
Gate steps: run only the focused checks (not the full gate, which takes ~30 min).
