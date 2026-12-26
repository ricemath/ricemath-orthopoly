# Python

## Install

```sh
pip install pyrmathorthopoly
```

```python
import pyrmathorthopoly as op
```

You need Python 3.11 or newer.
The wheel is an abi3 wheel (`cp311-abi3-<platform>`).
`.github/workflows/wheels.yml` builds wheels for these platforms:

- Linux x86_64 (manylinux and musllinux).
- Linux aarch64 (manylinux).
- macOS x86_64 and arm64.
- Windows x64.

A wheel has no runtime dependency.

To build from source, install cargo and maturin.
Then run these commands from the repository root:

```sh
maturin build --release -m python/pyo3/Cargo.toml -o target/wheels
pip install target/wheels/pyrmathorthopoly-*.whl
```

The wheel uses the compiled pyo3 module `pyrmathorthopoly._native_pyo3`.
This module calls the Rust core directly, and `pyrmathorthopoly.BACKEND` is `"pyo3"`.
The package also has a ctypes layer (`pyrmathorthopoly._ctypes_api`) for a C library that you build.
When the compiled module is absent, for example in a source checkout, the import uses this layer.
Then `BACKEND` is `"ctypes"`.
Both layers have the same scalar names, parameters and error classes.
The ctypes loader uses `RICEMATH_ORTHOPOLY_LIB` when you set it, and then tries only that path.
If you do not set it, the loader looks for a library in the package, then in `target/release/`.

## Status

Parts 1 to 4 are done: evaluation, remaining routines, fixture replay, threads,
and the checked example. `pyrmathorthopoly` is in [`python/`](../python/).
The separate pyo3 package is complete, including scalar and batch
fixture replay, wheel checks, and an overhead benchmark.

## Why ctypes

There are two packages. This pure-Python package uses
only the standard library and needs no Python extension compiler or new crate.
It loads the separately built C shared library; the Rust core performs the math.

## Setup

Build the C library from the repository root with a Rust toolchain:

```sh
cargo build --release -p ricemath-orthopoly-capi
PYTHONPATH=python python3 python/examples/example.py
```

Use Python 3.10 or later and `PYTHONPATH=python` to import from this checkout.
The default library in `target/release/` is `libricemath_orthopoly_capi.so` (Linux),
`libricemath_orthopoly_capi.dylib` (macOS), or `ricemath_orthopoly_capi.dll` (Windows).
For a compatible prebuilt library, set `RICEMATH_ORTHOPOLY_LIB` before importing:

```sh
PYTHONPATH=python RICEMATH_ORTHOPOLY_LIB=/path/to/libricemath_orthopoly_capi.so python3 python/examples/example.py
```

The override selects the library; Python must still be able to find the package.
A failed load raises `LibraryNotFoundError` with the attempted paths.

## API

Import with `import pyrmathorthopoly as op`. The tables cover `__all__`.
Numerical functions and family helpers have `_f32` twins; unsuffixed calls use
f64. Both return Python floats, with `_f32` inputs and results rounded to f32.
See [the C API](c-api.md) for domains and weights and
[`__init__.pyi`](../python/pyrmathorthopoly/__init__.pyi) for Python signatures.
The C column omits the `rm_orthopoly_` prefix.
Evaluation takes `(n, [family parameters,] x)` and returns a float;
`_with_derivative` takes the same arguments and returns `(value, derivative)`.
`_all` takes `([family parameters,] x, length)` and returns orders 0 through
`length - 1`. Parameter order is `alpha` for generalized Laguerre, `lam` for
Gegenbauer, and `alpha, beta` for Jacobi.

