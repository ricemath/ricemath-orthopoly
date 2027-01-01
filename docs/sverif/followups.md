KEY_TAIL: SVERIF-FIX-R4-1-CITATION-READS
TITLE: Orthopoly SVERIF R4: read the cited sources and record locators
SIZE: m
DEPENDS_ON: none
TEXT: F4, D6.2. Ignored tests it turns on: none (tests/sverif.rs has no `#[ignore]`). Read each DLMF page, paper or book that the item docs cite, from a source with a read licence listed in PROVENANCE.md, and record the locator (section, equation or page) that was read in "R3-4 citation reads (D6.2)" of docs/sverif/report.md. A citation that still cannot be read stays marked unread. Do not write a locator that was not read.
Files it may change: docs/sverif/report.md, docs/sverif/followups.md, tests/sverif.rs.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the citation table of "R3-4 citation reads (D6.2)", when it is read, then each row is either read with a locator or unread with a reason.
2. Given a citation marked read, when the cited source is opened, then the locator names a section, equation or page that exists in it.
3. Given the head, when `cargo test --offline --test sverif` runs, then every test that is not ignored passes.


## Open-findings disposition (2026-12-31)

The latest independent disposition is Recheck 3 in `report.md`. Earlier uses of
"open", "no" or "SKIPPED" are historical where the statement table and Recheck 3
record their resolution. F4/D6.2 is still open; the offline repair below records
its blockers without claiming that numerical agreement proves a source read.
No grade is assigned by this repair task.

| Finding | Disposition | Proof or reason |
|---|---|---|
| F1 | repaired by the R3 rows | D2.11: "R3-3: line-by-line method audit" in `report.md`; D6.5: the three `d6_5_` tests in `tests/sverif.rs`. Recheck 3 closes F1. |
| F2 | repaired by R3-4 | D1.28: "R3-4 upstream name map (D1.28)" in `report.md`. |
| F3 | repaired by R3-1 | D6.1/D6.4: `public_item_docs_match_audit` in `tests/sverif.rs`. |
| F4 / D6.2 | cannot be closed in this offline checkout | No cited DLMF, paper or book text is available under `docs/sources/`. The table below gives page addresses, comparisons and source-specific blockers. No fetch is pending; this task permits documenting the reason instead. |
| F5 | repaired by R3-1 | D6.3: `public_item_docs_match_audit` in `tests/sverif.rs`. |
| F6 | repaired by R3-5 | D6.6: `binding_folders_are_named_in_plan_and_readme` in `tests/sverif.rs`. |
| Binding GAPs | repaired by the R3 rows | Recheck 3 closes them; D5.1-D5.16 and the binding replay matrix in `report.md` identify the binding tests. |

### F4: source-by-source reason

These are citation labels inherited from the report, not newly verified locators.
No source is marked read by this task. The report citation table was refreshed
using `citations_table()` in `tools/sverif/fresh_points.py` to include the labels
now present in source comments; its 29 labels each have a disposition below.

