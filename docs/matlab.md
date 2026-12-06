# MATLAB and Octave

The package `ricemath.orthopoly` calls the C library ([docs/c-api.md](c-api.md)) through one MEX gateway.
`matlab/generated/+ricemath/+orthopoly/` holds one wrapper per C export. `tools/matlab/gen_mex.py` writes
these files from the C header; do not edit them by hand.

## Status

Not published. There is no File Exchange upload and no package registry entry. You build the MEX file and the
package yourself.

## Build with Octave

From the repository root:

```sh
cargo build --release --manifest-path capi/Cargo.toml
mkdir -p target/matlab
mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c \
    target/release/libricemath_orthopoly_capi.a -ldl -lpthread -lm \
    -o target/matlab/ricemath_orthopoly_mex.mex
```

Use the functions from the tree:

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

Or build and install the Octave package:

```octave
addpath('matlab/pkg');
tarball = build_pkg('target/matlab/pkg', 'target/matlab/ricemath_orthopoly_mex.mex');
pkg install(tarball)
pkg load ricemath-orthopoly
```

`build_pkg` writes only below its first argument. The tarball is `ricemath-orthopoly-<version>.tar.gz`; the
version is the one of `Cargo.toml`.

## Build with MATLAB

```matlab
mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c ...
    target/release/libricemath_orthopoly_capi.a -output ricemath_orthopoly_mex
```

The gate does not run this step: it needs a MATLAB licence. Running `checkcode` is an owner step (D54).

## API

All functions are in the package `ricemath.orthopoly`. The C export of a row is `rm_orthopoly_<name>`; the
single-precision export has the suffix `_f32`. A function with all inputs of class `double` (or any real
class other than `single`) uses the double export. If one input is `single`, the call uses the `_f32` export
and the result is `single`.

Rules for the arguments:

- Scalar orders and sizes (`n`, `len`, `k`, `m`) are real non-negative integers.
- For the evaluation functions, `n` and `x` broadcast like MATLAB arrays: `legendre_p([1; 2], [0, 0.5, 1])`
  is a 2-by-3 matrix.
- Vector inputs (`coeffs`, `alpha`, `beta`, `nodes`, `weights`) are real vectors; the slice length is the
  vector length.
- A function with one result field returns a number or an array. A function with several fields returns a
  `struct` with the fields named in the table.

