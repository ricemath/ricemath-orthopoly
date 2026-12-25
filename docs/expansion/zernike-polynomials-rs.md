# Zernike polynomials (Rust)

Module `ricemath_orthopoly::zernike`, in `src/zernike.rs`. Later tasks for the other languages read this note.
The module is not re-exported at the crate root; use the module path. The calls allocate nothing; the fit
takes work memory from the caller.

Conventions: `T` is `f32` or `f64` (`Float`). `n` is the radial order (at most `MAX_ORDER`), `m` the azimuthal
order (`isize`), `|m| <= n` and `n - |m|` even. `m >= 0` is the cosine term, `m < 0` the sine term. `rho` is the
radius in units of the disc radius, `[0, 1]`; `theta` is in radians; `(x, y)` has `hypot(x, y) <= 1`. A
coefficient, the wavefront and the rms error share one unit (waves, micrometres, ...).

## Signatures

```rust
pub enum Normalisation { Unit, Orthonormal }   // Unit: R(1) = 1. Orthonormal: mean square 1 on the disc (Noll)
pub enum IndexOrder { Osa, Noll }              // coefficient i is OSA j = i, or Noll j = i + 1

pub fn zernike_radial<T: Float>(n: usize, m: isize, rho: T) -> Result<T, Error>
pub fn zernike_radial_with_derivative<T: Float>(n: usize, m: isize, rho: T) -> Result<(T, T), Error>
pub fn zernike<T: Float>(n: usize, m: isize, rho: T, theta: T, norm: Normalisation) -> Result<T, Error>
pub fn zernike_with_gradient<T: Float>(n: usize, m: isize, x: T, y: T, norm: Normalisation) -> Result<(T, T, T), Error>
pub fn osa_to_nm(j: usize) -> Result<(usize, isize), Error>
pub fn nm_to_osa(n: usize, m: isize) -> Result<usize, Error>
pub fn noll_to_nm(j: usize) -> Result<(usize, isize), Error>
pub fn nm_to_noll(n: usize, m: isize) -> Result<usize, Error>
pub fn zernike_wavefront<T: Float>(coeffs: &[T], order: IndexOrder, norm: Normalisation, rho: T, theta: T) -> Result<T, Error>
pub fn zernike_wavefront_with_gradient<T: Float>(coeffs: &[T], order: IndexOrder, norm: Normalisation, x: T, y: T) -> Result<(T, T, T), Error>
pub fn zernike_fit_work_len(ncoeffs: usize) -> usize                       // (ncoeffs + 1)^2
pub fn zernike_fit<T: Float>(order: IndexOrder, norm: Normalisation, xs: &[T], ys: &[T], values: &[T], coeffs: &mut [T], work: &mut [T]) -> Result<(), Error>
pub fn zernike_rms<T: Float>(coeffs: &[T], order: IndexOrder, norm: Normalisation) -> Result<T, Error>        // piston left out
pub fn zernike_rms_total<T: Float>(coeffs: &[T], order: IndexOrder, norm: Normalisation) -> Result<T, Error>  // piston kept
```

Errors: `OrderTooLarge` (names `n`, `j`), `InvalidInput` (names `m`, `rho`, `theta`, `x`, `y`, `j`, `coeffs`,
`values`, `points`), `LengthMismatch` (names `ys`, `values`, `work`), `EmptySlice` (names `coeffs`, `xs`).
`zernike_fit` returns `InvalidInput` name `points` when there are fewer points than coefficients or when the points
do not fix the coefficients (rank deficient); a point outside the disc gives `InvalidInput` name `x`.

## Normalisation and index rules

`Orthonormal` multiplies by `sqrt(n + 1)` for `m = 0` and `sqrt(2 (n + 1))` for `m != 0`, so every term has mean
square 1 over the disc and `zernike_rms` is the root of the sum of squares of the coefficients without piston.
`Unit` has the radial polynomial with value 1 at the rim; its mean square is `1 / (n + 1)` for `m = 0` and
`1 / (2 (n + 1))` for `m != 0`, and `zernike_rms` weights the coefficients by it.

OSA/ANSI (from 0): `j = (n (n + 2) + m) / 2`; each `n` is a block of `n + 1` indices and `m` rises from `-n` in steps
of 2. Noll (from 1): blocks of `n + 1` in the order of `n`; in a block by `|m|` rising; for `m != 0` the even `j` is
the cosine term (`m > 0`) and the odd `j` the sine term. Both maps are one-to-one for the first 1000 terms
(`tests/zernike.rs`); the Noll rule is checked against a sort by the definition.

