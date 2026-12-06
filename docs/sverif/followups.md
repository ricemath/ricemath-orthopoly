KEY_TAIL: SVERIF-FIX-1-SKIPPED-CHECKS
TITLE: Orthopoly SVERIF fix 1: add the checks that SVERIF-2 skipped (F1)
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md: statements marked SKIPPED (Gauss rules, series, recurrence, discrete, error paths, binding replays). Add tests that prove them, from the fixture generators only. It may change tests/sverif.rs and tests/*.rs. No ignored test is turned on (no grade C, D or F finding). Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a Gauss rule of order n in f64 and f32, when it is run on a fresh order, then nodes and weights agree with route O within the O7 bounds.
2. Given each error variant, when a public call can reach it, then a test checks the variant, its name field and its Display text.
3. Given each present binding, when its replay test is read, then each public function and error variant is covered or named as a gap.