| Citation label in the R3-4 table | Disposition and reason |
|---|---|
| 18.9.1 | unread: no local source text; compare the three-term recurrence and its normalization against the listed evaluation modules at [DLMF 18.9](https://dlmf.nist.gov/18.9), then record the locator actually read. |
| 18.9.15 | unread: no local source text; compare the derivative identity and shifted parameters against `jacobi.rs` and `legendre.rs` at [DLMF 18.9](https://dlmf.nist.gov/18.9), then record the locator actually read. |
| 18.9.19 | unread: no local source text; compare the derivative identity and normalization against `chebyshev.rs`, `gegenbauer.rs` and `legendre.rs` at [DLMF 18.9](https://dlmf.nist.gov/18.9), then record the locator actually read. |
| 18.9.2 | unread: no local source text; compare the coefficient conventions against `jacobi.rs` and `recurrence.rs` at [DLMF 18.9](https://dlmf.nist.gov/18.9), then record the locator actually read. |
| 18.9.21 | unread: no local source text; compare the derivative identity against `chebyshev.rs` at [DLMF 18.9](https://dlmf.nist.gov/18.9), then record the locator actually read. |
| 18.9.23 | unread: no local source text; compare the derivative identity and shifted parameter against `laguerre.rs` at [DLMF 18.9](https://dlmf.nist.gov/18.9), then record the locator actually read. |
| 18.9.25 | unread: no local source text; compare the derivative identity and order factor against `hermite.rs` at [DLMF 18.9](https://dlmf.nist.gov/18.9), then record the locator actually read. |
| 18.9.27 | unread: no local source text; compare the derivative identity and order factor against `hermite.rs` at [DLMF 18.9](https://dlmf.nist.gov/18.9), then record the locator actually read. |
| 3.5.18 | unread: no local source text; compare the measure and quadrature conventions against the modules listed in the citation audit at [DLMF 3.5](https://dlmf.nist.gov/3.5), then record the locator actually read. |
| 3.5.20 | unread: no local source text; compare the recurrence and quadrature conventions against the modules listed in the citation audit at [DLMF 3.5](https://dlmf.nist.gov/3.5), then record the locator actually read. |
| 3.5.21 | unread: no local source text; compare the node and derivative weight formulas against `gauss_legendre.rs` at [DLMF 3.5](https://dlmf.nist.gov/3.5), then record the locator actually read. |
| 3.5.22 | unread: no local source text; compare the first-kind nodes, angles and weights against `gauss_chebyshev.rs` at [DLMF 3.5](https://dlmf.nist.gov/3.5), then record the locator actually read. |
| 3.5.23 | unread: no local source text; compare the first/second-kind rule conventions against `gauss_chebyshev.rs` at [DLMF 3.5](https://dlmf.nist.gov/3.5), then record the locator actually read. |
| 3.5.23–3.5.24 | unread: no local source text; compare the second-kind nodes, angles and weights against `gauss_chebyshev.rs` at [DLMF 3.5](https://dlmf.nist.gov/3.5), then record the locator actually read. |
| 3.5.24 | unread: no local source text; compare the first/second-kind rule conventions against `gauss_chebyshev.rs` at [DLMF 3.5](https://dlmf.nist.gov/3.5), then record the locator actually read. |
| 3.5.26 | unread: no local source text; compare the classical-rule conventions against `gauss_classical.rs` at [DLMF 3.5](https://dlmf.nist.gov/3.5), then record the locator actually read. |
| 3.5.26–3.5.28 | unread: no local source text; compare the classical-rule weight and normalization conventions against `gauss_classical.rs` at [DLMF 3.5](https://dlmf.nist.gov/3.5), then record the locator actually read. |
| 3.5.27 | unread: no local source text; compare the classical-rule conventions against `gauss_classical.rs` at [DLMF 3.5](https://dlmf.nist.gov/3.5), then record the locator actually read. |
| 3.5.28 | unread: no local source text; compare the classical-rule conventions against `gauss_classical.rs` at [DLMF 3.5](https://dlmf.nist.gov/3.5), then record the locator actually read. |
| 3.5.30 | unread: no local source text; compare the monic recurrence and measure conventions against `discrete.rs` and `recurrence.rs` at [DLMF 3.5](https://dlmf.nist.gov/3.5), then record the locator actually read. |
| 3.5.31 | unread: no local source text; compare the recurrence and measure conventions against the modules listed in the citation audit at [DLMF 3.5](https://dlmf.nist.gov/3.5), then record the locator actually read. |
| Clenshaw (1955) | unread: no permitted local copy; locator remains missing. Obtain a permitted text and compare the named method with the modules in the report citation table before recording a locator. |
| Gautschi (2004) | unread: no permitted local copy; locator remains missing. Obtain a permitted text and compare the named method with the modules in the report citation table before recording a locator. |
| Golub and Welsch (1969) | unread: no permitted local copy; locator remains missing. Obtain a permitted text and compare the named method with the modules in the report citation table before recording a locator. |
| Golub–Welsch | unread: no permitted local copy; locator remains missing. Obtain a permitted text and compare the named method with the modules in the report citation table before recording a locator. |
| Gragg and Harrod (1984) | unread: no permitted local copy; locator remains missing. Obtain a permitted text and compare the named method with the modules in the report citation table before recording a locator. |
| Table 18.3.1 | unread: no local source text; compare the parameter domains, weights and normalizations against `family.rs` and `recurrence.rs` at [DLMF 18.3](https://dlmf.nist.gov/18.3), then record the locator actually read. |
| Table 18.9.1 | unread: no local source text; compare the family recurrence coefficients against the listed evaluation and series modules at [DLMF 18.9](https://dlmf.nist.gov/18.9), then record the locator actually read. |
| no source text was read | unread: `gauss_lobatto.rs` names no source; [DLMF 3.5](https://dlmf.nist.gov/3.5) is a permitted starting page for comparing its fixed-endpoint rules. Read a supporting formula before adding a locator; no equation number is asserted here. |

`tests/sverif.rs` contains no `#[ignore]`, so there is no passing ignored test to enable.
The full gate remains a factory check; this session is restricted to focused checks.

### Focused proof for this repair

`open_findings_have_actionable_offline_dispositions` in `tests/sverif.rs` checks
all finding dispositions and every citation label in the report against this table.
Before this repair it failed with `18.9.1: missing DLMF page address`. The repair
adds the page addresses and the required comparisons and removes stale claims of
pending requests. It does not mark any source read. The citation labels above
are inherited labels, not independently verified equations.

Passing the fresh numerical checks is independent evidence for the implemented
values, not evidence that a DLMF page, paper or book was read. F4/D6.2 therefore
remains open with a reason as allowed by this task.
