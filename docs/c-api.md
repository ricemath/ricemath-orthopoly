# C library

The C library is a thin layer over the Rust crate: it has no algorithm of its own
and returns the same floating-point bits as the Rust routines for the same inputs.
The header is [`capi/include/ricemath_orthopoly.h`](../capi/include/ricemath_orthopoly.h);
the wrappers are in [`capi/src/lib.rs`](../capi/src/lib.rs). It is not published.

## Build and link on Linux

Build the static and shared libraries from the repository root:

```sh
cargo build --release -p ricemath-orthopoly-capi
```

For a C99 program `prog.c`, link the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_orthopoly_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link the shared library and set its search path when running:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_orthopoly_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

Include `ricemath_orthopoly.h`. The C library currently uses Rust's standard library
for panic handling; a `no_std` build of the C library for microcontrollers is not made yet.

## Routines and arguments

Names are `rm_orthopoly_<routine>` for `double` (f64) and
`rm_orthopoly_<routine>_f32` for `float` (f32). The table lists all 45 numerical
routines with their double arguments in declaration order. For the float form,
replace every `double` with `float`; all other types and array lengths stay the same.
Every routine in this table returns `int32_t` status. A scalar output pointer needs
one item. Every `detail` is an optional `rm_orthopoly_error *`, with one item if non-null.
Array lengths count elements, not bytes. `const` arrays are inputs; `work` is scratch;
other arrays are outputs. `_all` writes orders 0 through `len - 1`.