| Python f64 function | Python f32 twin | C suffix |
|---|---|---|
| `legendre_p` | `legendre_p_f32` | `legendre_p` / `legendre_p_f32` |
| `legendre_p_with_derivative` | `legendre_p_with_derivative_f32` | `legendre_p_with_derivative` / `legendre_p_with_derivative_f32` |
| `legendre_p_all` | `legendre_p_all_f32` | `legendre_p_all` / `legendre_p_all_f32` |
| `chebyshev_t` | `chebyshev_t_f32` | `chebyshev_t` / `chebyshev_t_f32` |
| `chebyshev_t_with_derivative` | `chebyshev_t_with_derivative_f32` | `chebyshev_t_with_derivative` / `chebyshev_t_with_derivative_f32` |
| `chebyshev_t_all` | `chebyshev_t_all_f32` | `chebyshev_t_all` / `chebyshev_t_all_f32` |
| `chebyshev_u` | `chebyshev_u_f32` | `chebyshev_u` / `chebyshev_u_f32` |
| `chebyshev_u_with_derivative` | `chebyshev_u_with_derivative_f32` | `chebyshev_u_with_derivative` / `chebyshev_u_with_derivative_f32` |
| `chebyshev_u_all` | `chebyshev_u_all_f32` | `chebyshev_u_all` / `chebyshev_u_all_f32` |
| `hermite_h` | `hermite_h_f32` | `hermite_h` / `hermite_h_f32` |
| `hermite_h_with_derivative` | `hermite_h_with_derivative_f32` | `hermite_h_with_derivative` / `hermite_h_with_derivative_f32` |
| `hermite_h_all` | `hermite_h_all_f32` | `hermite_h_all` / `hermite_h_all_f32` |
| `hermite_he` | `hermite_he_f32` | `hermite_he` / `hermite_he_f32` |
| `hermite_he_with_derivative` | `hermite_he_with_derivative_f32` | `hermite_he_with_derivative` / `hermite_he_with_derivative_f32` |
| `hermite_he_all` | `hermite_he_all_f32` | `hermite_he_all` / `hermite_he_all_f32` |
| `laguerre_l` | `laguerre_l_f32` | `laguerre_l` / `laguerre_l_f32` |
| `laguerre_l_with_derivative` | `laguerre_l_with_derivative_f32` | `laguerre_l_with_derivative` / `laguerre_l_with_derivative_f32` |
| `laguerre_l_all` | `laguerre_l_all_f32` | `laguerre_l_all` / `laguerre_l_all_f32` |
| `gen_laguerre_l` | `gen_laguerre_l_f32` | `gen_laguerre_l` / `gen_laguerre_l_f32` |
| `gen_laguerre_l_with_derivative` | `gen_laguerre_l_with_derivative_f32` | `gen_laguerre_l_with_derivative` / `gen_laguerre_l_with_derivative_f32` |
| `gen_laguerre_l_all` | `gen_laguerre_l_all_f32` | `gen_laguerre_l_all` / `gen_laguerre_l_all_f32` |
| `gegenbauer_c` | `gegenbauer_c_f32` | `gegenbauer_c` / `gegenbauer_c_f32` |
| `gegenbauer_c_with_derivative` | `gegenbauer_c_with_derivative_f32` | `gegenbauer_c_with_derivative` / `gegenbauer_c_with_derivative_f32` |
| `gegenbauer_c_all` | `gegenbauer_c_all_f32` | `gegenbauer_c_all` / `gegenbauer_c_all_f32` |
| `jacobi_p` | `jacobi_p_f32` | `jacobi_p` / `jacobi_p_f32` |
| `jacobi_p_with_derivative` | `jacobi_p_with_derivative_f32` | `jacobi_p_with_derivative` / `jacobi_p_with_derivative_f32` |
| `jacobi_p_all` | `jacobi_p_all_f32` | `jacobi_p_all` / `jacobi_p_all_f32` |
| `family_check` | `family_check_f32` | `family_check` / `family_check_f32` |
| `family_support` | `family_support_f32` | `family_support` / `family_support_f32` |
| `family_is_symmetric` | `family_is_symmetric_f32` | `family_is_symmetric` / `family_is_symmetric_f32` |
| `recurrence_coefficients` | `recurrence_coefficients_f32` | `recurrence_coefficients` / `recurrence_coefficients_f32` |
| `recurrence_table` | `recurrence_table_f32` | `recurrence_table` / `recurrence_table_f32` |
| `recurrence_coefficients_u` | `recurrence_coefficients_u_f32` | `recurrence_coefficients_u` / `recurrence_coefficients_u_f32` |
| `recurrence_coefficients_propagate` | `recurrence_coefficients_propagate_f32` | `recurrence_coefficients_propagate` / `recurrence_coefficients_propagate_f32` |
| `chebyshev_series` | `chebyshev_series_f32` | `chebyshev_series` / `chebyshev_series_f32` |
| `legendre_series` | `legendre_series_f32` | `legendre_series` / `legendre_series_f32` |
| `gauss_legendre` | `gauss_legendre_f32` | `gauss_legendre` / `gauss_legendre_f32` |
| `gauss_chebyshev_t` | `gauss_chebyshev_t_f32` | `gauss_chebyshev_t` / `gauss_chebyshev_t_f32` |
| `gauss_chebyshev_u` | `gauss_chebyshev_u_f32` | `gauss_chebyshev_u` / `gauss_chebyshev_u_f32` |
| `gauss_lobatto_legendre` | `gauss_lobatto_legendre_f32` | `gauss_lobatto_legendre` / `gauss_lobatto_legendre_f32` |
| `gauss_radau_legendre` | `gauss_radau_legendre_f32` | `gauss_radau_legendre` / `gauss_radau_legendre_f32` |
| `gauss_hermite` | `gauss_hermite_f32` | `gauss_hermite` / `gauss_hermite_f32` |
| `gauss_hermite_e` | `gauss_hermite_e_f32` | `gauss_hermite_e` / `gauss_hermite_e_f32` |
| `gauss_laguerre` | `gauss_laguerre_f32` | `gauss_laguerre` / `gauss_laguerre_f32` |
| `gauss_gen_laguerre` | `gauss_gen_laguerre_f32` | `gauss_gen_laguerre` / `gauss_gen_laguerre_f32` |
| `gauss_gegenbauer` | `gauss_gegenbauer_f32` | `gauss_gegenbauer` / `gauss_gegenbauer_f32` |
| `gauss_jacobi` | `gauss_jacobi_f32` | `gauss_jacobi` / `gauss_jacobi_f32` |
| `gauss_from_recurrence` | `gauss_from_recurrence_f32` | `gauss_from_recurrence` / `gauss_from_recurrence_f32` |
| `stieltjes` | `stieltjes_f32` | `stieltjes` / `stieltjes_f32` |
| `lanczos` | `lanczos_f32` | `lanczos` / `lanczos_f32` |
| `assoc_legendre_p` | `assoc_legendre_p_f32` | `assoc_legendre_p` / `assoc_legendre_p_f32` |
| `assoc_legendre_p_with_dtheta` | `assoc_legendre_p_with_dtheta_f32` | `assoc_legendre_p_with_dtheta` / `assoc_legendre_p_with_dtheta_f32` |
| `assoc_legendre_p_orthonormal` | `assoc_legendre_p_orthonormal_f32` | `assoc_legendre_p_orthonormal` / `assoc_legendre_p_orthonormal_f32` |
| `assoc_legendre_p_orthonormal_with_dtheta` | `assoc_legendre_p_orthonormal_with_dtheta_f32` | `assoc_legendre_p_orthonormal_with_dtheta` / `assoc_legendre_p_orthonormal_with_dtheta_f32` |
| `assoc_legendre_p_schmidt` | `assoc_legendre_p_schmidt_f32` | `assoc_legendre_p_schmidt` / `assoc_legendre_p_schmidt_f32` |
| `assoc_legendre_p_schmidt_with_dtheta` | `assoc_legendre_p_schmidt_with_dtheta_f32` | `assoc_legendre_p_schmidt_with_dtheta` / `assoc_legendre_p_schmidt_with_dtheta_f32` |
| `complex_spherical_harmonic` | `complex_spherical_harmonic_f32` | `complex_spherical_harmonic` / `complex_spherical_harmonic_f32` |
| `real_spherical_harmonic` | `real_spherical_harmonic_f32` | `real_spherical_harmonic` / `real_spherical_harmonic_f32` |
| `zernike_radial` | `zernike_radial_f32` | `zernike_radial` / `zernike_radial_f32` |
| `zernike_radial_with_derivative` | `zernike_radial_with_derivative_f32` | `zernike_radial_with_derivative` / `zernike_radial_with_derivative_f32` |
| `zernike` | `zernike_f32` | `zernike` / `zernike_f32` |
| `zernike_with_gradient` | `zernike_with_gradient_f32` | `zernike_with_gradient` / `zernike_with_gradient_f32` |
| `zernike_wavefront` | `zernike_wavefront_f32` | `zernike_wavefront` / `zernike_wavefront_f32` |
| `zernike_wavefront_with_gradient` | `zernike_wavefront_with_gradient_f32` | `zernike_wavefront_with_gradient` / `zernike_wavefront_with_gradient_f32` |
| `zernike_rms` | `zernike_rms_f32` | `zernike_rms` / `zernike_rms_f32` |
| `zernike_rms_total` | `zernike_rms_total_f32` | `zernike_rms_total` / `zernike_rms_total_f32` |
| `assoc_legendre_p_all` | `assoc_legendre_p_all_f32` | `assoc_legendre_p_all` / `assoc_legendre_p_all_f32` |
| `assoc_legendre_p_orthonormal_all` | `assoc_legendre_p_orthonormal_all_f32` | `assoc_legendre_p_orthonormal_all` / `assoc_legendre_p_orthonormal_all_f32` |
| `assoc_legendre_p_schmidt_all` | `assoc_legendre_p_schmidt_all_f32` | `assoc_legendre_p_schmidt_all` / `assoc_legendre_p_schmidt_all_f32` |
| `zernike_fit` | `zernike_fit_f32` | `zernike_fit` / `zernike_fit_f32` |
| `zernike_osa_to_nm` | none | `zernike_osa_to_nm` |
| `zernike_noll_to_nm` | none | `zernike_noll_to_nm` |
| `zernike_nm_to_osa` | none | `zernike_nm_to_osa` |
| `zernike_nm_to_noll` | none | `zernike_nm_to_noll` |
| `zernike_fit_work_len` | none | `zernike_fit_work_len` |

