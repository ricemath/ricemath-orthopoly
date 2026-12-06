# Orthopoly expansion after release 0.1

This is a proposal, not a change to PLAN.md or an authorization to implement.
Inputs read: AGENTS.md, PLAN.md (scope, O1–O12, exclusions), PROVENANCE.md,
docs/sverif/dod.md, all 22 spec inventories, representative complete specs,
src/lib.rs re-exports and src/batch.rs public API. The done bar remains applicable.
Existing batch evaluation and Chebyshev/Legendre series batches are not new candidates.

SKIPPED: pinned upstream documentation and neighboring module names/docstrings;
no permitted local copy was supplied and this session prohibits network access.
No download was attempted. This is a repository-derived shortlist, not a complete
upstream inventory. Upstream availability beyond names already in specs is unverified.
No upstream implementation, denied source, fixture values or external data were used.
The separately required worker note is the administrative exception to the docs/sverif-only diff.

## Sources and licence checks

These checks compare PROVENANCE.md with the existing specs, not fresh upstream terms.
D: NIST DLMF chapter 18 (18.3, 18.9), public web mathematical reference, not code;
Q: DLMF section 3.5, same terms. Locators in drafts are inherited via named specs;
their direct-read date is the seed author's 2026-11-29, not this document's author.
O: mpmath 1.3.0 documentation, BSD-3-Clause; X: scipy 1.16.3 documentation,
BSD-3-Clause, limited here to permitted eval_*, roots_* and gammaln topics;
N: numpy 2.3.5 documentation, BSD-3-Clause. All three version/licence declarations
are recorded in PROVENANCE.md; fresh licence texts and docstrings are SKIPPED.
G: Gautschi (2004), Orthogonal Polynomials: Computation and Approximation,
textbook mathematical topic only; publication rights are not a code licence,
locator missing, read none. C: Clenshaw (1955), paper, same restriction, read none.
Use newly derived mathematics, never port code. No new reference source is approved here.
Fast-rule algorithm names below come only from PLAN.md; their papers, licences and
locators remain unchecked and need provenance approval before reading new material.
No separately licensed dataset is proposed. Any later dataset needs its own terms
and owner check before use. Oracle-generated fixtures must retain generator provenance.

## Cost and validation conventions

Each sketch uses T: Float, R<U> = Result<U, Error>, and caller-owned slices;
tuple outputs are values, not allocating containers. No sketch is a stable API.
Core cost is medium rows, including Rust, spec, oracle design and generated fixtures:
1–2 per new function for small additions. Larger estimates below split research and
implementation into bounded rows; no writing session exceeds 40 minutes.
B is the additional binding budget per independent function: C 1m, wasm 1m,
Go pure 1m, Go cgo 1m, ctypes 1m, pyo3 1m (6m total), with replay and docs.
These are conservative planning units; none of the estimates silently includes B.
No new runtime dependency or lint checker is proposed; oracle work extends the
existing generator only after authorization, with no code porting.
Perl and MATLAB are present project obligations too; owner must decide their added
rows before scheduling a full-surface release (not included in B).
O means mpmath at 60 digits on the actual rounded inputs; X means scipy float64
or an explicitly independent second formula when no scipy oracle exists; P means
independent properties. None may call the new implementation to generate references.
Draft tolerances are policies to measure in the oracle, not fitted constants or
claims that current fixtures cover new functions. All new tests must take <1 minute.

## Candidate table

