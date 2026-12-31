Migrate the shared gap list to one sorted file per language.
Add regression coverage for strict validation, shrinking writes, and independent merges.
Preserve every existing gap pair and update conflict instructions.
Run focused checker and Rust parity tests; the full gate belongs to merge tests.
Added temporary-tree Rust regression tests before changing the checker; next run them against the old format.
Red test run: five format regressions failed, one strict-check test passed. Migrated exactly 1179 pairs with equality asserted; checker now reads per-language files.
Six regression tests pass in 0.78 s, including a real temporary Git merge. Added conflict recovery instructions and changelog; checking formatting and lints next.
Formatting, Python lint and focused Clippy pass. Rechecked migration against the pinned base: exactly 1,179 pairs in 11 sorted nonempty files. Next run final regression and checker steps.
Final regression run: all six tests pass in 1.39 s; fmt, parts and lint-standard checks pass. Built the C library for the focused exports check.
Complete: focused 50-language-functions gate step passes, including compiled exports; --write preserves bytes and modification times of all 11 lists. Full gate intentionally deferred to merge tests under the session rule.
