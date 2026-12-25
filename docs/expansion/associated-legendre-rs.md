# Associated Legendre functions and spherical harmonics (Rust)

Module `ricemath_orthopoly::assoc_legendre`, in `src/assoc_legendre.rs`. Later tasks for the other languages
read this note. The functions work at one point; the library `sht` is for whole fields.

Conventions: `T` is `f32` or `f64` (`Float`). `l` is the degree, `m` the order (`usize`, or `isize` for the
harmonics), both at most `MAX_ORDER`, `m <= l`. `x = cos(theta)` is in `[-1, 1]`; `theta` is the colatitude in
radians in `[0, pi]`; `phi` is the azimuth in radians. `Phase::CondonShortley` keeps the factor `(-1)^m` in the
function, `Phase::Omitted` leaves it out. The calls allocate nothing; the caller gives `out` for the tables.
The table layout is `out[l (l + 1) / 2 + m]`, length `(lmax + 1)(lmax + 2) / 2`.

## Signatures

```rust
pub enum Phase { CondonShortley, Omitted }

pub fn assoc_legendre_p<T: Float>(l: usize, m: usize, x: T, phase: Phase) -> Result<T, Error>
pub fn assoc_legendre_p_orthonormal<T: Float>(l: usize, m: usize, x: T, phase: Phase) -> Result<T, Error>
pub fn assoc_legendre_p_schmidt<T: Float>(l: usize, m: usize, x: T, phase: Phase) -> Result<T, Error>
pub fn assoc_legendre_p_with_dtheta<T: Float>(l: usize, m: usize, theta: T, phase: Phase) -> Result<(T, T), Error>
pub fn assoc_legendre_p_orthonormal_with_dtheta<T: Float>(l: usize, m: usize, theta: T, phase: Phase) -> Result<(T, T), Error>
pub fn assoc_legendre_p_schmidt_with_dtheta<T: Float>(l: usize, m: usize, theta: T, phase: Phase) -> Result<(T, T), Error>
pub fn assoc_legendre_p_all<T: Float>(lmax: usize, x: T, phase: Phase, out: &mut [T]) -> Result<(), Error>
pub fn assoc_legendre_p_orthonormal_all<T: Float>(lmax: usize, x: T, phase: Phase, out: &mut [T]) -> Result<(), Error>
pub fn assoc_legendre_p_schmidt_all<T: Float>(lmax: usize, x: T, phase: Phase, out: &mut [T]) -> Result<(), Error>
pub fn complex_spherical_harmonic<T: Float>(l: usize, m: isize, theta: T, phi: T, phase: Phase) -> Result<(T, T), Error>
pub fn real_spherical_harmonic<T: Float>(l: usize, m: isize, theta: T, phi: T, phase: Phase) -> Result<T, Error>
```

Normalisations: plain `P_l^m`; orthonormal `sqrt((2l+1)/(4 pi) (l-m)!/(l+m)!) P_l^m`; Schmidt
`sqrt((2 - delta_m0)(l-m)!/(l+m)!) P_l^m`. The derivative calls return `(value, d value / d theta)` and are
finite at both poles (the recurrence is differentiated; no division by `sin(theta)`). The complex harmonic
returns `(re, im)` of `N P_l^|m| e^(i m phi)`; with the phase, order `-m` equals `(-1)^m` times the conjugate of
order `m`. The real harmonic is `sqrt(2)` times the real part (`m > 0`) or the imaginary part of `Y_l^|m|`
(`m < 0`), and `Y_l0` for `m = 0`.

Errors: `OrderTooLarge` (names `l`, `lmax`), `InvalidInput` (names `m`, `x`, `theta`, `phi`), `LengthMismatch`
(name `out`).

## Method

The sectorial value `(2m-1)!! (1-x^2)^(m/2)`, the step `(2m+1) x P_m^m`, and the recurrence in the degree
`(l-m) P_l^m = (2l-1) x P_{l-1}^m - (l+m-1) P_{l-2}^m`, derived from the definition without a source. It runs on a
normalised copy, with a power-of-two exponent beside the values (steps of `2^64`), so high degree and small
`sin(theta)` do not underflow. Citation: method by name, `read: none`, `locator: missing`. No constant is fitted.

## Measured accuracy (f64, `tests/assoc_legendre.rs`, 2532 value comparisons and all derivative rows)

- Values: relative error below `2e-11` (plus `1e-14` absolute) against mpmath for `l <= 200`, all `m`.
  Near a pole at degree 2000 (`x = 1 - 2^-20`) the relative error is about `1e-10`, the usual `l^2 eps` growth of the
  forward recurrence; the tests allow `1e-9` there.
- Angle derivatives: the same bound for `l < 200`. For `l >= 200` near a pole the input `theta` goes through
  `cos(theta)`, rounded once; this is amplified by about `l^2`. Measured `4e-11` relative at `l = 2000`,
  `theta = 2^-10`; the tests allow `1e-9`.
- Sum rule at degree 2000 for `x` in `{1 - 2^-20, 0.3, 0, -1}`: relative error below `1e-9`.
- Orthonormality by `gauss_legendre` (40 nodes, `l <= 10`): below `1e-13`. Addition theorem up to `l = 40`: below `1e-13`.
- `f32`: relative `2e-4` for `l <= 20`.

## Left out, with the reason

- Uncertainty forms (`_u`): not added in this task. A first-order rule exists for the `_with_dtheta` calls
  (`sigma_P = |dP/dtheta| sigma_theta`, and `sigma_P = |dP/dx| sigma_x` with `dP/dx = -(dP/dtheta)/sin(theta)` away
  from the poles) and for the harmonics (partial derivatives in `theta` and `phi`). They need the types of
  `src/uncertain.rs`, its documents and checks, so they do not fit this task; each is listed in
  `docs/uncertainty-scope.md` as `out: uncertainty form deferred`. The `_all` calls have no `_u` form, as for
  the other `_all` calls (array outputs). The integer arguments `l`, `m` stay exact.
- Root re-exports and language bindings (`capi/`, Go, Python, ...): later tasks. The functions are in
  `docs/pages/functions.md` as sections of level four, so the language pages need no row yet; a later task makes
  them level three when it adds the binding.
- A derivative in `x` (it is singular at the poles); use the `theta` calls.
- A derivative in the `phi` direction and the harmonic gradient: not added (a product of the existing calls).
- Reference values come from `tools/oracle/gen_assoc_legendre.py` (exact integers and mpmath, 80+ digits). It does
  not use scipy: its sign and scale conventions differ, so the second route is the property tests.

## Languages

C (`capi/`), C# (`csharp/`), Java (`java/`) and Python ctypes (`python/`) and Perl (`perl/`, module `Math::RiceMath::Orthopoly::Special`), Fortran (`fortran/`) and R (`r/`, functions `op_*`) have these functions. Python pyo3, MATLAB and Excel do not have them yet; COBOL calls them directly (`cobol/README.md`).
