KEY_TAIL: SVERIF-FIX-R2-1-CORE-BOUNDARIES
TITLE: Orthopoly SVERIF R2: complete core input boundary proofs
SIZE: m
DEPENDS_ON: none
TEXT: F1, D3.1-D3.8 and D3.10-D3.14. Complete the missing argument, order, slice, parameter, overflow and validation-order matrices identified in the report; retain existing passing cases. Ignored tests it turns on: none currently; leave a named ignored regression only for a demonstrated product defect and report it without changing product code.
Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only. Keep each new test below five seconds and all tests below one minute; introduce no whole-board reads or Petri changes.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every public float/parameter position and order/index boundary, when signed extremes, adjacent domain thresholds and MAX_ORDER limits run in both types, then exact result/error payload assertions cover D3.1-D3.4 in tests/sverif.rs.
2. Given Jacobi singular sums and evaluation range/overflow regimes, when the documented boundaries run, then assertions prove limiting formulas and signed type-specific outcomes for D3.5-D3.8 in tests/sverif.rs without widening bounds.
3. Given mismatched slices, invalid solver/discrete coefficients and multiple faults, when public calls run, then exact payload and first-failure assertions prove D3.10-D3.14 in tests/sverif.rs, including series cancellation.

KEY_TAIL: SVERIF-FIX-R2-2-EVALUATION-LAWS
TITLE: Orthopoly SVERIF R2: complete evaluation identity proofs
SIZE: m
DEPENDS_ON: none
TEXT: F1, D4.1-D4.5. Add the absent generalized Laguerre prefix/derivative-value, derivative parity, recurrence and shifted-parameter identity, reduction and scaling checks; cover every family named by each statement. Ignored tests it turns on: none currently. Use permitted spec formulas and independent oracle digits; do not repair product code.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, docs/sverif/report.md.
Keep each new test below five seconds and all tests below one minute; introduce no whole-board reads or Petri changes. Generate references through the oracle, never type values.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given all nine families at fresh inputs, when scalar, derivative-value and every fill prefix run in both types, then D4.1 and reversed derivative parity D4.2 hold within propagated O6 bounds in tests/sverif.rs.
2. Given fresh orders including zero and one, when recurrence and shifted-parameter derivative identities are compared, then D4.3 has independent assertions for every family in tests/sverif.rs.
3. Given the reductions and Hermite scaling/Jacobi reflection named by D4.4-D4.5, when all evaluation forms run, then normalization and derivative scaling agree within propagated O6 bounds in tests/sverif.rs.

KEY_TAIL: SVERIF-FIX-R2-3-RULES-AND-TABLES
TITLE: Orthopoly SVERIF R2: complete fresh rule and table proofs
SIZE: m
DEPENDS_ON: none
TEXT: F1, D2.3, D2.6-D2.10 and D4.6-D4.13. Supply the missing fresh oracle cases for recurrence, remaining Gauss rules, arbitrary Jacobi matrices, series and distinct discrete measures; check the missing laws, including normalized cumulative mass, full reconstruction, permutation, scaling and one-hot sums. Ignored tests it turns on: none currently. Do not repair product code.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, docs/sverif/report.md.
Keep each new test below five seconds and all tests below one minute; introduce no whole-board reads or Petri changes. Use generated references only and unchanged O7/O9/O10/O11 bounds.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given fresh coefficients and positive-beta matrices, when recurrence and solver calls run, then independent oracle comparisons prove D2.3/D2.7 and fresh positivity/symmetric-alpha laws D4.6 in tests/sverif.rs.
2. Given fresh remaining-rule orders/parameters, when all Gauss rules run, then independent nodes, relative small weights, support, symmetry, top-degree moments and cumulative mass prove D2.6/D2.8/D4.7-D4.10 in tests/sverif.rs.
3. Given fresh distinct positive measures and coefficient vectors, when both discrete methods, reconstruction and series run, then independent O10/O11 comparisons and permutation/scaling/one-hot assertions prove D2.9-D2.10/D4.11-D4.13 in tests/sverif.rs.

