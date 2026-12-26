# Worker notes: ORTHOPOLY-C-ERROR-TEXT-WITHOUT-ALLOCATION

- Plan: replace format! at capi/src/uncertain.rs:90 with a fixed 64-byte copy of input + suffix (same truncation as text_bytes).
- Only other format!/to_string/String hit in capi/src is capi/src/lib.rs:521, inside the test module (allowed).
- Added capi/tests/uncertain_no_alloc.rs with a thread-local counting global allocator; 5 tests pass.
- Ran: cargo test -p ricemath-orthopoly-capi --test uncertain_no_alloc (5 passed); --test propagate --test replay (5 passed); rustfmt --check on both changed Rust files (clean).
- Not run: whole gate (too long for this session, per instructions). Not run: clippy.
- Committing now; the commit message is in docs/worker-notes/commit-message.txt.
