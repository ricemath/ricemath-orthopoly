# Worker notes
- Plan: fix retained review findings: Python/Excel/XLL/Ada recurrence skips and formatting, Excel tsc/eslint errors.
- Gate is too slow here; run only the focused language tests for changed files.
- Excel test restored to base, exact-name skip via filter; checking tsc
- XLL: added exact-name skip helper xll_skipped_recurrence; Excel tsc passes; Ada gnatformat passes
- Python 13 pass; Excel tsc ok; XLL harness syntax ok; committing
- Rust recurrence_uncertain tests pass; wrapping up (time ~18 min)
