# WebAssembly module and JavaScript wrapper

The module in `wasm/` is a thin layer over `capi/`, with no algorithm of its own
and no host imports. The module and JavaScript wrapper are packaged as the npm
package `@ricemath/orthopoly` (see "npm package" below).

## Install from npm

```sh
npm install @ricemath/orthopoly
```

Use Node 22 or later. The npm page is https://www.npmjs.com/package/@ricemath/orthopoly.

## Build

The owner installs the target once; the gate does not install it:

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown -p ricemath-orthopoly-wasm
```

The output is `target/wasm32-unknown-unknown/release/ricemath_orthopoly_wasm.wasm`.
No wasm-bindgen, wasm-pack or npm is needed. The gate copies the module to
`target/wasm/ricemath_orthopoly_wasm.wasm` for the Node checks.

## Module ABI

All function names below have the prefix `rm_orthopoly_wasm_`. These are the
56 ABI functions. `ptr`, `usize` and selectors use 32-bit integers in this target;
`status` is an i32. Pointers are byte offsets in the exported `memory`.
`T` is f64 for unsuffixed operations and f32 for operations ending in `_f32`.

| Name after prefix | Arguments | Result |
|---|---|---|
| `alloc` | `bytes: usize` | ptr; 8-byte alignment; zero on zero size, invalid size or failure |
| `free` | `ptr, bytes: usize` | void; matching allocation and size; null or zero size is a no-op |
| `result_ptr` | none | ptr to two f64 slots |
| `result_ptr_f32` | none | ptr to two f32 slots |
| `error_ptr` | none | ptr to shared error record |
| `status_name` | `status: i32` | ptr to static zero-terminated name |
| `version` | none | ptr to static zero-terminated core version |
| `max_order` | none | usize maximum supported order |
| `value` | `routine: u32, n: usize, a: T, b: T, x: T` | status; value in slot 0 |
| `value_with_derivative` | `routine: u32, n: usize, a: T, b: T, x: T` | status; value, derivative in slots 0, 1 |
| `value_all` | `routine: u32, a: T, b: T, x: T, out: ptr, len: usize` | status; out[len] = p_0 through p_(len-1) |
| `family_check` | `family: i32, a: T, b: T` | status |
| `family_support` | `family: i32, a: T, b: T` | status; support endpoints in slots 0, 1 |
| `family_is_symmetric` | `family: i32, a: T, b: T` | status; slot 0 = 1 or 0 |
| `recurrence_coefficients` | `family: i32, a: T, b: T, k: usize` | status; alpha_k, beta_k in slots 0, 1 |
| `recurrence_table` | `family: i32, a: T, b: T, alpha: ptr, beta: ptr, len: usize` | status; alpha[len], beta[len] |
| `series` | `kind: u32, coeffs: ptr, len: usize, x: T` | status; sum in slot 0 |
| `gauss` | `rule: u32, a: T, b: T, nodes: ptr, weights: ptr, work: ptr, n: usize` | status; nodes[n], weights[n]; work[n] for rules 5–10 |
| `gauss_from_recurrence` | `alpha: ptr, beta: ptr, nodes: ptr, weights: ptr, work: ptr, n: usize` | status; input alpha[n], beta[n]; output nodes[n], weights[n]; work[n] |
| `discrete` | `method: u32, nodes: ptr, weights: ptr, n: usize, alpha: ptr, beta: ptr, m: usize, work: ptr` | status; input nodes[n], weights[n]; output alpha[m], beta[m]; work[2*n] |
| `value_f32` | `routine: u32, n: usize, a: T, b: T, x: T` | status; value in slot 0 |
| `value_with_derivative_f32` | `routine: u32, n: usize, a: T, b: T, x: T` | status; value, derivative in slots 0, 1 |
| `value_all_f32` | `routine: u32, a: T, b: T, x: T, out: ptr, len: usize` | status; out[len] = p_0 through p_(len-1) |
| `family_check_f32` | `family: i32, a: T, b: T` | status |
| `family_support_f32` | `family: i32, a: T, b: T` | status; support endpoints in slots 0, 1 |
| `family_is_symmetric_f32` | `family: i32, a: T, b: T` | status; slot 0 = 1 or 0 |
| `recurrence_coefficients_f32` | `family: i32, a: T, b: T, k: usize` | status; alpha_k, beta_k in slots 0, 1 |
| `recurrence_table_f32` | `family: i32, a: T, b: T, alpha: ptr, beta: ptr, len: usize` | status; alpha[len], beta[len] |
| `series_f32` | `kind: u32, coeffs: ptr, len: usize, x: T` | status; sum in slot 0 |
| `gauss_f32` | `rule: u32, a: T, b: T, nodes: ptr, weights: ptr, work: ptr, n: usize` | status; nodes[n], weights[n]; work[n] for rules 5–10 |
| `gauss_from_recurrence_f32` | `alpha: ptr, beta: ptr, nodes: ptr, weights: ptr, work: ptr, n: usize` | status; input alpha[n], beta[n]; output nodes[n], weights[n]; work[n] |
| `discrete_f32` | `method: u32, nodes: ptr, weights: ptr, n: usize, alpha: ptr, beta: ptr, m: usize, work: ptr` | status; input nodes[n], weights[n]; output alpha[m], beta[m]; work[2*n] |

Only the parameters shown in these selector tables are used; pass zero for others.

| Routine code | Polynomial | a | b |
|---|---|---|---|
| 0 | Legendre P | ignored | ignored |
| 1 | Chebyshev T | ignored | ignored |
| 2 | Chebyshev U | ignored | ignored |
| 3 | Hermite H | ignored | ignored |
| 4 | Hermite He | ignored | ignored |
| 5 | Laguerre L | ignored | ignored |
| 6 | Generalized Laguerre | alpha | ignored |
| 7 | Gegenbauer | lambda | ignored |
| 8 | Jacobi | alpha | beta |

| Family code | Family | a | b |
|---|---|---|---|
| 0 | Legendre | ignored | ignored |
| 1 | Chebyshev T | ignored | ignored |
| 2 | Chebyshev U | ignored | ignored |
| 3 | Hermite H | ignored | ignored |
| 4 | Hermite He | ignored | ignored |
| 5 | Laguerre | alpha | ignored |
| 6 | Gegenbauer | lambda | ignored |
| 7 | Jacobi | alpha | beta |

| Series kind | Series |
|---|---|
| 0 | Chebyshev |
| 1 | Legendre |

| Rule code | Gauss rule | a | b |
|---|---|---|---|
| 0 | Legendre | ignored | ignored |
| 1 | Chebyshev T | ignored | ignored |
| 2 | Chebyshev U | ignored | ignored |
| 3 | Lobatto Legendre | ignored | ignored |
| 4 | Radau Legendre | ignored | ignored |
| 5 | Hermite | ignored | ignored |
| 6 | Hermite E | ignored | ignored |
| 7 | Laguerre | ignored | ignored |
| 8 | Generalized Laguerre | alpha | ignored |
| 9 | Gegenbauer | lambda | ignored |
| 10 | Jacobi | alpha | beta |

| Method code | Discrete method |
|---|---|
| 0 | Stieltjes |
| 1 | Lanczos |

The separate f64 and f32 scalar buffers each contain two slots. Only success
changes scalar results; a scalar operation need not change the unused slot.
Each routine replaces the shared error record, including on success. Unknown
routine, series, rule or method selectors return 100 and clear other error fields
without calling the C API; unknown families return 9.

The error record is 104 bytes, little-endian, with this layout:

| Byte offset | Field | Type |
|---|---|---|
| 0 | value | u64: offending order or found length |
| 8 | limit | u64: maximum order or expected length |
| 16 | status | i32 |
| 20 | name | 20 bytes: zero-terminated input name, at most 19 text bytes |
| 40 | reason | 64 bytes: zero-terminated reason, at most 63 text bytes |

Success clears error details. Invalid input fills name and reason; order and
length errors fill name, value and limit; empty input fills name; no convergence
fills reason. Other statuses leave only status set. Read static strings without
freeing them. Read scalar and error buffers before another routine changes them.

For direct ABI calls, arrays must be aligned for T and valid for the stated
length. Writable regions must be exclusive, must not overlap other arguments,
and must not overlap static buffers. A zero-length array may use a null pointer;
a null array of positive length returns 6. Check status before reading outputs:
array contents on error are undefined, as in the [C API](c-api.md). Work arrays
are scratch storage; discrete calls require 1 <= m <= n. Free allocations with
the original pointer and byte count. An allocation can grow memory: recreate
views after allocation or growth, and do not use freed storage.

The associated Legendre and Zernike calls write their results to an array `out` that
the caller owns (one to three items of `T`); only a success writes it. Each name has
an `_f32` form. Selectors that are not listed return 100 without calling the C API.
Phase, `norm` and `order` codes are those of the [C API](c-api.md).

| Name after prefix | Arguments | Result |
|---|---|---|
| `assoc` | `kind, l, m: usize, x: T, phase: i32, out` | status; kind 0 plain, 1 orthonormal, 2 Schmidt |
| `assoc_dtheta` | `kind, l, m, theta: T, phase, out` | status; `out` holds value and slope in theta |
| `assoc_all` | `kind, lmax, x: T, phase, out, len` | status; table `out[l (l + 1) / 2 + m]` |
| `harmonic` | `kind, l, m: isize, theta: T, phi: T, phase, out` | status; kind 0 complex (`re`, `im`), 1 real |
| `zernike_radial` | `deriv, n, m: isize, rho: T, out` | status; `deriv` 1 adds the slope |
| `zernike` | `n, m, rho: T, theta: T, norm: i32, out` | status |
| `zernike_gradient` | `n, m, x: T, y: T, norm, out` | status; `out` holds value, dx, dy |
| `zernike_wavefront` | `coeffs, len, order, norm, a: T, b: T, out, gradient` | status; `gradient` 1 reads `a, b` as `x, y` and writes value, dx, dy |
| `zernike_fit` | `order, norm, xs, ys, values, npoints, coeffs, ncoeffs, work, nwork` | status |
| `zernike_rms` | `total, coeffs, len, order, norm, out` | status; `total` 1 keeps the piston |
| `zernike_index` | `kind: u32, a: usize, b: isize, out: *mut f64` | status; kinds 0 OSA to (n, m), 1 Noll to (n, m), 2 and 3 (n, m) to OSA or Noll; no `_f32` form |
| `zernike_fit_work_len` | `ncoeffs: usize` | usize; `(ncoeffs + 1)^2`; no `_f32` form |

## JavaScript wrapper

`wasm/js/orthopoly.js` exports `load`, `OrthopolyError` and `STATUS`.
`load(source)` accepts a `BufferSource` or compiled `WebAssembly.Module`, and
returns a Promise of `{ version, maxOrder, exports, f64, f32 }`. It instantiates
without imports. `load()` with no argument loads `orthopoly.wasm` (the
`WASM_FILE` export) next to `orthopoly.js`: Node reads the file, a browser
fetches it from that URL. `exports` gives the raw module exports;
`version` is the core version and `maxOrder` is the order limit.

Each precision interface has the same 73 members below. All scalar arguments and
results are JavaScript numbers. `A` means `Float64Array` for `f64` and
`Float32Array` for `f32`; derivative and support pairs are ordinary number arrays.
`ArrayLike<number>` inputs are copied. The declarations are in `orthopoly.d.ts`.

| Member and arguments | Result |
|---|---|
| `legendreP(n: number, x: number)` | number |
| `legendrePWithDerivative(n: number, x: number)` | [value, derivative] |
| `legendrePAll(x: number, count: number)` | A with count values p_0 through p_(count-1) |
| `chebyshevT(n: number, x: number)` | number |
| `chebyshevTWithDerivative(n: number, x: number)` | [value, derivative] |
| `chebyshevTAll(x: number, count: number)` | A with count values p_0 through p_(count-1) |
| `chebyshevU(n: number, x: number)` | number |
| `chebyshevUWithDerivative(n: number, x: number)` | [value, derivative] |
| `chebyshevUAll(x: number, count: number)` | A with count values p_0 through p_(count-1) |
| `hermiteH(n: number, x: number)` | number |
| `hermiteHWithDerivative(n: number, x: number)` | [value, derivative] |
| `hermiteHAll(x: number, count: number)` | A with count values p_0 through p_(count-1) |
| `hermiteHe(n: number, x: number)` | number |
| `hermiteHeWithDerivative(n: number, x: number)` | [value, derivative] |
| `hermiteHeAll(x: number, count: number)` | A with count values p_0 through p_(count-1) |
| `laguerreL(n: number, x: number)` | number |
| `laguerreLWithDerivative(n: number, x: number)` | [value, derivative] |
| `laguerreLAll(x: number, count: number)` | A with count values p_0 through p_(count-1) |
| `genLaguerreL(n: number, alpha: number, x: number)` | number |
| `genLaguerreLWithDerivative(n: number, alpha: number, x: number)` | [value, derivative] |
| `genLaguerreLAll(alpha: number, x: number, count: number)` | A with count values p_0 through p_(count-1) |
| `gegenbauerC(n: number, lambda: number, x: number)` | number |
| `gegenbauerCWithDerivative(n: number, lambda: number, x: number)` | [value, derivative] |
| `gegenbauerCAll(lambda: number, x: number, count: number)` | A with count values p_0 through p_(count-1) |
| `jacobiP(n: number, alpha: number, beta: number, x: number)` | number |
| `jacobiPWithDerivative(n: number, alpha: number, beta: number, x: number)` | [value, derivative] |
| `jacobiPAll(alpha: number, beta: number, x: number, count: number)` | A with count values p_0 through p_(count-1) |
| `familyCheck(family: Family)` | void; throws on invalid family |
| `familySupport(family: Family)` | [lo, hi] |
| `familyIsSymmetric(family: Family)` | boolean |
| `recurrenceCoefficients(family: Family, k: number)` | { alpha: number, beta: number } |
| `recurrenceTable(family: Family, count: number)` | { alpha: A, beta: A } |
| `chebyshevSeries(coeffs: ArrayLike<number>, x: number)` | number |
| `legendreSeries(coeffs: ArrayLike<number>, x: number)` | number |
| `gaussLegendre(n: number)` | { nodes: A, weights: A } |
| `gaussChebyshevT(n: number)` | { nodes: A, weights: A } |
| `gaussChebyshevU(n: number)` | { nodes: A, weights: A } |
| `gaussLobattoLegendre(n: number)` | { nodes: A, weights: A } |
| `gaussRadauLegendre(n: number)` | { nodes: A, weights: A } |
| `gaussHermite(n: number)` | { nodes: A, weights: A } |
| `gaussHermiteE(n: number)` | { nodes: A, weights: A } |
| `gaussLaguerre(n: number)` | { nodes: A, weights: A } |
| `gaussGenLaguerre(alpha: number, n: number)` | { nodes: A, weights: A } |
| `gaussGegenbauer(lambda: number, n: number)` | { nodes: A, weights: A } |
| `gaussJacobi(alpha: number, beta: number, n: number)` | { nodes: A, weights: A } |
| `gaussFromRecurrence(alpha: ArrayLike<number>, beta: ArrayLike<number>)` | { nodes: A, weights: A } |
| `stieltjes(nodes: ArrayLike<number>, weights: ArrayLike<number>, count: number)` | { alpha: A, beta: A } |
| `lanczos(nodes: ArrayLike<number>, weights: ArrayLike<number>, count: number)` | { alpha: A, beta: A } |
| `assocLegendreP(l: number, m: number, x: number, options?)` | number |
| `assocLegendrePWithDtheta(l: number, m: number, theta: number, options?)` | { value, dtheta } |
| `assocLegendrePAll(lmax: number, x: number, options?)` | A with `(lmax + 1)(lmax + 2) / 2` values |
| `assocLegendrePOrthonormal`, `...WithDtheta`, `...All` | as for `assocLegendreP` |
| `assocLegendrePSchmidt`, `...WithDtheta`, `...All` | as for `assocLegendreP` |
| `complexSphericalHarmonic(l: number, m: number, theta: number, phi: number, options?)` | { re, im } |
| `realSphericalHarmonic(l: number, m: number, theta: number, phi: number, options?)` | number |
| `zernikeRadial(n: number, m: number, rho: number)` | number |
| `zernikeRadialWithDerivative(n: number, m: number, rho: number)` | { value, derivative } |
| `zernike(n: number, m: number, rho: number, theta: number, options?)` | number |
| `zernikeWithGradient(n: number, m: number, x: number, y: number, options?)` | { value, dx, dy } |
| `zernikeWavefront(coeffs: ArrayLike<number>, rho: number, theta: number, options?)` | number |
| `zernikeWavefrontWithGradient(coeffs: ArrayLike<number>, x: number, y: number, options?)` | { value, dx, dy } |
| `zernikeFit(xs, ys, values: ArrayLike<number>, ncoeffs: number, options?)` | A with `ncoeffs` coefficients |
| `zernikeFitWorkLen(ncoeffs: number)` | number, `(ncoeffs + 1)^2` |
| `zernikeRms(coeffs: ArrayLike<number>, options?)`, `zernikeRmsTotal(...)` | number |
| `zernikeOsaToNm(j: number)`, `zernikeNollToNm(j: number)` | { n, m } |
| `zernikeNmToOsa(n: number, m: number)`, `zernikeNmToNoll(n: number, m: number)` | number |

### Associated Legendre functions and Zernike polynomials

These members work at one point (or on one list of points). The plain call comes
first; the optional last argument `options` is an object.

- `phase` (`"condonShortley"` by default, or `"omitted"`) for the associated Legendre
  functions and the spherical harmonics: whether the factor (-1)^m stays in the function.
- `norm` (`"orthonormal"` by default, or `"unit"`) for the Zernike polynomials, and
  `order` (`"osa"` by default, or `"noll"`) for coefficient lists.

A call with several results returns an object (`{ value, dtheta }`, `{ re, im }`,
`{ value, dx, dy }`, `{ n, m }`); `All` calls and `zernikeFit` return `A`. Angles are in
radians; `x` is `cos(theta)`; Zernike positions are in units of the disc radius.
A wrong input throws `OrthopolyError` with the status of the C library (1 for an invalid
input, 2 for an order that is too large, 3 for lengths that differ, 4 for an empty list);
nothing else crosses the call. Every member has a section with inputs, result, errors
and an example in [`wasm/js/README.md`](../wasm/js/README.md); the gate runs each example
and compares its output. `zernikeFitWorkLen` is there for people who check sizes: the
wrapper makes the working memory of `zernikeFit` itself. The WebAssembly module offers
every function of the two Rust notes; none is left out.

Family objects are `{ name: "legendre" }`, `{ name: "chebyshevT" }`,
`{ name: "chebyshevU" }`, `{ name: "hermiteH" }`, `{ name: "hermiteHe" }`,
`{ name: "laguerre", alpha }`, `{ name: "gegenbauer", lambda }`, or
`{ name: "jacobi", alpha, beta }`. Laguerre and Jacobi parameters must be finite
and greater than -1; Gegenbauer lambda must be finite, greater than -1/2 and
nonzero. `familyCheck` checks parameters; support and symmetry describe the family.

`OrthopolyError extends Error` has `name = "OrthopolyError"`, numeric `status`,
string `code`, `input` and `reason`, and numeric `value` and `limit`.
`input` comes from the ABI error's `name`; `code` is the lowercase status name.
`STATUS` is frozen and maps these names to numbers:

| STATUS name | Value |
|---|---|
| OK | 0 |
| INVALID_INPUT | 1 |
| ORDER_TOO_LARGE | 2 |
| LENGTH_MISMATCH | 3 |
| EMPTY_SLICE | 4 |
| NO_CONVERGENCE | 5 |
| NULL_POINTER | 6 |
| PANIC | 7 |
| UNKNOWN_ERROR | 8 |
| UNKNOWN_FAMILY | 9 |
| UNKNOWN_ROUTINE | 100 |

Orders, indices and counts must be nonnegative u32 integers. The wrapper bounds
array lengths by `maxOrder + 1` before allocation; the core enforces each routine's
order and minimum length. Paired input arrays must have equal lengths.
Evaluation accepts finite x; family parameters follow the rules above. f32 calls
round numeric inputs to f32 and return those results as JavaScript numbers.
The wrapper allocates scratch buffers, copies results, and frees buffers even on
errors. It allocates before creating memory views. Allocation failure throws
`RangeError`; routine status failures throw `OrthopolyError`.

## Use from Node

Run from the repository root, after building and copying the module as the gate does:

```js
import { readFileSync } from 'node:fs';
import { load } from './wasm/js/orthopoly.js';

