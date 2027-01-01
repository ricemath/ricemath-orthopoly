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

The latest disposition is Recheck 3 in `report.md`. Earlier uses of "open", "no" or
"SKIPPED" are historical; the statement table and Recheck 3 record their resolution.
No grade is assigned by this repair task.

| Finding | Disposition | Proof or reason |
|---|---|---|
| F1 | repaired by the R3 rows | D2.11: "R3-3: line-by-line method audit" in `report.md`; D6.5: the three `d6_5_` tests in `tests/sverif.rs`. Recheck 3 closes F1. |
| F2 | repaired by R3-4 | D1.28: "R3-4 upstream name map (D1.28)" in `report.md`. |
| F3 | repaired by R3-1 | D6.1/D6.4: `public_item_docs_match_audit` in `tests/sverif.rs`. |
| F4 / D6.2 | cannot be closed in this offline checkout yet | No DLMF, paper or book text exists under `docs/sources/`. The citation table below preserves the unread status and reason for every entry. `NEEDS_INPUT.json` requests the three permitted DLMF sections together. A successful numerical test cannot prove that a source was read. |
| F5 | repaired by R3-1 | D6.3: `public_item_docs_match_audit` in `tests/sverif.rs`. |
| F6 | repaired by R3-5 | D6.6: `binding_folders_are_named_in_plan_and_readme` in `tests/sverif.rs`. |
| Binding GAPs | repaired by the R3 rows | Recheck 3 closes them; D5.1-D5.16 and the binding replay matrix in `report.md` identify the binding tests. |

### F4: source-by-source reason

These are citation labels inherited from the report, not newly verified locators.
No source is marked read by this task.

| Citation label in the R3-4 table | Disposition and reason |
|---|---|
| 18.9.1 | unread: offline, no local DLMF section 18.9; requested. |
| 18.9.2 | unread: offline, no local DLMF section 18.9; requested. |
| 3.5.21 | unread: offline, no local DLMF section 3.5; requested. |
| 3.5.22 | unread: offline, no local DLMF section 3.5; requested. |
| 3.5.23–3.5.24 | unread: offline, no local DLMF section 3.5; requested. |
| 3.5.26–3.5.28 | unread: offline, no local DLMF section 3.5; requested. |
| 3.5.30 | unread: offline, no local DLMF section 3.5; requested. |
| Clenshaw (1955) | unread: no permitted local copy; locator remains missing. |
| Gautschi (2004) | unread: no permitted local copy; locator remains missing. |
| Golub and Welsch (1969) | unread: no permitted local copy; locator remains missing. |
| Golub–Welsch | unread: no permitted local copy; locator remains missing. |
| Gragg and Harrod (1984) | unread: no permitted local copy; locator remains missing. |
| Table 18.3.1 | unread: offline, no local DLMF section 18.3; requested. |
| Table 18.9.1 | unread: offline, no local DLMF section 18.9; requested. |
| no source text was read (gauss_lobatto.rs) | unread: the item docs name no source; requires a permitted source before adding a locator. |

`tests/sverif.rs` contains no `#[ignore]`, so there is no passing ignored test to enable.
The full gate remains a factory check; this session is restricted to focused checks.
