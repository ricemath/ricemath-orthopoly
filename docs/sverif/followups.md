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