| Id | Kind; owner | Name and Rust signature sketch | User reason and its source | Source and licence | Oracle routes | Size (medium rows) | Needs / decision before starting |
|---|---|---|---|---|---|---|---|
| C1 | Convenience; NUM-7 | `gauss_legendre_interval(a: T, b: T, nodes: &mut [T], weights: &mut [T]) -> R<()>` | Integrators already have interval endpoints and should not repeat the change of variable (frequent use derived from spec/gauss_legendre.yaml). | Q, O/X BSD-3-Clause as above | O: independently mapped high-precision rule; X: mapped roots_legendre; P: interval moments through 2n-1. | Core 1–2m + B | No new dependency/tool; decide overflow policy and strict a<b; draft gauss_legendre_interval.yaml. |
| C2 | Convenience; NUM-7 | `shifted_legendre_p(n: usize, x: T) -> R<T>` | Unit-interval basis users avoid manually mapping every argument (normalization use derived from spec/legendre_p.yaml). | D, O/X BSD-3-Clause | O: high-precision P_n(2x-1); X: eval_legendre at independently transformed input; P: recurrence, reflection, unit-interval orthogonality. | Core 1–2m + B | No new tools; decide initial [0,1] domain and later derivative/fill forms; draft shifted_legendre_p.yaml. |
| C3 | Convenience; NUM-7 | `chebyshev_series_with_derivative(coeffs: &[T], x: T) -> R<(T, T)>` | Spectral approximation users need value and slope together (frequent use from spec/chebyshev_series.yaml and derivative forms of spec/chebyshev_t.yaml). | D, C paper, O/X BSD-3-Clause | O: high-precision basis/derivative sum; X: independent eval_chebyt and k*eval_chebyu(k-1,x) derivative sum; P: one-hot, linearity, endpoints. | Core 1–2m + B | No new tools; approve derivative condition bound; draft chebyshev_series_with_derivative.yaml. |
| C4 | Convenience; NUM-7 | `legendre_series_with_derivative(coeffs: &[T], x: T) -> R<(T, T)>` | Polynomial fit users need a slope without making derivative coefficients (frequent use from spec/legendre_series.yaml and spec/legendre_p.yaml). | D, C paper, O/X BSD-3-Clause | O: independent high-precision sum; X: eval_legendre and Jacobi derivative identity; P: constants, one-hot, linearity. | Core 1–2m + B | No new tools; measure derivative conditioning; draft legendre_series_with_derivative.yaml. |
| C5 | Sibling; NUM-7 | `chebyshev_v(n: usize, x: T) -> R<T>` | Endpoint-asymmetric bases complement T/U (textbook topic named in PLAN's third-kind exclusion). | D via existing recurrence specs; O/X BSD-3-Clause, new V documentation SKIPPED | O: independently normalized Jacobi; X: eval_jacobi with independent norm; P: recurrence and V/W reflection. | Core 1–2m + B | PLAN gives only later-release deferral, no technical reason; still excluded until approved. Confirm normalization; shared chebyshev_v_w.yaml. |
| C6 | Sibling; NUM-7 | `chebyshev_w(n: usize, x: T) -> R<T>` | The reflected endpoint convention saves users a basis conversion (PLAN's fourth-kind topic). | D via existing recurrence specs; O/X BSD-3-Clause, new W documentation SKIPPED | O/X: independently normalized Jacobi; P: recurrence and reflection, including both endpoints. | Core 1–2m + B | Same later-release deferral as C5 still holds; pair with C5 but preserve separate fixtures/functions. Shared chebyshev_v_w.yaml. |
| C7 | Sibling; NUM-7 | `orthonormal_value(family: Family<T>, n: usize, x: T) -> R<T>` | High-order users need normalized bases before conventional values overflow (PLAN's orthonormal-scaled topic). | D/Q, O/X BSD-3-Clause | O: norms and values at high precision; X: eval_* with independent log norms; P: weighted inner products. | Core 2m initially for one family + B; each additional family 1–2m + B | PLAN defers very-high-order scaled forms; still holds: multiplying an overflowed result is inadequate. Decide exponent-carrying output versus ordinary normalization and supported families. |
| C8 | Sibling; NUM-7 | `gauss_legendre_fast(nodes: &mut [T], weights: &mut [T]) -> R<()>` | Large-rule users need lower construction cost (PLAN's fast O(n) topic). | PLAN only for algorithm names; new paper/licence review required; Q, O/X BSD-3-Clause for baseline | O: high-precision roots; X: roots_legendre where practical; P: moments plus measured scaling. | Research 2m, core 2–4m + B | Later-release performance deferral still holds; approve sources and benchmark orders, asymptotic accuracy proof and fallback before scheduling. No claimed O(n) implementation yet. |
| C9 | Sibling; NUM-7 | `modified_chebyshev(modified_moments: &[T], base_alpha: &[T], base_beta: &[T], alpha: &mut [T], beta: &mut [T], work: &mut [T]) -> R<()>` | Arbitrary-weight users may have moments rather than discrete nodes (G textbook topic and PLAN exclusion). | G text only, locator missing/read none; O/N BSD-3-Clause | O: independent high-precision moment reconstruction; X: second formula from independent moment linear systems; P: known measures, mass scaling. | Research 2m, core 2–4m + B | General later-release deferral still holds; numerical conditioning and scratch size unresolved. Read approved textbook, define moment convention and positivity/failure checks; no ORTHPOL code. |
| C10 | Sibling; NUM-7 | `legendre_p_complex(n: usize, z: (T, T)) -> R<(T, T)>` | Complex-plane polynomial users need the same recurrence (PLAN's complex-argument topic). | D, O BSD-3-Clause; scipy complex support unverified | O: mpmath complex polynomial; X: independent finite polynomial formula; P: conjugation and real-axis reduction. | Core 1–2m + B initially; other families separately | PLAN deferral still holds: Float is real and complex overflow/error conventions need design. Pair representation avoids an unapproved dependency; owner must choose the public type. |
| C11 | Sibling; NUM-7 proposed | `associated_legendre_p(n: usize, m: usize, x: T) -> R<T>` | Angular expansions require degree and order (PLAN's associated-Legendre topic). | PLAN topic only; new mathematical source approval required; O/X licences BSD-3-Clause, function availability SKIPPED | O/X: permitted independent functions to be confirmed; P: m=0 reduction, parity, orthogonality. | Research 1m, core 1–2m + B | PLAN later-release deferral still holds; source scope, phase, normalization, endpoint and integer-order domain need approval; no source text read. |
| C12 | Adjacent; NUM-7 proposed, catalog ownership unresolved | `spherical_harmonic_real(l: usize, m: isize, theta: T, phi: T) -> R<T>` | Angular spectral users combine associated Legendre values with azimuthal factors (PLAN's spherical-harmonics topic). | PLAN only; source extension/terms review required; proposed O/X BSD-3-Clause, names SKIPPED | O/X: independently normalized harmonics after source approval; P: angular orthogonality, phase and periodicity. | Research 1–2m, core 1–2m + B after C11 | PLAN later-release deferral still holds. No external catalog available to assign a different shelf id; confirm owner, radians and real-basis convention first. |
| C13 | Adjacent; NUM-2 ricemath-quad | `gauss_kronrod_pair(nodes: &mut [T], gauss_weights: &mut [T], kronrod_weights: &mut [T], work: &mut [T]) -> R<()>` | Adaptive integration users need nested error estimates (PLAN explicitly assigns Kronrod to ricemath-quad). | PLAN ownership; Q baseline, new extension source/terms review required | O: independent high-precision moment construction; X: independent second formula, not claimed scipy support; P: nesting, moments, positivity where guaranteed. | Research 2m, core 2–4m + B in owning crate | Ownership reason still holds: do not add here. Confirm available orders, positivity domain and owning-crate done bar; no cross-crate dependency authorized. |

The mathematical exclusions above account for PLAN's later list. Python and other
languages already have surfaces here, so they are release-maintenance scope rather
than new numerical candidates. Platform-matrix work is verification, not a function.
No claim is made that an upstream API was exhaustively enumerated.

## Proposed acceptance and sequencing

The five drafts below use the existing spec field set with status proposed. Their
fixture names and Rust test paths are future destinations, not files added now.
Before any code row, authorize oracle/generator/common-helper work separately under
the fixture rule; a normal function row cannot edit those protected paths. Generate
both precisions and MANIFEST entries without calling the implementation. Confirm
new module/re-export integration scope separately under O12. Carry the done bar's
error, documentation, no_std, allocation, f32 arithmetic and binding requirements.
Initial drafts restrict convenience evaluation to compact domains to avoid inventing
an overflow promise; expanding those domains requires its own approved criterion.
Future tests named in every draft must cover invalid inputs, boundary orders and
cancellation, with runtime below one minute. This proposal changes no Petri net,
service state, dependency, implementation, fixture or current spec status.

## Ranked candidates and decisions before work

1. C1 — [gauss_legendre_interval](proposed/gauss_legendre_interval.yaml): approve strict interval ordering, representability errors and transformed error bounds; highest reuse with one function.
2. C2 — [shifted_legendre_p](proposed/shifted_legendre_p.yaml): approve compact initial domain and mapping-error bound; derivative/fill variants are separate follow-ups.
3. C3 — [chebyshev_series_with_derivative](proposed/chebyshev_series_with_derivative.yaml): approve full c_0 convention and derivative condition model.
4. C4 — [legendre_series_with_derivative](proposed/legendre_series_with_derivative.yaml): approve differentiated Clenshaw design and oracle-derived tolerance.
5. C5 — [chebyshev_v](proposed/chebyshev_v_w.yaml): approve third-kind normalization and independent Jacobi oracle before code.
6. C6 — [chebyshev_w](proposed/chebyshev_v_w.yaml): approve fourth-kind/reflection convention; share design with C5, not reference outputs.
7. C7 — orthonormal_value: decide ordinary versus exponent-carrying scale and first family before drafting the implementation rows.
8. C11 — associated_legendre_p: approve added source scope, normalization and integer-order domain.
9. C9 — modified_chebyshev: complete permitted textbook research and specify moment/scratch/positivity contracts.
10. C8 — gauss_legendre_fast: approve paper sources, measurable speed target, order range and stable fallback.
11. C10 — legendre_p_complex: settle public complex representation and finite/overflow semantics without new dependency.
12. C12 — spherical_harmonic_real: resolve catalog ownership and angle/phase conventions after C11.
13. C13 — gauss_kronrod_pair: hand scope to NUM-2; its owner must approve the algorithm, sources and release obligations.
