# pyrmathorthopoly: notes for Python users

## Number types

The standard functions take Python floats and integers.
They calculate in double precision (f64).
The functions with the suffix `_f32` round each input to single precision.
They return results that are rounded to single precision.
All scalar results are Python floats.

```python
import pyrmathorthopoly as op

print(op.legendre_p(3, 0.5))
print(op.legendre_p(3, 1))
print(op.legendre_p_f32(3, 0.5))
```

## Counts and orders

An order or a length is a count.
A count must be an `int`.
A negative count or a `float` count raises `ValueError`.
A count above the largest order raises `OrderTooLargeError`.
`max_order()` returns the largest order, which is `2**20`.

```python
import pyrmathorthopoly as op

print(op.max_order())
try:
    op.legendre_p(-1, 0.5)
except ValueError as error:
    print(error)
```

## Sequences and buffers

A set of coefficients is a sequence of numbers.
You can give a list, a tuple, an `array.array` or a `memoryview`.
The package does not use NumPy.
A rule function such as `gauss_legendre` returns a tuple of two lists: the nodes and the weights.
`legendre_p_all` returns a list of the values for the orders 0 to `length - 1`.

```python
import array

import pyrmathorthopoly as op

print(op.chebyshev_series([1.0, 2.0], 0.5))
print(op.chebyshev_series((1.0, 2.0), 0.5))
print(op.chebyshev_series(array.array("d", [1.0, 2.0]), 0.5))
print(op.chebyshev_series(memoryview(array.array("d", [1.0, 2.0])), 0.5))
```

The batch functions write to a buffer that you give.
They are in the compiled module only.
The buffers must be contiguous, and `out` must be writable.
Use format `d` for f64 and format `f` for the `_f32` functions.
`xs` and `out` must have the same length, or the call raises `BatchLengthError`.
A buffer of another kind raises `BufferError`.

```python
# not run
import array

import pyrmathorthopoly as op

xs = array.array("d", [0.1, 0.2, 0.3])
out = array.array("d", [0.0, 0.0, 0.0])
op.eval_batch(op.Family.LEGENDRE, 3, xs, out)
print(out)
```

## NaN and infinity

An input that is NaN or infinite is not valid.
The function raises `InvalidInputError`.
The error has the name of the argument in `name` and the reason in `reason`.

```python
import math

import pyrmathorthopoly as op

try:
    op.legendre_p(3, math.nan)
except op.InvalidInputError as error:
    print(error.name, error.reason)
```

## Errors

Every library error is a subclass of `OrthopolyError`.
The class depends on the status of the C library.

| Rust error | C status | Python class |
|---|---|---|
| `InvalidInput` | 1 | `InvalidInputError` |
| `OrderTooLarge` | 2 | `OrderTooLargeError` |
| `LengthMismatch` | 3 | `LengthMismatchError` |
| `EmptySlice` | 4 | `EmptySliceError` |
| `NoConvergence` | 5 | `NoConvergenceError` |
| a family code that is not known | 9 | `UnknownFamilyError` |

Any other status raises `OrthopolyError`.
An error has the fields `status`, `status_name`, `name`, `reason`, `value`, `limit`, `found`, `expected` and `family`.
`BatchLengthError` is a `ValueError`, and `LibraryNotFoundError` is an `OSError`.
These two classes are not subclasses of `OrthopolyError`.

```python
import pyrmathorthopoly as op

try:
    op.gegenbauer_c(2, 0.0, 0.5)
except op.OrthopolyError as error:
    print(error.status, error.status_name, error.name)
    print(isinstance(error, op.InvalidInputError))
```

## Families

A function that takes a family accepts a `Family` member or its integer code.
`Family` is an `IntEnum` with the members `LEGENDRE`, `CHEBYSHEV_T`, `CHEBYSHEV_U`, `HERMITE_H`, `HERMITE_HE`, `LAGUERRE`, `GEGENBAUER` and `JACOBI`.
A code that is not a family raises `UnknownFamilyError`.
The parameters of a family are the arguments `a` and `b`, which default to 0.0.

```python
import pyrmathorthopoly as op

print(op.recurrence_coefficients(op.Family.JACOBI, 3, 0.5, 0.5))
print(op.recurrence_coefficients(op.Family.LEGENDRE, 3))
try:
    op.family_check(99)
except op.UnknownFamilyError as error:
    print(error.family)
```

## Threads and the GIL

The batch functions of the compiled module release the GIL while they run the Rust code.
The other functions of the compiled module hold the GIL.
The ctypes layer calls the C library through `ctypes.CDLL`, which releases the GIL.
The C library has no global state.
The tests compare calls from several threads with serial calls.

## Compiled module or ctypes layer

The wheel has a compiled pyo3 module and a ctypes layer.
The package uses the compiled module when it can import it.
Otherwise it uses the ctypes layer.
Both have the same public names, signatures and error classes.
`pyrmathorthopoly.BACKEND` names the one in use.

```python
import pyrmathorthopoly as op

print(op.BACKEND)
```

The value is `"pyo3"` or `"ctypes"`.
The ctypes layer needs a C library.
To point it at a library that you built, set `RICEMATH_ORTHOPOLY_LIB`.
For the steps, see [python-install.md](python-install.md).

## Differences from the Rust API

- The Python name of a function is the name of the Rust function.
- The `f64` function has the plain name. The `f32` function has the suffix `_f32`. Rust uses one generic function.
- A Rust function that fills a slice returns a new list in Python. An `_all` function takes a length, and a rule function takes a node count.
- A Rust function that returns a pair returns a `tuple` of two floats in Python.
- The Rust `Family<T>` enum holds its parameters. The Python `Family` is an `IntEnum`, and the parameters are the arguments `a` and `b`.
- A Rust `Error` is an exception class of the table above.

## Source package and free-threaded Python

- The source package is built by `maturin sdist` and holds the Rust sources, so `pip` can build it on a platform that has Rust and no wheel; it holds no built C library, because the compiled module keeps the C functions and the ctypes layer loads them from the module file.
- The list of C functions in `python/pyo3/src/keep.rs` is made by `tools/gen_keep.py` from the C headers, and the gate checks it.
- The free-threaded wheel is built with `--no-default-features --features free-threaded`, which declares the module with `gil_used = false`; the workflow job `freethreaded` builds it for Python 3.14t, and both new jobs upload artifacts named `extra-...` that the `publish` job does not take.