The enums `Phase`, `Norm` and `Order` give the options of the Legendre and Zernike functions: `Phase.CONDON_SHORTLEY` or `Phase.OMITTED`, `Norm.UNIT` or `Norm.ORTHONORMAL`, `Order.OSA` or `Order.NOLL`. The ctypes layer has these functions. The compiled pyo3 module does not have them yet.

The remaining call signatures and results (the same for their f32 twins) are:

| Functions | Python arguments | Result |
|---|---|---|
| `family_check` | `family, a=0.0, b=0.0` | `None` after parameter validation |
| `family_support` | `family, a=0.0, b=0.0` | `(low, high)`, without validating parameters |
| `family_is_symmetric` | `family, a=0.0, b=0.0` | `bool` |
| `recurrence_coefficients` | `family, k, a=0.0, b=0.0` | `(alpha_k, beta_k)`; beta_0 is weight integral |
| `recurrence_table` | `family, length, a=0.0, b=0.0` | `(alpha, beta)` lists for indices below length |
| `chebyshev_series`, `legendre_series` | `coeffs, x` | Float sum; coefficient 0 is not halved |
| `gauss_legendre`, `gauss_chebyshev_t`, `gauss_chebyshev_u`, `gauss_lobatto_legendre`, `gauss_radau_legendre`, `gauss_hermite`, `gauss_hermite_e`, `gauss_laguerre` | `n` | `(nodes, weights)` lists |
| `gauss_gen_laguerre` | `alpha, n` | `(nodes, weights)` lists |
| `gauss_gegenbauer` | `lam, n` | `(nodes, weights)` lists |
| `gauss_jacobi` | `alpha, beta, n` | `(nodes, weights)` lists |
| `gauss_from_recurrence` | `alpha, beta` | `(nodes, weights)` lists; n is input length |
| `stieltjes`, `lanczos` | `nodes, weights, m` | `(alpha, beta)` lists of length m |