| Routine (after `rm_orthopoly_`) | C arguments | Arrays and lengths |
|---|---|---|
| `legendre_p` | `size_t n, double x, double *out, rm_orthopoly_error *detail` | None (scalar outputs only) |
| `legendre_p_with_derivative` | `size_t n, double x, double *value, double *derivative, rm_orthopoly_error *detail` | None (scalar outputs only) |
| `legendre_p_all` | `double x, double *out, size_t len, rm_orthopoly_error *detail` | out[len] |
| `chebyshev_t` | `size_t n, double x, double *out, rm_orthopoly_error *detail` | None (scalar outputs only) |
| `chebyshev_t_with_derivative` | `size_t n, double x, double *value, double *derivative, rm_orthopoly_error *detail` | None (scalar outputs only) |
| `chebyshev_t_all` | `double x, double *out, size_t len, rm_orthopoly_error *detail` | out[len] |
| `chebyshev_u` | `size_t n, double x, double *out, rm_orthopoly_error *detail` | None (scalar outputs only) |
| `chebyshev_u_with_derivative` | `size_t n, double x, double *value, double *derivative, rm_orthopoly_error *detail` | None (scalar outputs only) |
| `chebyshev_u_all` | `double x, double *out, size_t len, rm_orthopoly_error *detail` | out[len] |
| `hermite_h` | `size_t n, double x, double *out, rm_orthopoly_error *detail` | None (scalar outputs only) |
| `hermite_h_with_derivative` | `size_t n, double x, double *value, double *derivative, rm_orthopoly_error *detail` | None (scalar outputs only) |
| `hermite_h_all` | `double x, double *out, size_t len, rm_orthopoly_error *detail` | out[len] |
| `hermite_he` | `size_t n, double x, double *out, rm_orthopoly_error *detail` | None (scalar outputs only) |
| `hermite_he_with_derivative` | `size_t n, double x, double *value, double *derivative, rm_orthopoly_error *detail` | None (scalar outputs only) |
| `hermite_he_all` | `double x, double *out, size_t len, rm_orthopoly_error *detail` | out[len] |
| `laguerre_l` | `size_t n, double x, double *out, rm_orthopoly_error *detail` | None (scalar outputs only) |
| `laguerre_l_with_derivative` | `size_t n, double x, double *value, double *derivative, rm_orthopoly_error *detail` | None (scalar outputs only) |
| `laguerre_l_all` | `double x, double *out, size_t len, rm_orthopoly_error *detail` | out[len] |
| `gen_laguerre_l` | `size_t n, double alpha, double x, double *out, rm_orthopoly_error *detail` | None (scalar outputs only) |
| `gen_laguerre_l_with_derivative` | `size_t n, double alpha, double x, double *value, double *derivative, rm_orthopoly_error *detail` | None (scalar outputs only) |
| `gen_laguerre_l_all` | `double alpha, double x, double *out, size_t len, rm_orthopoly_error *detail` | out[len] |
| `gegenbauer_c` | `size_t n, double lambda, double x, double *out, rm_orthopoly_error *detail` | None (scalar outputs only) |
| `gegenbauer_c_with_derivative` | `size_t n, double lambda, double x, double *value, double *derivative, rm_orthopoly_error *detail` | None (scalar outputs only) |
| `gegenbauer_c_all` | `double lambda, double x, double *out, size_t len, rm_orthopoly_error *detail` | out[len] |
| `jacobi_p` | `size_t n, double alpha, double beta, double x, double *out, rm_orthopoly_error *detail` | None (scalar outputs only) |
| `jacobi_p_with_derivative` | `size_t n, double alpha, double beta, double x, double *value, double *derivative, rm_orthopoly_error *detail` | None (scalar outputs only) |
| `jacobi_p_all` | `double alpha, double beta, double x, double *out, size_t len, rm_orthopoly_error *detail` | out[len] |
| `recurrence_coefficients` | `int32_t family, double a, double b, size_t k, double *alpha, double *beta, rm_orthopoly_error *detail` | None (scalar outputs only) |
| `recurrence_table` | `int32_t family, double a, double b, double *alpha, double *beta, size_t len, rm_orthopoly_error *detail` | alpha[len], beta[len] |
| `chebyshev_series` | `const double *coeffs, size_t len, double x, double *out, rm_orthopoly_error *detail` | coeffs[len] |
| `legendre_series` | `const double *coeffs, size_t len, double x, double *out, rm_orthopoly_error *detail` | coeffs[len] |
| `gauss_legendre` | `double *nodes, double *weights, size_t n, rm_orthopoly_error *detail` | nodes[n], weights[n] |
| `gauss_chebyshev_t` | `double *nodes, double *weights, size_t n, rm_orthopoly_error *detail` | nodes[n], weights[n] |
| `gauss_chebyshev_u` | `double *nodes, double *weights, size_t n, rm_orthopoly_error *detail` | nodes[n], weights[n] |
| `gauss_lobatto_legendre` | `double *nodes, double *weights, size_t n, rm_orthopoly_error *detail` | nodes[n], weights[n] |
| `gauss_radau_legendre` | `double *nodes, double *weights, size_t n, rm_orthopoly_error *detail` | nodes[n], weights[n] |
| `gauss_hermite` | `double *nodes, double *weights, double *work, size_t n, rm_orthopoly_error *detail` | nodes[n], weights[n], work[n] |
| `gauss_hermite_e` | `double *nodes, double *weights, double *work, size_t n, rm_orthopoly_error *detail` | nodes[n], weights[n], work[n] |
| `gauss_laguerre` | `double *nodes, double *weights, double *work, size_t n, rm_orthopoly_error *detail` | nodes[n], weights[n], work[n] |
| `gauss_gen_laguerre` | `double alpha, double *nodes, double *weights, double *work, size_t n, rm_orthopoly_error *detail` | nodes[n], weights[n], work[n] |
| `gauss_gegenbauer` | `double lambda, double *nodes, double *weights, double *work, size_t n, rm_orthopoly_error *detail` | nodes[n], weights[n], work[n] |
| `gauss_jacobi` | `double alpha, double beta, double *nodes, double *weights, double *work, size_t n, rm_orthopoly_error *detail` | nodes[n], weights[n], work[n] |
| `gauss_from_recurrence` | `const double *alpha, const double *beta, double *nodes, double *weights, double *work, size_t n, rm_orthopoly_error *detail` | alpha[n], beta[n], nodes[n], weights[n], work[n] |
| `stieltjes` | `const double *nodes, const double *weights, size_t n, double *alpha, double *beta, size_t m, double *work, rm_orthopoly_error *detail` | nodes[n], weights[n], alpha[m], beta[m], work[2*n]; 1 ≤ m ≤ n |
| `lanczos` | `const double *nodes, const double *weights, size_t n, double *alpha, double *beta, size_t m, double *work, rm_orthopoly_error *detail` | nodes[n], weights[n], alpha[m], beta[m], work[2*n]; 1 ≤ m ≤ n |

The family helpers also come in both precisions, with the same replacement rule:

| Function (after `rm_orthopoly_`) | Double arguments | Result |
|---|---|---|
| `family_check` | `int32_t family, double a, double b, rm_orthopoly_error *detail` | Status after checking parameters |
| `family_support` | `int32_t family, double a, double b, double *lo, double *hi` | Status; two scalar support endpoints, without checking parameters |
| `family_is_symmetric` | `int32_t family, double a, double b, int32_t *out` | Status; one scalar integer, 1 for symmetry, 0 otherwise |