| Function | C export | MATLAB call | Arguments | Result fields |
|---|---|---|---|---|
| `version` | `rm_orthopoly_version` | `version()` | none | library version |
| `max_order` | `rm_orthopoly_max_order` | `max_order()` | none | largest order |
| `status_name` | `rm_orthopoly_status_name` | `status_name(status)` | status code | name text |
| `legendre_p` | `rm_orthopoly_legendre_p` | `legendre_p(n, x)` | n, x | value |
| `legendre_p_with_derivative` | `rm_orthopoly_legendre_p_with_derivative` | `legendre_p_with_derivative(n, x)` | n, x | value, derivative |
| `legendre_p_all` | `rm_orthopoly_legendre_p_all` | `legendre_p_all(x, len)` | x, len | out |
| `chebyshev_t` | `rm_orthopoly_chebyshev_t` | `chebyshev_t(n, x)` | n, x | value |
| `chebyshev_t_with_derivative` | `rm_orthopoly_chebyshev_t_with_derivative` | `chebyshev_t_with_derivative(n, x)` | n, x | value, derivative |
| `chebyshev_t_all` | `rm_orthopoly_chebyshev_t_all` | `chebyshev_t_all(x, len)` | x, len | out |
| `chebyshev_u` | `rm_orthopoly_chebyshev_u` | `chebyshev_u(n, x)` | n, x | value |
| `chebyshev_u_with_derivative` | `rm_orthopoly_chebyshev_u_with_derivative` | `chebyshev_u_with_derivative(n, x)` | n, x | value, derivative |
| `chebyshev_u_all` | `rm_orthopoly_chebyshev_u_all` | `chebyshev_u_all(x, len)` | x, len | out |
| `hermite_h` | `rm_orthopoly_hermite_h` | `hermite_h(n, x)` | n, x | value |
| `hermite_h_with_derivative` | `rm_orthopoly_hermite_h_with_derivative` | `hermite_h_with_derivative(n, x)` | n, x | value, derivative |
| `hermite_h_all` | `rm_orthopoly_hermite_h_all` | `hermite_h_all(x, len)` | x, len | out |
| `hermite_he` | `rm_orthopoly_hermite_he` | `hermite_he(n, x)` | n, x | value |
| `hermite_he_with_derivative` | `rm_orthopoly_hermite_he_with_derivative` | `hermite_he_with_derivative(n, x)` | n, x | value, derivative |
| `hermite_he_all` | `rm_orthopoly_hermite_he_all` | `hermite_he_all(x, len)` | x, len | out |
| `laguerre_l` | `rm_orthopoly_laguerre_l` | `laguerre_l(n, x)` | n, x | value |
| `laguerre_l_with_derivative` | `rm_orthopoly_laguerre_l_with_derivative` | `laguerre_l_with_derivative(n, x)` | n, x | value, derivative |
| `laguerre_l_all` | `rm_orthopoly_laguerre_l_all` | `laguerre_l_all(x, len)` | x, len | out |
| `gen_laguerre_l` | `rm_orthopoly_gen_laguerre_l` | `gen_laguerre_l(n, alpha, x)` | n, alpha, x | value |
| `gen_laguerre_l_with_derivative` | `rm_orthopoly_gen_laguerre_l_with_derivative` | `gen_laguerre_l_with_derivative(n, alpha, x)` | n, alpha, x | value, derivative |
| `gen_laguerre_l_all` | `rm_orthopoly_gen_laguerre_l_all` | `gen_laguerre_l_all(alpha, x, len)` | alpha, x, len | out |
| `gegenbauer_c` | `rm_orthopoly_gegenbauer_c` | `gegenbauer_c(n, lambda, x)` | n, lambda, x | value |
| `gegenbauer_c_with_derivative` | `rm_orthopoly_gegenbauer_c_with_derivative` | `gegenbauer_c_with_derivative(n, lambda, x)` | n, lambda, x | value, derivative |
| `gegenbauer_c_all` | `rm_orthopoly_gegenbauer_c_all` | `gegenbauer_c_all(lambda, x, len)` | lambda, x, len | out |
| `jacobi_p` | `rm_orthopoly_jacobi_p` | `jacobi_p(n, alpha, beta, x)` | n, alpha, beta, x | value |
| `jacobi_p_with_derivative` | `rm_orthopoly_jacobi_p_with_derivative` | `jacobi_p_with_derivative(n, alpha, beta, x)` | n, alpha, beta, x | value, derivative |
| `jacobi_p_all` | `rm_orthopoly_jacobi_p_all` | `jacobi_p_all(alpha, beta, x, len)` | alpha, beta, x, len | out |
| `family_check` | `rm_orthopoly_family_check` | `family_check(family, a, b)` | family, a, b | status |
| `family_support` | `rm_orthopoly_family_support` | `family_support(family, a, b)` | family, a, b | lo, hi |
| `family_is_symmetric` | `rm_orthopoly_family_is_symmetric` | `family_is_symmetric(family, a, b)` | family, a, b | out |
| `recurrence_coefficients` | `rm_orthopoly_recurrence_coefficients` | `recurrence_coefficients(family, a, b, k)` | family, a, b, k | alpha, beta |
| `recurrence_table` | `rm_orthopoly_recurrence_table` | `recurrence_table(family, a, b, len)` | family, a, b, len | alpha, beta |
| `chebyshev_series` | `rm_orthopoly_chebyshev_series` | `chebyshev_series(coeffs, x)` | coeffs, x | out |
| `legendre_series` | `rm_orthopoly_legendre_series` | `legendre_series(coeffs, x)` | coeffs, x | out |
| `gauss_legendre` | `rm_orthopoly_gauss_legendre` | `gauss_legendre(n)` | n | nodes, weights |
| `gauss_chebyshev_t` | `rm_orthopoly_gauss_chebyshev_t` | `gauss_chebyshev_t(n)` | n | nodes, weights |
| `gauss_chebyshev_u` | `rm_orthopoly_gauss_chebyshev_u` | `gauss_chebyshev_u(n)` | n | nodes, weights |
| `gauss_lobatto_legendre` | `rm_orthopoly_gauss_lobatto_legendre` | `gauss_lobatto_legendre(n)` | n | nodes, weights |
| `gauss_radau_legendre` | `rm_orthopoly_gauss_radau_legendre` | `gauss_radau_legendre(n)` | n | nodes, weights |
| `gauss_hermite` | `rm_orthopoly_gauss_hermite` | `gauss_hermite(n)` | n | nodes, weights |
| `gauss_hermite_e` | `rm_orthopoly_gauss_hermite_e` | `gauss_hermite_e(n)` | n | nodes, weights |
| `gauss_laguerre` | `rm_orthopoly_gauss_laguerre` | `gauss_laguerre(n)` | n | nodes, weights |
| `gauss_gen_laguerre` | `rm_orthopoly_gauss_gen_laguerre` | `gauss_gen_laguerre(alpha, n)` | alpha, n | nodes, weights |
| `gauss_gegenbauer` | `rm_orthopoly_gauss_gegenbauer` | `gauss_gegenbauer(lambda, n)` | lambda, n | nodes, weights |
| `gauss_jacobi` | `rm_orthopoly_gauss_jacobi` | `gauss_jacobi(alpha, beta, n)` | alpha, beta, n | nodes, weights |
| `gauss_from_recurrence` | `rm_orthopoly_gauss_from_recurrence` | `gauss_from_recurrence(alpha, beta)` | alpha, beta | nodes, weights |
| `stieltjes` | `rm_orthopoly_stieltjes` | `stieltjes(nodes, weights, m)` | nodes, weights, m | alpha, beta |
| `lanczos` | `rm_orthopoly_lanczos` | `lanczos(nodes, weights, m)` | nodes, weights, m | alpha, beta |