Metadata and types have no f32 twins:

| Export | C counterpart | Meaning |
|---|---|---|
| `__version__` | `rm_orthopoly_version` | Core version string |
| `max_order` | `rm_orthopoly_max_order` | Function returning the largest supported order |
| `Family` | `RM_ORTHOPOLY_FAMILY_*` | Integer enum; codes below |
| `LibraryNotFoundError` | None | `OSError` subclass for library loading |
| `OrthopolyError` | `rm_orthopoly_error` | Base exception for native errors |
| `InvalidInputError` | `INVALID_INPUT` | Status 1 |
| `OrderTooLargeError` | `ORDER_TOO_LARGE` | Status 2 |
| `LengthMismatchError` | `LENGTH_MISMATCH` | Status 3 |
| `EmptySliceError` | `EMPTY_SLICE` | Status 4 |
| `NoConvergenceError` | `NO_CONVERGENCE` | Status 5 |
| `UnknownFamilyError` | `UNKNOWN_FAMILY` | Status 9 |
| `BadStdDevError` | `BAD_STD_DEV` | Status 10; `name` is `std_dev` |
| `BadCorrelationError` | `BAD_CORRELATION` | Status 11 |
| `UnavailableError` | `UNAVAILABLE` | Status 12; `name` is the unavailable output |
| `NearLimitWarning` | `NOTE_NEAR_LIMIT` | `UserWarning` that names the input |
| `UncertainResult` | None | Result of a measured `_with_derivative` call |
| `RecurrencePropagated` | None | Result item of `recurrence_coefficients_propagate`: `value`, `std_dev`, `gradient`, `note` |