KEY_TAIL: SVERIF-FIX-R2-4-BINDING-CONTRACTS
TITLE: Orthopoly SVERIF R2: close binding utility and error proof gaps
SIZE: m
DEPENDS_ON: none
TEXT: F1, D5.2-D5.16 and all GAP entries in the report's binding inventory. Complete a surface-by-fixture/error matrix for the present bindings, exact signatures, utility result shapes, publicly reachable statuses/payloads, C pointer/storage/thread contracts and PyO3 batch buffers. Review unreachable fallback mappings explicitly without claiming public reachability. Ignored tests it turns on: none currently. Preserve Go cgo N dispositions for absent exports.
Files it may change: tests/sverif.rs, capi/tests/, wasm/tests/, go/*_test.go, go/cgo/*_test.go, python/tests/, python/pyo3/tests/, perl/t/, matlab/tests/, docs/sverif/report.md.
Limits: tests only. Keep each new test below five seconds and all tests below one minute; introduce no whole-board reads or Petri changes. No new dependency or product/gate change.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every present binding declaration, when its existing language replay/smoke tests run, then numerical signatures and utility result shapes are asserted in both types and the report matrix names the proving test file for D5.2/D5.5/D5.7/D5.9/D5.11/D5.13/D5.16.
2. Given reachable errors and valid C allocations, when binding error and boundary tests run, then status, payload, scalar storage, text termination and independent-call behavior prove D5.3-D5.4/D5.6/D5.8/D5.10/D5.12/D5.14; the report names each language test and records unreachable fallbacks separately.
3. Given zero/single/multiple-element PyO3 buffers and invalid dtype/length inputs, when python/pyo3/tests/test_replay.py and batch tests run, then scalar agreement, buffer errors and selector values prove D5.15 with all matrix gaps explicitly resolved or retained.

KEY_TAIL: SVERIF-FIX-R2-5-SOURCE-AND-DOC-AUDIT
TITLE: Orthopoly SVERIF R2: complete source and public documentation audit
SIZE: m
DEPENDS_ON: none
TEXT: F1, D1.28, D1.30, D2.11 and D6.1-D6.6. Complete the permitted-source upstream inventory, allocation/boundary and numerical-method audit, and item-by-item documentation evidence. Read only permitted sources; unavailable pinned documentation remains SKIPPED. Record missing content as a finding without changing protected product docs or pretending a structural lint proves content. Ignored tests it turns on: none currently.
Files it may change: tests/sverif.rs, docs/sverif/report.md.
Keep new tests below five seconds and all tests below one minute; introduce no whole-board reads or Petri changes. No product, dependency, spec or provenance change.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the pinned permitted upstream inventory, when available documentation is mapped to scope and exclusions, then D1.28 has a complete public-name map or a precise source-availability limitation in docs/sverif/report.md.
2. Given each core module, when implementations are compared with spec formulas and allocation/unsafe rules, then D1.30/D2.11 have per-module evidence in docs/sverif/report.md backed by the existing Rust tests named there.
3. Given every public item, when its docs and compiling examples are reviewed, then normalization, domains, units, errors, honest citation provenance, f32 policy, overflow limits and current binding/build scope have item-specific evidence or named findings for D6.1-D6.6 in docs/sverif/report.md.

KEY_TAIL: SVERIF-FIX-R2-6-VALIDATION-ROUTES
TITLE: Orthopoly SVERIF R2: complete route and assertion coverage audit
SIZE: m
DEPENDS_ON: none
TEXT: F1, D7.2-D7.4. Build the complete public-routine/type/route assertion map, including independent alternatives where SciPy is absent. Add missing just-outside-bound rejection checks and record per-test duration/skip reasons. Ignored tests it turns on: none currently. Keep every existing bound unchanged; report unsupported verification instead of loosening a tolerance.
Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only. Keep each new test below five seconds and all tests below one minute; introduce no whole-board reads or Petri changes. Do not edit shared helpers or fixtures.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given all scoped public routines and both types, when fixture assertions and independent alternatives are traced, then D7.2 has a complete routine/type/O-X-P map naming test functions in docs/sverif/report.md.
2. Given each bound category, when deliberately perturbed outputs exceed its limit, then tests/sverif.rs observes rejection, including relative small weights and derivative scales, proving D7.3 without changing tolerances.
3. Given the mapped tests, when they run, then recorded durations, observable failures and specific skip/ignore reasons prove D7.4 in docs/sverif/report.md with every ignored test tied to an open finding.