First 15 terms (`j: (n, m)`):

| OSA j | (n, m) | Noll j | (n, m) |
|---|---|---|---|
| 0 | (0, 0) | 1 | (0, 0) |
| 1 | (1, -1) | 2 | (1, 1) |
| 2 | (1, 1) | 3 | (1, -1) |
| 3 | (2, -2) | 4 | (2, 0) |
| 4 | (2, 0) | 5 | (2, -2) |
| 5 | (2, 2) | 6 | (2, 2) |
| 6 | (3, -3) | 7 | (3, -1) |
| 7 | (3, -1) | 8 | (3, 1) |
| 8 | (3, 1) | 9 | (3, -3) |
| 9 | (3, 3) | 10 | (3, 3) |
| 10 | (4, -4) | 11 | (4, 0) |
| 11 | (4, -2) | 12 | (4, 2) |
| 12 | (4, 0) | 13 | (4, -2) |
| 13 | (4, 2) | 14 | (4, 4) |
| 14 | (4, 4) | 15 | (4, -4) |

## Method

`R_n^m(rho) = rho^m S(rho^2)`, `S` of degree `k = (n - m) / 2`; orthogonality with weight `rho` on `[0, 1]` and
`R(1) = 1` fix `S(s) = (-1)^k P_k^(m,0)(1 - 2 s)` (a Jacobi polynomial), run by the stable three-term recurrence of
`jacobi_p`. For `x` and `y` the term is the real or imaginary part of `(x + i y)^|m|` times `S(x^2 + y^2)`, so the
gradient is polynomial and finite at the centre. The fit is a QR factorisation built by one Givens rotation for
each point (no normal equations); the work slice holds the triangular factor, the rotated right side and one row.
Citation: method by name, `read: none`, `locator: missing`. No constant is fitted or taken from memory.

## Measured accuracy (f64, `tests/zernike.rs`)

- Radial values and slopes against exact rational arithmetic, `n` up to 31: worst error is `1.6e-4` of the allowed
  `1e-10` relative plus `1e-12` absolute, about `2e-14` relative.
- Full polynomials and Cartesian gradients against mpmath (60 digits), both normalisations, and the polar call at
  the same points: worst error `4.9e-4` of the same allowance, about `5e-14`.
- Orthogonality of the first 36 OSA terms by Gauss-Legendre (24 nodes) and 64 angles: below `1.2e-14`.
- Mean squares equal the exact rational integrals to `1e-12` relative.
- Fit of 28 known coefficients on a 12-step grid (OSA and Noll, both normalisations): below `1e-10`.
- `f32`: relative `1e-3` plus `1e-4` absolute for `n <= 10`.

## Left out, with the reason

- Uncertainty forms (`_u`): not added in this task. First-order rules exist (for the value,
  `sigma_Z = sqrt((Z_x sigma_x)^2 + (Z_y sigma_y)^2)` from `zernike_with_gradient`, and for the wavefront the same
  with `zernike_wavefront_with_gradient`; for the rms, `sigma = |sum c_i sigma_i w_i| / rms`), but they need the
  types, documents and checks of `src/uncertain.rs`, which this task does not change. Each new function is listed in
  `docs/uncertainty-scope.md` as `out: uncertainty form deferred`. The integer arguments stay exact.
- Root re-exports and the bindings (`capi/`, Go, Python, ...): later tasks. In `docs/pages/functions.md` the
  functions are sections of level four, as for `assoc_legendre`.
- A fit with weights, or with a mask for a ring or an obscured disc (annular Zernike polynomials): not added.
- Fits in the Fringe order: not added; the two orders asked for are given.
- `PLAN.md`: Zernike polynomials were not in its "later" list, so there was no item to remove.
- Reference values come from `tools/oracle/gen_zernike.py` (exact rationals and mpmath). It does not use scipy
  (it has no Zernike polynomials); the second route is the quadrature and property tests.

## Languages

C (`capi/`), C# (`csharp/`), Java (`java/`) and Python ctypes (`python/`) and Perl (`perl/`, module `Math::RiceMath::Orthopoly::Special`), Fortran (`fortran/`) and R (`r/`, functions `op_*`) have these functions. Python pyo3, MATLAB and Excel do not have them yet; COBOL calls them directly (`cobol/README.md`).
