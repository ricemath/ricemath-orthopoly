# demand-9f189a61 notes
Merge of dev-002 already committed (41b8e743); no conflict markers left in tests/sverif.rs.
Gate red because it timed out, probably while compiling/running a test. Plan: read tools/gate.sh, time the steps, fix the slow part.
- Timeout came after the simd clippy step, in a cargo test step. Timing tests/sverif.rs next (the commit says about 24 s).
