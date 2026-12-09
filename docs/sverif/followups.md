KEY_TAIL: SVERIF-FIX-R3-1-CORE-ITEM-DOCS
TITLE: Orthopoly SVERIF R3: complete own docs of public core items
SIZE: m
DEPENDS_ON: none
TEXT: F3 and F5, D6.1, D6.3 and D6.4. Add an `# Errors` section to `batch_kernel`; add a compiling example to the own doc of `BATCH_CHUNK`, `BatchError`, `MAX_ORDER`, `Error`, `Family`, `Float` and `VERSION`; state the f32 policy in the own doc of the 30 functions with F = n in the item table of docs/sverif/report.md. Change doc comments only, no code line. Update the expected table of `public_item_docs_match_audit` and the report rows D6.1, D6.3 and D6.4. Ignored tests it turns on: none.
Files it may change: src/batch.rs, src/chebyshev.rs, src/discrete.rs, src/error.rs, src/family.rs, src/float.rs, src/gauss_classical.rs, src/gauss_lobatto.rs, src/gegenbauer.rs, src/golub_welsch.rs, src/jacobi.rs, src/lib.rs, src/series.rs, tests/sverif.rs, docs/sverif/report.md.
Keep each new test below five seconds and all tests below one minute; introduce no whole-board reads or Petri changes. No code, dependency or spec change.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given `batch_kernel`, when its own doc is read, then it has an `# Errors` section, and `public_item_docs_match_audit` in tests/sverif.rs asserts E = y for it.
2. Given the seven items without an example, when the doctests run in the gate, then each has a compiling example and the audit table in tests/sverif.rs asserts X = y for each.
3. Given the 30 functions with F = n, when their own docs are read, then each names its f32 policy and the audit asserts F = y for each.
4. Given docs/sverif/report.md, when rows D6.1, D6.3 and D6.4 are read, then each is yes with the test name as evidence.

KEY_TAIL: SVERIF-FIX-R3-2-RULE-SERIES-EDGE-DOCS
TITLE: Orthopoly SVERIF R3: compare rule, discrete and series docs with edge matrix
SIZE: m
DEPENDS_ON: none
TEXT: F1, D6.5. Compare the own docs of the Gauss rules, `gauss_from_recurrence`, `stieltjes`, `lanczos`, `chebyshev_series` and `legendre_series` with the edge matrix of docs/sverif/dod.md (empty and one-point inputs, overflow, limits). Write the comparison as a table in docs/sverif/report.md; add missing edge text as doc comments only. Ignored tests it turns on: none.
Files it may change: src/gauss_legendre.rs, src/gauss_chebyshev.rs, src/gauss_lobatto.rs, src/gauss_classical.rs, src/golub_welsch.rs, src/discrete.rs, src/series.rs, tests/sverif.rs, docs/sverif/report.md.
Keep each new test below five seconds and all tests below one minute; introduce no whole-board reads or Petri changes. No code, dependency or spec change.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every rule, solver, discrete and series item, when its own doc is compared with the edge matrix, then docs/sverif/report.md has one row per item with each edge marked documented or added.
2. Given an edge whose doc text is added, when tests/sverif.rs runs, then a test asserts the documented behaviour through a public call in f64 and f32.
3. Given docs/sverif/report.md, when row D6.5 is read, then it is yes with the table and test names as evidence.

KEY_TAIL: SVERIF-FIX-R3-3-METHOD-LINE-AUDIT
TITLE: Orthopoly SVERIF R3: write the line-by-line numerical method audit
SIZE: m
DEPENDS_ON: none
TEXT: F1, D2.11. For each core module of the per-module table, compare each formula of the source (first and last recurrence steps, monic and orthonormal conversions, each QL rotation, Newton steps, Clenshaw steps, Stieltjes and Lanczos updates) with its spec formula and PLAN point, and write the comparison in docs/sverif/report.md. A wrong formula is a new finding with an ignored failing test; it is not fixed in this row. Ignored tests it turns on: none.
Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only. Keep each new test below five seconds and all tests below one minute; introduce no whole-board reads or Petri changes.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each core module, when its source formulas are compared with spec/ and PLAN.md, then docs/sverif/report.md has one line per formula with source line range, spec formula and result.
2. Given a formula that does not match, when tests/sverif.rs runs, then an ignored failing test names the new finding.
3. Given docs/sverif/report.md, when row D2.11 is read, then it is yes or names each open finding.