`Family` or an integer code is accepted by the family helpers and recurrences:

| Code | Family member | a | b |
|---|---|---|---|
| 0 | `Family.LEGENDRE` | ignored | ignored |
| 1 | `Family.CHEBYSHEV_T` | ignored | ignored |
| 2 | `Family.CHEBYSHEV_U` | ignored | ignored |
| 3 | `Family.HERMITE_H` | ignored | ignored |
| 4 | `Family.HERMITE_HE` | ignored | ignored |
| 5 | `Family.LAGUERRE` | alpha | ignored |
| 6 | `Family.GEGENBAUER` | lambda | ignored |
| 7 | `Family.JACOBI` | alpha | beta |

Status 0 returns normally. Statuses 1 to 5 and 9 raise the classes above;
6 (null pointer), 7 (panic), 8 (unknown error), and any other nonzero status
raise `OrthopolyError`. Native errors expose `status` (integer), `status_name`,
`name` and `reason` (decoded strings), `value` and `limit` (integers),
`found` and `expected` (aliases of value and limit), and `family` (the supplied
family code for family calls, otherwise 0). Unused native detail fields are zero
or empty. For status 9 the package supplies `name = "family"` and the code in
`value` modulo 2^64. Status 2 uses value/limit for the order and maximum;
status 3 uses found/expected for lengths. Status 1 has name/reason,
status 4 has name, and status 5 has reason.
Counts outside nonnegative integers representable by `size_t` raise `ValueError`
before C is called. Python argument errors can also raise `TypeError`.

## Arrays

Pass lists (or numeric sequences) in; receive new lists out. Array lengths count
elements, as in C. `length` is the number of outputs, so evaluation `_all(x, 61)`
returns orders 0 through 60. Rule `n` is the number of nodes and weights.
`gauss_from_recurrence` takes equal-length alpha and beta lists; their length is n.
Discrete routines take equal-length nodes and weights, with `1 <= m <= n`.
The package creates all outputs, C input copies and work arrays, including work
of length n for Golub-Welsch rules and 2*n for discrete routines. It does not
mutate the supplied lists. Invalid calls raise exceptions before returning outputs.
Gauss nodes are increasing. The core uses no allocation; Python and ctypes do.

## Threads