Metadata functions have no float variants: `const char *rm_orthopoly_status_name(int32_t status)`
returns the status name (`"unknown"` for other codes), `const char *rm_orthopoly_version(void)`
returns the core version, and `size_t rm_orthopoly_max_order(void)` returns the largest
supported polynomial order. Returned strings are static and zero-terminated; do not free them.

## Families

Use the `RM_ORTHOPOLY_FAMILY_` prefix with these constants. Only the indicated
parameters are used; ignored arguments may be zero.

| Code | Constant | Family | `a` | `b` |
|---|---|---|---|---|
| 0 | `LEGENDRE` | Legendre | ignored | ignored |
| 1 | `CHEBYSHEV_T` | Chebyshev T | ignored | ignored |
| 2 | `CHEBYSHEV_U` | Chebyshev U | ignored | ignored |
| 3 | `HERMITE_H` | Hermite H | ignored | ignored |
| 4 | `HERMITE_HE` | Hermite He | ignored | ignored |
| 5 | `LAGUERRE` | Generalized Laguerre | alpha | ignored |
| 6 | `GEGENBAUER` | Gegenbauer | lambda | ignored |
| 7 | `JACOBI` | Jacobi | alpha | beta |

An unknown family returns 9 before scalar output pointer checks.

## Status and error details

Status constants have the prefix `RM_ORTHOPOLY_`.

| Code | Constant | Meaning |
|---|---|---|
| 0 | `OK` | Success |
| 1 | `INVALID_INPUT` | Invalid input |
| 2 | `ORDER_TOO_LARGE` | Order exceeds the limit |
| 3 | `LENGTH_MISMATCH` | Slice lengths disagree |
| 4 | `EMPTY_SLICE` | Empty slice |
| 5 | `NO_CONVERGENCE` | Iteration did not converge |
| 6 | `NULL_POINTER` | Required pointer is null |
| 7 | `PANIC` | Caught Rust panic |
| 8 | `UNKNOWN_ERROR` | Unrecognized core error |
| 9 | `UNKNOWN_FAMILY` | Unrecognized family code |

The header lists the statuses for each routine. Core calls are inside
`catch_unwind(AssertUnwindSafe(...))`: a caught unwinding panic returns 7 rather
than unwinding across the C boundary. An aborting panic cannot be caught.

The header declares:

```c
typedef struct rm_orthopoly_error {
    uint64_t value;
    uint64_t limit;
    int32_t status;
    char name[20];
    char reason[64];
} rm_orthopoly_error;
```

`detail` may be `NULL`. Otherwise the wrapper fills it once before return, including
on success. Initially `value`, `limit`, `name` and `reason` are zero, and `status`
is the returned status. It then copies these fields for the corresponding error:

| Status | Fields filled beyond `status` |
|---|---|
| 1 | Argument `name` and `reason` |
| 2 | `name`, offending order into `value`, maximum into `limit` |
| 3 | `name`, found length into `value`, expected length into `limit` |
| 4 | `name` |
| 5 | `reason` |
| 0, 6, 7, 8, 9 | None |

Text is copied as bytes, truncated to 19 bytes for `name` or 63 for `reason`,
followed by zero bytes. `family_support` and `family_is_symmetric` have no `detail` argument.

## Arrays, outputs and threads

The caller owns every array; the library allocates nothing. Supply the lengths
listed above, including scratch storage. Non-null pointers must be aligned and
valid for the stated number of items; writable regions must be exclusive and must
not overlap other arguments. Null checks do not validate other pointer properties.

A zero array length reads no array pointer, so that pointer may be `NULL`; an empty
input normally returns 4. A null array with positive length returns 6, as does a
required null scalar output. For discrete measures, `m = 0` with `n > 0` returns 3;
overflow of `2*n` returns 2 before any array access. Other input checks can also
reject an empty call; consult the header's per-routine status lists.

Status 0 writes outputs. Other statuses leave scalar outputs unchanged and output
array contents undefined. Work arrays are scratch storage. Check status before
using outputs. There is no global state: calls on separate data may run at the same
time. The caller must keep each call's writable storage separate.

## Example

[`capi/examples/example.c`](../capi/examples/example.c) evaluates Legendre and Jacobi
polynomials, prints a three-point Gauss-Legendre rule, integrates `x^4 exp(-x^2)`
over the real line by summing `w_i x_i^4` with a five-point Gauss-Hermite rule,
reads Laguerre recurrence coefficients, and reports an invalid Gegenbauer parameter.
Build it with the commands above, replacing `prog.c` with `capi/examples/example.c`.
The gate builds it with both libraries and compares both outputs with this block.

<!-- expected output of capi/examples/example.c -->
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