### Error forms

- One output: `ricemath.orthopoly.<name>(...)` throws an error with the identifier
  `ricemath:orthopoly:<kind>`, where `<kind>` is the C status name (for example `invalid_input`,
  `order_too_large`, `length_mismatch`, `empty_slice`).
- Two outputs: call the gateway, `[result, err] = ricemath_orthopoly_call(name, slice, args...)`. `slice` is
  `true` for functions that take vectors and `false` for the scalar functions. It never throws a library
  error; `result` is empty and `err` is a struct with `status`, `kind_name`, `message` and the detail
  fields of the kind (`name`, `reason`, `value`, `limit`). On success `err` is empty.

## Bits

The double results are the same bits as the Rust core: `matlab/tests/test_replay.m` replays every fixture
row and compares the bits, the status codes and the detail fields. Single results are the `_f32` exports.

## Lint and tests

- `miss_hit` (`mh_style`, `mh_lint`, `mh_metric --ci`) runs on `matlab/`.
- The gateway C file `matlab/src/mex_core.c` goes through the C lint of the gate (gcc `-fanalyzer`,
  clang-tidy, cppcheck).
- `python3 -I tools/matlab/gen_mex.py --check` checks that `matlab/generated/` matches the C header.
- `matlab/tests/run_tests.m` runs every `matlab/tests/test_*.m` in Octave, including the fixture replay,
  the document test and the package test.
- A lint exception is written only as `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or
  `% mh:ignore_style -- <reason>`.

## Example

The script `matlab/examples/example.m`:

```matlab
% Example calls of the ricemath.orthopoly functions.
% Copyright (c) 2026 Kevin J. Rice
fprintf('P_3(0.5) = %.12g\n', ricemath.orthopoly.legendre_p(3, 0.5));
fprintf('T_4(0.25) = %.12g\n', ricemath.orthopoly.chebyshev_t(4, 0.25));
fprintf('H_3(1) = %.12g\n', ricemath.orthopoly.hermite_h(3, 1));
fprintf('L_2(2) = %.12g\n', ricemath.orthopoly.laguerre_l(2, 2));
rule = ricemath.orthopoly.gauss_legendre(3);
fprintf('weights sum = %.12g\n', sum(rule.weights));
[~, err] = ricemath_orthopoly_call('legendre_p', false, 2, NaN);
fprintf('status %d %s: %s\n', err.status, err.kind_name, err.message);
```

<!-- expected output of matlab/examples/example.m -->

```text
P_3(0.5) = -0.4375
T_4(0.25) = 0.53125
H_3(1) = -4
L_2(2) = -1
weights sum = 2
status 1 invalid_input: invalid input x: must be finite
```
