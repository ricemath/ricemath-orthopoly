# ricemath-orthopoly, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-orthopoly/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orthopoly/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orthopoly/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orthopoly/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#vb)

This library does two jobs with special families of curves called orthogonal polynomials. First, it gives you the values of those curves at any point. Second, it gives you short lists of points and factors, called Gauss rules, to find the area under a curve. Engineers, scientists and data analysts use it when they must integrate or fit a smooth curve and do not want to compute it at thousands of points. For example, suppose each computation of your curve takes a long time. A Gauss rule with 5 points lets you compute the curve only 5 times, multiply each result by its factor and add them. For a smooth curve, the sum is very close to the true area. The library works on small devices, makes no memory requests and gives the same result on every platform.

In MATLAB and Octave, the functions are in the package `ricemath.orthopoly`. They call the C library through one MEX file (a compiled MATLAB extension). The results are the same as the results of the Rust crate.

## Install

Status: this binding is in this repository only. It is not on the MATLAB File Exchange and it is in no package registry. You build the MEX file yourself, from a checkout.

Supported: Octave 8 or newer on Linux (the tests run here), and MATLAB with a C compiler set up for `mex`. The build needs the Rust toolchain (`cargo`) and a C compiler.

Build with Octave, from the root of the checkout:

```sh
cargo build --release --manifest-path capi/Cargo.toml
mkdir -p target/matlab
mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c \
    target/release/libricemath_orthopoly_capi.a -ldl -lpthread -lm \
    -o target/matlab/ricemath_orthopoly_mex.mex
```

Build with MATLAB, from the root of the checkout:

```matlab
mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c ...
    target/release/libricemath_orthopoly_capi.a -output ricemath_orthopoly_mex
```

Put the functions on the path (the import line):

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

`build_pkg` writes only below its first argument. The tarball is `ricemath-orthopoly-<version>.tar.gz`.

## Quick start

A complete program that gets results:

```matlab
p = ricemath.orthopoly.legendre_p(3, 0.5);
printf('P_3(0.5) = %.12g\n', p);
rule = ricemath.orthopoly.gauss_legendre(3);
printf('nodes: %s\n', mat2str(rule.nodes, 12));
printf('weights sum = %.12g\n', sum(rule.weights));
```

Printed result:

```text
P_3(0.5) = -0.4375
nodes: [-0.774596669241;0;0.774596669241]
weights sum = 2
```

A complete program that shows an error:

```matlab
try
    ricemath.orthopoly.legendre_p(2, NaN);
catch err
    disp(err.identifier)
    disp(err.message)
end
[~, status] = ricemath_orthopoly_call('legendre_p', false, 2, NaN);
printf('status %d %s\n', status.status, status.kind_name);
```

Printed result:

```text
ricemath:orthopoly:invalid_input
invalid input x: must be finite
status 1 invalid_input
```

## Functions

All functions are in the package `ricemath.orthopoly`. Call them as `ricemath.orthopoly.<name>(...)`. The C export of each function is `rm_orthopoly_<name>`.

- A function with one result field returns a number or an array.
- A function with several result fields returns a `struct` with one field for each result.
- Each input is a real array of class `double`, `single` or another real class. If one input is `single`, the call uses the single-precision export and the result is `single`. Other inputs give a `double` result.
- Scalar orders and sizes (`n`, `len`, `k`, `m`) are real non-negative whole numbers.
- For the polynomial functions, `n` and `x` broadcast like MATLAB arrays: `legendre_p([1; 2], [0, 0.5, 1])` is a 2-by-3 matrix.
- A list result (`_all`, Gauss rules, recurrence coefficients) is a column vector.

| Function | Call | Result |
|---|---|---|

## Errors

A function throws an error when an input breaks a limit. The error identifier is `ricemath:orthopoly:<kind>`. The kind is the name of the status code of the C library:

| Kind | Code | Meaning |
|---|---|---|
| `invalid_input` | 1 | An input is not finite or is outside its limits. |
| `order_too_large` | 2 | An order or a length is above the limit (1,048,576 for an order). |
| `length_mismatch` | 3 | Two vectors that must have the same length do not. |
| `empty_slice` | 4 | A vector has no entry. |
| `no_convergence` | 5 | An iteration did not converge. |
| `null_pointer` | 6 | The gateway gave a null pointer to the library. You do not get this from correct use. |
| `unknown_family` | 9 | The family code is not 0 to 7. |

Catch an error with `try` and `catch`, then read `err.identifier`:

```matlab
try
    ricemath.orthopoly.chebyshev_t(2, Inf);
catch err
    disp(err.identifier)
end
```

To get no error, call the gateway with two outputs: `[result, err] = ricemath_orthopoly_call(name, slice, args...)`. The argument `slice` is `true` for functions that take or give vectors and `false` for scalar functions. This form never throws a library error. On failure, `result` is empty and `err` is a struct with the fields `status`, `kind_name`, `message` and the detail fields of the kind (`name`, `reason`, `value`, `limit`). On success, `err` is empty.

## Number types

- Input of class `double` (or another real class that is not `single`) uses the double-precision export (about 16 digits). The result is `double`.
- If one input is `single`, the call uses the single-precision export (about 7 digits). The result is `single`.
- Whole-number inputs (`n`, `len`, `k`, `m`, `family`) must hold whole values that are not negative. A value such as 2.5 gives the error `invalid_input`.
- NaN and infinite values are not allowed.

## Accuracy

The double results have the same bits as the results of the Rust core. The test `matlab/tests/test_replay.m` replays every row of the test table through the MEX file and compares the bits, the status codes and the detail fields with the Rust results. The largest error of the Rust core against a 60-digit reference is in the [accuracy report](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/validation-report.json). Single results are the single-precision exports of the same code.

## Release notes

Newest first. This list shows only what a user of MATLAB and Octave can see. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-orthopoly/blob/main/CHANGELOG.md).

- The MATLAB and Octave binding has no release yet. It is in this repository only, and in no package registry. Build it from a checkout (see Install).
- Rust 0.1.1 (2026-12-08) and 0.1.0 (2026-12-08): the library core that the binding calls. The binding has the same functions as the core, with the same results.

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-orthopoly/issues).

## Technical notes

These notes are for people who work on the binding.

- `matlab/generated/+ricemath/+orthopoly/` holds one wrapper for each C export. `tools/matlab/gen_mex.py` writes these files from the C header; do not edit them by hand. `python3 -I tools/matlab/gen_mex.py --check` checks that they match the header.
- The wrappers call one MEX gateway, `matlab/src/mex_core.c`.
- The gate builds the MEX file with `mkoctfile --mex` and runs `matlab/tests/run_tests.m`: the replay of the test table, the document test, the package test, the shape tests and the error tests. The document test runs each example of this page and compares its output with the page.
- `miss_hit` (`mh_style`, `mh_lint`, `mh_metric --ci`) runs on `matlab/`. The gateway C file goes through the C lint of the gate (gcc `-fanalyzer`, clang-tidy, cppcheck).
- The gate does not run `mex` or `checkcode`: they need a MATLAB licence.
- A lint exception is written only as `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.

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

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