KEY_TAIL: SVERIF-FIX-R3-4-UPSTREAM-AND-CITATIONS
TITLE: Orthopoly SVERIF R3: map pinned upstream names and read citations
SIZE: m
DEPENDS_ON: none
TEXT: F2 and F4, D1.28 and D6.2. Map the public names of the pinned mpmath 1.3.0, SciPy 1.16.3 and NumPy 2.3.5 documentation (permitted by PROVENANCE.md) to a PLAN row, a "Later, not in 0.1" exclusion or a scope gap. Read each DLMF and paper citation of the item docs and record the locator read, or mark it unread. Name no citation locator that was not read. Ignored tests it turns on: none.
Files it may change: docs/sverif/report.md, tools/sverif/fresh_points.py.
Limits: tests only. Keep each new test below five seconds and all tests below one minute; introduce no whole-board reads or Petri changes. Read only permitted sources.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the pinned permitted upstream documentation, when its public names are listed, then docs/sverif/report.md maps each name to a PLAN row, an exclusion or a scope gap, and D1.28 is yes.
2. Given each citation in the item docs, when its source is read, then docs/sverif/report.md records the locator and the read date, and D6.2 is yes.
3. Given a source that cannot be read, when the report is read, then that statement stays SKIPPED with the reason.

KEY_TAIL: SVERIF-FIX-R3-5-BINDING-SCOPE-DOCS
TITLE: Orthopoly SVERIF R3: name present bindings in plan, readme and replay table
SIZE: m
DEPENDS_ON: none
TEXT: F6, D6.6. PLAN.md "Later, not in 0.1" names other languages while go/, python/, perl/, matlab/, excel/ and excel-xll/ exist; README.md does not name excel/ or excel-xll/; the D5 replay table has no Excel column. Make the documents match the present bindings and add the Excel column with its proving test files or N. Ignored tests it turns on: none.
Files it may change: PLAN.md, README.md, docs/sverif/report.md, tests/sverif.rs.
Keep each new test below five seconds and all tests below one minute; introduce no whole-board reads or Petri changes. No product code or dependency change.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given PLAN.md, when its scope and "Later, not in 0.1" sections are read, then every present binding folder is in scope or named as later work, not both.
2. Given README.md, when it is read, then it names each present binding folder, including excel/ and excel-xll/.
3. Given the D5 replay table of docs/sverif/report.md, when it is read, then it has an Excel column with R or N per declaration, and `binding_replays_have_inventory_guards_and_named_gaps` checks it.
4. Given docs/sverif/report.md, when row D6.6 is read, then it is yes with the file evidence.

KEY_TAIL: SVERIF-FIX-R3-6-BINDING-RETAINED-GAPS
TITLE: Orthopoly SVERIF R3: close the retained binding test gaps
SIZE: m
DEPENDS_ON: none
TEXT: Retained GAPs of the binding inventory in docs/sverif/report.md: the Perl `limit` accessor is not asserted; Go cgo status 9 is not asserted; Go `Family.Check` returns nil for an out-of-range `FamilyKind`, and no test fixes that behaviour; MATLAB payload checks use double input except the invalid-input and no-convergence cases. Add the missing assertions; a wrong behaviour is a new finding with a failing test, not fixed in this row. Ignored tests it turns on: none.
Files it may change: perl/t/, go/*_test.go, go/cgo/*_test.go, matlab/tests/, docs/sverif/report.md.
Limits: tests only. Keep each new test below five seconds and all tests below one minute; introduce no whole-board reads or Petri changes.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a Perl order-too-large error, when perl/t/02-part2.t runs, then the `limit` accessor equals the max order.
2. Given an unknown family through Go cgo, when go/cgo/orthopolycgo_test.go runs, then status 9 and its error are asserted.
3. Given an out-of-range `FamilyKind`, when go/contracts_test.go runs, then the result of `Family.Check` is asserted and the report records it as a contract or a new finding.
4. Given single-precision MATLAB input, when matlab/tests/test_errors.m runs, then the payload of each reachable status is asserted, and the report removes the retained GAP line.