const o = await load(readFileSync('target/wasm/ricemath_orthopoly_wasm.wasm'));
console.log(o.f64.legendreP(3, 0.5));
```

## Measured inputs (uncertainty)

This section is separate from the plain calls above. You do not need it to use the package.

The nine value functions and the nine `WithDerivative` functions also accept a measured input. A measured input is a record `{ value, stdDev }`. You can mix records and plain numbers in the original argument order. The order `n` stays a plain number. The call returns `value`, `stdDev` and `gradient` (one partial derivative for each input, in argument order). The module exports `rm_orthopoly_wasm_propagate` and `rm_orthopoly_wasm_propagate_f32` for this; they call the C uncertainty functions.

`recurrenceCoefficients` also accepts `{ value, stdDev }` records for the family parameters (`recurrence_coefficients_u` and `recurrence_coefficients_propagate`). It returns `{ alpha, beta }` with a value, a `stdDev` and a two-slot `gradient` for each.

Side by side, with the same name:

```js
const plain = o.f64.legendreP(3, 0.3);                             // number
const measured = o.f64.legendreP(3, { value: 0.3, stdDev: 0.01 }); // { value, stdDev, gradient, warnings }
// measured.value is bit for bit equal to plain.
```

- A plain call is unchanged: the signatures, the types, the errors and the result bits are the same. The wrapper looks for records only when an argument is not a number.
- The inputs are independent. The call assumes that the errors of the inputs have no correlation.
- A `stdDev` of zero is exact. A call with only exact inputs returns `stdDev` 0.
- For correlated inputs, use the gradient with your own covariance matrix C: the variance of the result is gᵀ C g, where g is `gradient`.
- A `WithDerivative` call returns an array of two results (the value and the derivative). Its `unavailable` field lists each output that is `null`, with the reason. The other output is kept. A call with no output left throws.
- If the interval of two standard deviations leaves the valid range of an input, or is near a corner of the function, the result is complete and `warnings` has an entry with the kind `near_limit` and the name of the input. The wrapper also calls `console.warn`.
- A negative, infinite or NaN `stdDev` throws `OrthopolyError` with `input` equal to `std_dev`. An object that has a `gradient` field (a result of another uncertainty library) throws, because its correlations would be lost. An invalid nominal value throws the plain error.
- `wasm/tests/measured.mjs` checks these rules against `tests/data/uncertain_reference.tsv`.

## Rules

One instance is for one thread; serialize all calls and buffer access. Each result
array is a new typed array that the caller owns, independent of later calls.
A Rust panic is a `WebAssembly.RuntimeError` (a trap), rather than a recoverable
status. A browser example page is not made yet.

## npm package

`wasm/js/package.json` describes the npm package `@ricemath/orthopoly`
(`npm install @ricemath/orthopoly`); its version equals the root `Cargo.toml`
version. `bash wasm/build-npm.sh` builds the module and copies it as
`wasm/js/orthopoly.wasm`, with `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`;
these copies are git-ignored. `node --test wasm/tests/package.mjs` packs the
package, installs the tarball offline into a temporary folder, calls `load()` with
no argument and checks the tarball file list. `.github/workflows/npm.yml`
publishes on a tag `npm-v*` with npm trusted publishing (OIDC), without a token
secret.

## Tests

The gate has three WebAssembly steps; each skips explicitly when Node or the Rust
WebAssembly target is absent. The gate installs neither prerequisite.

- `WebAssembly: module builds; wrapper smoke test and types check under Node`
  builds and copies the module. `wasm/tests/smoke.mjs` checks both precisions,
  errors, all methods, no imports, array ownership and stable memory after warmup.
  `wasm/tests/check-types.mjs` compares wrapper exports and all 73 members with
  the declarations, and checks the package metadata; it is not a TypeScript compiler.
- `WebAssembly: fixture replay under Node, same bits as the Rust core (f64 and f32)`
  runs `wasm/tests/replay.mjs` on the Rust core transcript. It checks statuses and
  exact result bits, every wrapper member, and the transcript's final call count.
  It also compares the associated Legendre and Zernike members with the reference
  files of `tests/fixtures/` within the tolerance of the Rust tests, and checks
  that bad input gives the C library status.
- `WebAssembly: example of docs/wasm.md, output as in the document` runs
  `wasm/js/example.mjs` and compares stdout with the marked block below.
  An empty block or any output difference fails the gate.

## Proof of equal bits

The gate generates a transcript with the Rust core `fixture_results` example and a
second one for the associated Legendre and Zernike functions with the `special_results`
example, then replays the identical inputs through the wrapper under Node. Floating values
are encoded as hexadecimal bits; f32 results are encoded as f32, and NaNs are
canonicalized to `nan`. Successful outputs must match exactly, including signed
zero; failing calls must match status. This is equality with the core on replayed
inputs, separate from the oracle accuracy checks. Missing END, an incorrect total,
or an uncalled wrapper member fails replay. The observed counts are:

```text
wasm replay: 22487 f64 calls and 22295 f32 calls with equal bits; 11033 reference values within tolerance
```

## Example

[`wasm/js/example.mjs`](../wasm/js/example.mjs) evaluates polynomials, constructs
Gauss rules, sums `w_i x_i^4` for the integral of `x^4 exp(-x^2)` over the real
line, reads recurrence coefficients and catches a structured parameter error.
Run the example with the module copied by the gate:

```sh
node wasm/js/example.mjs target/wasm/ricemath_orthopoly_wasm.wasm
```

<!-- expected output of wasm/js/example.mjs -->
```text
P_3(0.5) = -0.437500000000000
Jacobi f32: value = -0.193288, derivative = -2.22106
Legendre: node = -0.774596669241483, weight = 0.555555555555555
Legendre: node = 0.00000000000000, weight = 0.888888888888889
Legendre: node = 0.774596669241483, weight = 0.555555555555555
Integral x^4 exp(-x^2) = 1.32934038817914
Laguerre: alpha_2 = 5.50000000000000, beta_2 = 5.00000000000000
Gegenbauer: status = 1, code = invalid_input, input = lambda, reason = must be finite, greater than -1/2 and not 0
```
