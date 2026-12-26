# Worker notes: ORTHOPOLY-C-ERROR-TEXT-WITHOUT-ALLOCATION

- Plan: replace format! at capi/src/uncertain.rs:90 with a fixed 64-byte copy of input + suffix (same truncation as text_bytes).
- Only other format!/to_string/String hit in capi/src is capi/src/lib.rs:521, inside the test module (allowed).
- Add capi/tests/uncertain_no_alloc.rs with a thread-local counting global allocator; check good and failed calls.
- Run only: cargo test -p ricemath-orthopoly-capi --test uncertain_no_alloc and the uncertain-related capi tests. Not the whole gate.
