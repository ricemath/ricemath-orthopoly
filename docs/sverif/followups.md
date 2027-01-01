# Open follow-ups after Recheck 4 (2027-01-01)

Overall grade B. F4/D6.2 is the only open finding: independent citation reads
remain unavailable offline. No numerical repair is requested. The report's final
findings table records the commands rerun for all closed findings.

| Finding | Disposition | Proof or reason |
|---|---|---|
| F1 | repaired; independently rechecked, closed | `cargo test --offline --locked -j 2 --test sverif`: fresh, boundary, property and d6_5 tests; written D2.11 method audit in report.md. |
| F2 | repaired; independently rechecked, closed | `python3 -I tools/sverif/fresh_points.py --audit --check`: current D1.28 name map. |
| F3 | repaired; independently rechecked, closed | `public_item_docs_match_audit`: Errors sections and examples. |
| F4 / D6.2 | cannot be closed in this offline checkout; open limit, grade B | No permitted mathematical source text in docs/sources/. All 29 citation labels below remain unread; numerical agreement is not a citation read. |
| F5 | repaired; independently rechecked, closed | `public_item_docs_match_audit`: per-function f32 policies. |
| F6 | repaired; independently rechecked, closed | `binding_folders_are_named_in_plan_and_readme`. |
| Binding GAPs | repaired; independently rechecked, closed | Binding inventory tests in tests/sverif.rs and focused binding contracts in report.md. |

## F4: remaining source reads

Read permitted copies of the listed DLMF pages and cited papers/books. Compare
each relevant formula and convention with the modules named in the report's
citation table; record only locators actually read. A source that cannot be used
under PROVENANCE.md and AGENTS.md remains a limit with its reason and grade.
Do not substitute ORTHPOL, ACM TOMS code, Numerical Recipes, GPL/LGPL code, Boost
source or paid standards. No new citation locator is asserted here.

These are inherited citation labels, not newly verified locators. The table is
retained for every label emitted by `citations_table()`; `--audit --check` and
`open_findings_have_actionable_offline_dispositions` check the inventories.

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

No source is marked read by this recheck. The default isolated Python imports
mpmath and the independent 60-digit oracle check passes. These results establish
numerical evidence only; F4 remains open with grade B until permitted source
reads are completed. The final-head full gate is a factory check.