The [C API](c-api.md#arrays-outputs-and-threads) has no global state: calls on
separate data may run at the same time. Each Python call owns its arrays and error
detail. `ctypes.CDLL` releases the Python lock during each C call.
[`test_threads.py`](../python/tests/test_threads.py) uses eight workers and four
repetitions, comparing bytes against serial results in both precisions. It covers
nine evaluation families, orders 0 through 60 at 50 points in [-1, 1], both
Gauss-Legendre and Gauss-Jacobi (0.5, -0.5) for n = 1 through 40, and Stieltjes
on those rules. A NaN point raises `InvalidInputError` only in its own call.

## Equal bits

[`test_replay.py`](../python/tests/test_replay.py) replays every fixture call from
[`wasm/examples/fixture_results.rs`](../wasm/examples/fixture_results.rs) through
the Python package in f64 and f32. It compares every result bit and error status
with the Rust-core transcript, including structured error details. This proves
agreement on those calls; it does not extend numerical accuracy beyond the core's
[fixture validation](validation-report.json). The gate generates the transcript
and runs the replay, thread tests and example test without changing fixtures.

## pyo3 package

The separate package in [`python/pyo3/`](../python/pyo3/) provides the compiled
module `pyrmathorthopoly._native_pyo3` of the `pyrmathorthopoly` wheel. It has its own `Cargo.lock` and is not in the
workspace. Build from the repository root:

```sh
maturin build --offline --release -m python/pyo3/Cargo.toml
```

The result is an abi3 wheel for Python 3.11 and newer. Install the wheel in your
Python environment, then `import pyrmathorthopoly as op`. The scalar API
has the same names, parameters, f32 twins, and native exception classes as the
ctypes package. It calls the Rust core directly and needs no separate C library.

Batch calls fill a caller-owned output buffer:

| Function | Parameters |
|---|---|
| `eval_batch`, `eval_batch_f32` | `family, n, xs, out, a=0.0, b=0.0` |
| `chebyshev_series_batch`, `chebyshev_series_batch_f32` | `coeffs, xs, out` |
| `legendre_series_batch`, `legendre_series_batch_f32` | `coeffs, xs, out` |

Buffers use the Python buffer protocol: native format `d` for f64 calls and `f`
for f32 calls. Use contiguous, aligned, one-dimensional buffers, such as
`array.array("d", ...)`, `array.array("f", ...)`, or memoryviews. Output must be
writable. NumPy arrays work through this protocol; NumPy is not needed.
`xs` and `out` must have equal lengths, or `BatchLengthError` is raised with
`xs` and `out` length attributes. Native errors expose `lane`: the failing point's
zero-based index, or `None` for a shared input error. Validation finishes before
output is changed. `batch_kernel()` names the selected kernel.

[`test_replay.py`](../python/pyo3/tests/test_replay.py) replays all 29,256 fixture
CALL lines through the scalar package in f64 and f32, comparing statuses and
every successful result bit with the direct Rust transcript. It also groups
successful value calls by family, order, parameters and precision, and series
calls by coefficients and precision, then checks every batch lane against those
same bits. Both replays require `RICEMATH_ORTHOPOLY_TRANSCRIPT` to name the
transcript produced by the gate.

Run [`overhead.py`](../python/pyo3/bench/overhead.py) with both packages available
and the C library built. It reports the median of five repeats; `--quick` uses
fewer calls. A measured run without `--quick` gave:

| function | ctypes ns/call | pyo3 ns/call | ratio |
|---|---:|---:|---:|
| legendre_p(50, 0.3) | 6282.75 | 251.62 | 24.97 |
| jacobi_p(50, 0.5, -0.5, 0.3) | 7767.68 | 423.35 | 18.35 |
| gauss_legendre(20,) | 22908.33 | 9248.51 | 2.48 |
| eval_batch (loop / batch, ns/point) | 323.23 | 80.15 | 4.03 |

Machine: x86_64, Python 3.12.3, batch_kernel()=x86-64-v3 avx2

The batch row compares a PyO3 Python loop (left) with one `eval_batch` call (right)
over 10,000 points, per point, using `Family.LEGENDRE` and n = 50. Ratios are left
divided by right. The numbers vary per machine and the gate does not compare them.

## Example

[`python/examples/example.py`](../python/examples/example.py) makes the same calls
as [the C example](../capi/examples/example.c): Legendre and f32 Jacobi evaluation,
a three-node Gauss-Legendre rule, the integral of `x^4 exp(-x^2)` over the real
line using five Gauss-Hermite nodes, Laguerre recurrence coefficients and an
invalid Gegenbauer parameter. Run it with the Setup command above.
[`test_example.py`](../python/tests/test_example.py) runs it in a subprocess and
compares the entire output with this block and the C document's output.

<!-- expected output of python/examples/example.py -->
```text
P_3(0.5) = -0.4375
Jacobi f32: value = -0.193288, derivative = -2.22106
Legendre: node = -0.774596669241483, weight = 0.555555555555555
Legendre: node = 0, weight = 0.888888888888889
Legendre: node = 0.774596669241483, weight = 0.555555555555555
Integral x^4 exp(-x^2) = 1.32934038817914
Laguerre: alpha_2 = 5.5, beta_2 = 5
Gegenbauer: status = 1 (invalid_input), name = lambda, reason = must be finite, greater than -1/2 and not 0
```

## Measured inputs

A scalar argument may be an object with numeric `nominal` and `std_dev` attributes, mixed with plain numbers.
`recurrence_coefficients_u` and `recurrence_coefficients_propagate` take the two family parameters `a` and `b` as measured objects and return `(alpha_k, beta_k)`; the second form also gives the gradient.

Only the in-scope functions (see `docs/uncertainty-scope.md`) accept it, not `_all`: a measured element in a
batch call raises `TypeError`. Plain numbers take the unchanged path first. The binding calls the C
`_propagate` function and returns `value + sum(g[i] * (x[i] - x[i].nominal))` built with the caller's
operators, so correlations survive across calls. An object may offer `covariance(other)`; the binding then
passes the correlation matrix to C, else it passes the identity. A bad `std_dev` raises `BadStdDevError`;
a bad correlation raises `BadCorrelationError`. An interval that reaches a limit or a corner emits
`NearLimitWarning`. For `_with_derivative` the result is an `UncertainResult` with `value`, `derivative`
and `unavailable`; an unavailable field is `None` with its reason in `unavailable`. A sole or last
unavailable output raises `UnavailableError` naming it. The compiled pyo3 module does not have this path yet.
