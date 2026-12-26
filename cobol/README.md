# ricemath-orthopoly for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-orthopoly/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-orthopoly/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-orthopoly/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-orthopoly/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-orthopoly/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-orthopoly/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-orthopoly/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-orthopoly/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-orthopoly/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-orthopoly/blob/main/cobol/README.md)

This library evaluates orthogonal polynomials, their derivatives and series.
It also makes Gauss quadrature rules and monic recurrence coefficients.
COBOL calls the C library (`capi/`) directly with `CALL`. There is no wrapper module.
It needs GnuCOBOL 3 or later (`cobc`).

## Install

First build the C library with Rust. This makes `libricemath_orthopoly_capi.a` in `target/release`:

```sh
cargo build --release -p ricemath-orthopoly-capi
```

Then compile your program with `cobc`. Give it the copybook folder and the static library:

```sh
cobc -x -free -static -I cobol/copy example.cob target/release/libricemath_orthopoly_capi.a -lm -lpthread -ldl
```

The copybooks are `cobol/copy/rm-status.cpy` (status and family codes), `cobol/copy/rm-error.cpy` (the error group). Extra call names are in a third copybook, named in the last section.

## Example

This program calls the Legendre polynomial of order 3 at 0.5. Save it as `cobol/examples/example.cob`.

```cobol
>>SOURCE FORMAT FREE
*> Copyright 2026 Kevin J. Rice
*> SPDX-License-Identifier: MIT OR Apache-2.0
*> Complete example: Legendre P_3(0.5) is exactly -7/16.
IDENTIFICATION DIVISION.
PROGRAM-ID. EXAMPLE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 N BINARY-DOUBLE UNSIGNED VALUE 3.
01 X COMP-2 VALUE 0.5.
01 OUT-VALUE COMP-2.
01 ERR-DETAIL.
    COPY "rm-error.cpy".
01 STATUS-CODE BINARY-LONG SIGNED.
PROCEDURE DIVISION.
    CALL "rm_orthopoly_legendre_p"
        USING BY VALUE N
              BY VALUE X
              BY REFERENCE OUT-VALUE
              BY REFERENCE ERR-DETAIL
        RETURNING STATUS-CODE
    END-CALL
    IF STATUS-CODE NOT = 0
        DISPLAY "status " STATUS-CODE
        STOP RUN RETURNING 1
    END-IF
    IF OUT-VALUE = -0.4375
        DISPLAY "-0.4375"
    ELSE
        DISPLAY "value mismatch"
        STOP RUN RETURNING 1
    END-IF
    STOP RUN RETURNING 0.
END PROGRAM EXAMPLE.
```

Run it. Output:

```text
-0.4375
```

## Errors

Each call returns a status in `RETURNING`. Declare it as `BINARY-LONG SIGNED`. 0 means success.
Any other value means the call was rejected, and the output values are not set.
The last argument of most calls is the error group (`COPY "rm-error.cpy"` under a level-01 item).
The group is filled on every call: `RM-ERR-STATUS` is the status, `RM-ERR-NAME` is the name of the input at fault
(a zero-ended text), `RM-ERR-REASON` is a short text, and `RM-ERR-VALUE` and `RM-ERR-LIMIT` hold the counts for an order or length error.
`rm_orthopoly_status_name` takes a status and returns the name as a C string pointer.

| Status | Name | Meaning |
|---|---|---|
| 0 | ok | success |
| 1 | invalid_input | an input is not valid, for example NaN |
| 2 | order_too_large | the order is above 1,048,576 |
| 3 | length_mismatch | the lengths of the arrays disagree |
| 4 | empty_slice | an array has length 0 |
| 5 | no_convergence | an iteration did not finish |
| 6 | null_pointer | a pointer that is needed is null |
| 7 | panic | an internal fault was caught |
| 8 | unknown_error | the error is not one that the library knows |
| 9 | unknown_family | the family code is not 0 to 7 |

The copybook `rm-status.cpy` has these as names, for example `RM-ORTHOPOLY-ORDER-TOO-LARGE`.
This program asks for order 2,000,000 and reads the error group. Save it as `cobol/examples/error.cob`.

```cobol
>>SOURCE FORMAT FREE
*> Copyright 2026 Kevin J. Rice
*> SPDX-License-Identifier: MIT OR Apache-2.0
*> An order that is too large: the call returns status 2 and fills the error group.
IDENTIFICATION DIVISION.
PROGRAM-ID. ERROR-EXAMPLE.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 N BINARY-DOUBLE UNSIGNED VALUE 2000000.
01 X COMP-2 VALUE 0.5.
01 OUT-VALUE COMP-2.
01 ERR-AREA.
    COPY "rm-error.cpy".
01 STATUS-CODE BINARY-LONG SIGNED.
PROCEDURE DIVISION.
    CALL "rm_orthopoly_legendre_p"
        USING BY VALUE N
              BY VALUE X
              BY REFERENCE OUT-VALUE
              BY REFERENCE ERR-AREA
        RETURNING STATUS-CODE
    END-CALL
    INSPECT RM-ERR-NAME REPLACING ALL X"00" BY SPACE
    DISPLAY "status " STATUS-CODE
    DISPLAY "input " FUNCTION TRIM(RM-ERR-NAME)
    DISPLAY "value " RM-ERR-VALUE " limit " RM-ERR-LIMIT
    STOP RUN RETURNING 0.
END PROGRAM ERROR-EXAMPLE.
```

Output:

```text
status +0000000002
input n
value 00000000000002000000 limit 00000000000001048576
```

## Inputs and results

Numbers have no unit. Floating inputs are `COMP-2` and are passed `BY VALUE`. They must be finite.
COBOL has no literal for NaN or infinity, so build them in a C helper if you want to test those.
Orders, lengths and counts are whole numbers: declare them `BINARY-DOUBLE UNSIGNED` and pass them `BY VALUE`.
Family codes are `BINARY-LONG SIGNED`: Legendre 0, Chebyshev T 1, Chebyshev U 2, Hermite H 3, Hermite He 4,
Laguerre 5 (`a` is alpha), Gegenbauer 6 (`a` is lambda), Jacobi 7 (`a` and `b` are alpha and beta).
Arrays are tables of `COMP-2` passed `BY REFERENCE`. Make them as long as the call says.
A callback never crosses the call: COBOL passes no callback to this library.
The `_f32` calls take `COMP-1` instead of `COMP-2`.
Calls on separate data may run at the same time.

## Measured inputs (uncertainty)

Each `_propagate` function takes the order BY VALUE, then arrays BY REFERENCE: the input values, the standard deviations, an optional
correlation matrix (row-major, `BY VALUE 0` means identity), and the outputs: value, standard deviation, note word and an optional gradient.
`cobol/copy/rm-uncertain.cpy` lists every entry name and the extra status and note codes.

Side by side (generalized Laguerre, order 3):

```cobol
*> plain
CALL "rm_orthopoly_gen_laguerre_l" USING BY VALUE N BY VALUE ALPHA BY VALUE X
    BY REFERENCE PLAIN-OUT BY REFERENCE ERR-AREA RETURNING RC
*> measured
CALL "rm_orthopoly_gen_laguerre_l_propagate" USING BY VALUE N BY REFERENCE VALS BY REFERENCE DEVS
    BY VALUE 0 BY REFERENCE OUT-VALUE BY REFERENCE OUT-SD BY REFERENCE OUT-NOTE BY REFERENCE GRADS
    BY REFERENCE ERR-AREA RETURNING RC
```

Notes: the note word is read even when the status is 0. The low 8 bits are the kind (0 none, 1 near_limit, 2 unavailable);
`DIVIDE OUT-NOTE BY 256` gives the 1-based input index in the quotient and the kind in the remainder.
`CALL "rm_orthopoly_note_text" USING BY VALUE OUT-NOTE RETURNING NOTE-PTR` gives the text.
A negative, infinite or NaN standard deviation returns status 10 with the name `std_dev`.
See `cobol/examples/uncertain.cob`.

Plain calls do not change: their signatures, errors and result bits stay as before.

## Functions

The `###` titles use the names of the function page. Each COBOL name is the C name with the prefix `rm_orthopoly_`.
The examples show the order of the arguments. Declare the variables as in the example above.

### legendre_p

**In plain words:** Tells you the value of the Legendre polynomial of order `n` at the point `x`. Use it when you need one value, because it is the basic family on the range -1 to 1, used for averages and for curve fitting.

COBOL name: `rm_orthopoly_legendre_p`. Float version: `rm_orthopoly_legendre_p_f32`.

```cobol
CALL "rm_orthopoly_legendre_p"
    USING BY VALUE N
          BY VALUE X
          BY REFERENCE OUT
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

**Result:** The value, as a number of the same type as `x` (`f32` or `f64`).

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `x` is NaN or infinite.

### legendre_p_with_derivative

**In plain words:** Tells you the value of the Legendre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

COBOL name: `rm_orthopoly_legendre_p_with_derivative`. Float version: `rm_orthopoly_legendre_p_with_derivative_f32`.

```cobol
CALL "rm_orthopoly_legendre_p_with_derivative"
    USING BY VALUE N
          BY VALUE X
          BY REFERENCE VALUE
          BY REFERENCE DERIVATIVE
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

**Result:** A pair: the value and the slope, both of the same type as `x`.

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `x` is NaN or infinite.

### legendre_p_all

**In plain words:** Fills a list with the values of the Legendre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

COBOL name: `rm_orthopoly_legendre_p_all`. Float version: `rm_orthopoly_legendre_p_all_f32`.

```cobol
CALL "rm_orthopoly_legendre_p_all"
    USING BY VALUE X
          BY REFERENCE OUT
          BY VALUE LEN
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`x`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`out`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

**It fails when:**

- `out` is empty.
- `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`).
- `x` is NaN or infinite.

### chebyshev_t

**In plain words:** Tells you the value of the Chebyshev polynomial of the first kind of order `n` at the point `x`. Use it when you need one value, because it stays between -1 and 1 on the range -1 to 1, so it is good for curve fitting.

COBOL name: `rm_orthopoly_chebyshev_t`. Float version: `rm_orthopoly_chebyshev_t_f32`.

```cobol
CALL "rm_orthopoly_chebyshev_t"
    USING BY VALUE N
          BY VALUE X
          BY REFERENCE OUT
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

**Result:** The value, as a number of the same type as `x` (`f32` or `f64`).

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `x` is NaN or infinite.

### chebyshev_t_with_derivative

**In plain words:** Tells you the value of the Chebyshev polynomial of the first kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

COBOL name: `rm_orthopoly_chebyshev_t_with_derivative`. Float version: `rm_orthopoly_chebyshev_t_with_derivative_f32`.

```cobol
CALL "rm_orthopoly_chebyshev_t_with_derivative"
    USING BY VALUE N
          BY VALUE X
          BY REFERENCE VALUE
          BY REFERENCE DERIVATIVE
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

**Result:** A pair: the value and the slope, both of the same type as `x`.

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `x` is NaN or infinite.

### chebyshev_t_all

**In plain words:** Fills a list with the values of the Chebyshev polynomial of the first kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

COBOL name: `rm_orthopoly_chebyshev_t_all`. Float version: `rm_orthopoly_chebyshev_t_all_f32`.

```cobol
CALL "rm_orthopoly_chebyshev_t_all"
    USING BY VALUE X
          BY REFERENCE OUT
          BY VALUE LEN
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`x`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`out`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

**It fails when:**

- `out` is empty.
- `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`).
- `x` is NaN or infinite.

### chebyshev_u

**In plain words:** Tells you the value of the Chebyshev polynomial of the second kind of order `n` at the point `x`. Use it when you need one value, because it is the partner of the first kind and is used in some integrals.

COBOL name: `rm_orthopoly_chebyshev_u`. Float version: `rm_orthopoly_chebyshev_u_f32`.

```cobol
CALL "rm_orthopoly_chebyshev_u"
    USING BY VALUE N
          BY VALUE X
          BY REFERENCE OUT
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

**Result:** The value, as a number of the same type as `x` (`f32` or `f64`).

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `x` is NaN or infinite.

### chebyshev_u_with_derivative

**In plain words:** Tells you the value of the Chebyshev polynomial of the second kind and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

COBOL name: `rm_orthopoly_chebyshev_u_with_derivative`. Float version: `rm_orthopoly_chebyshev_u_with_derivative_f32`.

```cobol
CALL "rm_orthopoly_chebyshev_u_with_derivative"
    USING BY VALUE N
          BY VALUE X
          BY REFERENCE VALUE
          BY REFERENCE DERIVATIVE
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

**Result:** A pair: the value and the slope, both of the same type as `x`.

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `x` is NaN or infinite.

### chebyshev_u_all

**In plain words:** Fills a list with the values of the Chebyshev polynomial of the second kind for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

COBOL name: `rm_orthopoly_chebyshev_u_all`. Float version: `rm_orthopoly_chebyshev_u_all_f32`.

```cobol
CALL "rm_orthopoly_chebyshev_u_all"
    USING BY VALUE X
          BY REFERENCE OUT
          BY VALUE LEN
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`x`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`out`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

**It fails when:**

- `out` is empty.
- `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`).
- `x` is NaN or infinite.

### hermite_h

**In plain words:** Tells you the value of the Hermite polynomial in the physicists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems on the whole number line, such as the quantum oscillator.

COBOL name: `rm_orthopoly_hermite_h`. Float version: `rm_orthopoly_hermite_h_f32`.

```cobol
CALL "rm_orthopoly_hermite_h"
    USING BY VALUE N
          BY VALUE X
          BY REFERENCE OUT
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Any finite number is allowed.

**Result:** The value, as a number of the same type as `x` (`f32` or `f64`).

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `x` is NaN or infinite.

### hermite_h_with_derivative

**In plain words:** Tells you the value of the Hermite polynomial in the physicists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

COBOL name: `rm_orthopoly_hermite_h_with_derivative`. Float version: `rm_orthopoly_hermite_h_with_derivative_f32`.

```cobol
CALL "rm_orthopoly_hermite_h_with_derivative"
    USING BY VALUE N
          BY VALUE X
          BY REFERENCE VALUE
          BY REFERENCE DERIVATIVE
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Any finite number is allowed.

**Result:** A pair: the value and the slope, both of the same type as `x`.

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `x` is NaN or infinite.

### hermite_h_all

**In plain words:** Fills a list with the values of the Hermite polynomial in the physicists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

COBOL name: `rm_orthopoly_hermite_h_all`. Float version: `rm_orthopoly_hermite_h_all_f32`.

```cobol
CALL "rm_orthopoly_hermite_h_all"
    USING BY VALUE X
          BY REFERENCE OUT
          BY VALUE LEN
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`x`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`out`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

**It fails when:**

- `out` is empty.
- `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`).
- `x` is NaN or infinite.

### hermite_he

**In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form of order `n` at the point `x`. Use it when you need one value, because it fits problems with the bell curve of statistics.

COBOL name: `rm_orthopoly_hermite_he`. Float version: `rm_orthopoly_hermite_he_f32`.

```cobol
CALL "rm_orthopoly_hermite_he"
    USING BY VALUE N
          BY VALUE X
          BY REFERENCE OUT
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Any finite number is allowed.

**Result:** The value, as a number of the same type as `x` (`f32` or `f64`).

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `x` is NaN or infinite.

### hermite_he_with_derivative

**In plain words:** Tells you the value of the Hermite polynomial in the probabilists' form and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

COBOL name: `rm_orthopoly_hermite_he_with_derivative`. Float version: `rm_orthopoly_hermite_he_with_derivative_f32`.

```cobol
CALL "rm_orthopoly_hermite_he_with_derivative"
    USING BY VALUE N
          BY VALUE X
          BY REFERENCE VALUE
          BY REFERENCE DERIVATIVE
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Any finite number is allowed.

**Result:** A pair: the value and the slope, both of the same type as `x`.

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `x` is NaN or infinite.

### hermite_he_all

**In plain words:** Fills a list with the values of the Hermite polynomial in the probabilists' form for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

COBOL name: `rm_orthopoly_hermite_he_all`. Float version: `rm_orthopoly_hermite_he_all_f32`.

```cobol
CALL "rm_orthopoly_hermite_he_all"
    USING BY VALUE X
          BY REFERENCE OUT
          BY VALUE LEN
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`x`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`out`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

**It fails when:**

- `out` is empty.
- `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`).
- `x` is NaN or infinite.

### laguerre_l

**In plain words:** Tells you the value of the Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity, with a weight that falls fast.

COBOL name: `rm_orthopoly_laguerre_l`. Float version: `rm_orthopoly_laguerre_l_f32`.

```cobol
CALL "rm_orthopoly_laguerre_l"
    USING BY VALUE N
          BY VALUE X
          BY REFERENCE OUT
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` of 0 or more for this family.

**Result:** The value, as a number of the same type as `x` (`f32` or `f64`).

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `x` is NaN or infinite.

### laguerre_l_with_derivative

**In plain words:** Tells you the value of the Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

COBOL name: `rm_orthopoly_laguerre_l_with_derivative`. Float version: `rm_orthopoly_laguerre_l_with_derivative_f32`.

```cobol
CALL "rm_orthopoly_laguerre_l_with_derivative"
    USING BY VALUE N
          BY VALUE X
          BY REFERENCE VALUE
          BY REFERENCE DERIVATIVE
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` of 0 or more for this family.

**Result:** A pair: the value and the slope, both of the same type as `x`.

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `x` is NaN or infinite.

### laguerre_l_all

**In plain words:** Fills a list with the values of the Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

COBOL name: `rm_orthopoly_laguerre_l_all`. Float version: `rm_orthopoly_laguerre_l_all_f32`.

```cobol
CALL "rm_orthopoly_laguerre_l_all"
    USING BY VALUE X
          BY REFERENCE OUT
          BY VALUE LEN
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`x`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`out`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

**It fails when:**

- `out` is empty.
- `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`).
- `x` is NaN or infinite.

### gen_laguerre_l

**In plain words:** Tells you the value of the generalized Laguerre polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range from 0 to infinity when you must tune the weight with `alpha`.

COBOL name: `rm_orthopoly_gen_laguerre_l`. Float version: `rm_orthopoly_gen_laguerre_l_f32`.

```cobol
CALL "rm_orthopoly_gen_laguerre_l"
    USING BY VALUE N
          BY VALUE ALPHA
          BY VALUE X
          BY REFERENCE OUT
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`alpha`**: the shape parameter. It is a number with no unit. It must be finite and greater than -1. The value 0 gives the plain Laguerre polynomial.
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` of 0 or more for this family.

**Result:** The value, as a number of the same type as `x` (`f32` or `f64`).

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `alpha` is NaN, infinite or outside its allowed range.
- `x` is NaN or infinite.

### gen_laguerre_l_with_derivative

**In plain words:** Tells you the value of the generalized Laguerre polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

COBOL name: `rm_orthopoly_gen_laguerre_l_with_derivative`. Float version: `rm_orthopoly_gen_laguerre_l_with_derivative_f32`.

```cobol
CALL "rm_orthopoly_gen_laguerre_l_with_derivative"
    USING BY VALUE N
          BY VALUE ALPHA
          BY VALUE X
          BY REFERENCE VALUE
          BY REFERENCE DERIVATIVE
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`alpha`**: the shape parameter. It is a number with no unit. It must be finite and greater than -1. The value 0 gives the plain Laguerre polynomial.
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` of 0 or more for this family.

**Result:** A pair: the value and the slope, both of the same type as `x`.

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `alpha` is NaN, infinite or outside its allowed range.
- `x` is NaN or infinite.

### gen_laguerre_l_all

**In plain words:** Fills a list with the values of the generalized Laguerre polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

COBOL name: `rm_orthopoly_gen_laguerre_l_all`. Float version: `rm_orthopoly_gen_laguerre_l_all_f32`.

```cobol
CALL "rm_orthopoly_gen_laguerre_l_all"
    USING BY VALUE ALPHA
          BY VALUE X
          BY REFERENCE OUT
          BY VALUE LEN
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`x`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`alpha`**: the shape parameter. It is a number with no unit. It must be finite and greater than -1. The value 0 gives the plain Laguerre polynomial.
- **`out`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

**It fails when:**

- `out` is empty.
- `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`).
- `alpha` is NaN, infinite or outside its allowed range.
- `x` is NaN or infinite.

### gegenbauer_c

**In plain words:** Tells you the value of the Gegenbauer polynomial of order `n` at the point `x`. Use it when you need one value, because it fits problems on the range -1 to 1 with a weight that you tune with `lambda`.

COBOL name: `rm_orthopoly_gegenbauer_c`. Float version: `rm_orthopoly_gegenbauer_c_f32`.

```cobol
CALL "rm_orthopoly_gegenbauer_c"
    USING BY VALUE N
          BY VALUE LAMBDA
          BY VALUE X
          BY REFERENCE OUT
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`lambda`**: the shape parameter. It is a number with no unit. It must be finite, greater than -1/2 and not 0.
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

**Result:** The value, as a number of the same type as `x` (`f32` or `f64`).

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `lambda` is NaN, infinite or outside its allowed range.
- `x` is NaN or infinite.

### gegenbauer_c_with_derivative

**In plain words:** Tells you the value of the Gegenbauer polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

COBOL name: `rm_orthopoly_gegenbauer_c_with_derivative`. Float version: `rm_orthopoly_gegenbauer_c_with_derivative_f32`.

```cobol
CALL "rm_orthopoly_gegenbauer_c_with_derivative"
    USING BY VALUE N
          BY VALUE LAMBDA
          BY VALUE X
          BY REFERENCE VALUE
          BY REFERENCE DERIVATIVE
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`lambda`**: the shape parameter. It is a number with no unit. It must be finite, greater than -1/2 and not 0.
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

**Result:** A pair: the value and the slope, both of the same type as `x`.

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `lambda` is NaN, infinite or outside its allowed range.
- `x` is NaN or infinite.

### gegenbauer_c_all

**In plain words:** Fills a list with the values of the Gegenbauer polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

COBOL name: `rm_orthopoly_gegenbauer_c_all`. Float version: `rm_orthopoly_gegenbauer_c_all_f32`.

```cobol
CALL "rm_orthopoly_gegenbauer_c_all"
    USING BY VALUE LAMBDA
          BY VALUE X
          BY REFERENCE OUT
          BY VALUE LEN
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`x`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`lambda`**: the shape parameter. It is a number with no unit. It must be finite, greater than -1/2 and not 0.
- **`out`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

**It fails when:**

- `out` is empty.
- `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`).
- `lambda` is NaN, infinite or outside its allowed range.
- `x` is NaN or infinite.

### jacobi_p

**In plain words:** Tells you the value of the Jacobi polynomial of order `n` at the point `x`. Use it when you need one value, because it is the general family on the range -1 to 1; the Legendre, Chebyshev and Gegenbauer families are special cases.

COBOL name: `rm_orthopoly_jacobi_p`. Float version: `rm_orthopoly_jacobi_p_f32`.

```cobol
CALL "rm_orthopoly_jacobi_p"
    USING BY VALUE N
          BY VALUE ALPHA
          BY VALUE BETA
          BY VALUE X
          BY REFERENCE OUT
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`alpha`**: the first shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`beta`**: the second shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

**Result:** The value, as a number of the same type as `x` (`f32` or `f64`).

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `alpha` is NaN, infinite or outside its allowed range.
- `beta` is NaN, infinite or outside its allowed range.
- `x` is NaN or infinite.

### jacobi_p_with_derivative

**In plain words:** Tells you the value of the Jacobi polynomial and its slope at the point `x`. Use it when you need both, for example to find where the polynomial crosses zero. It works at the ends of the range too.

COBOL name: `rm_orthopoly_jacobi_p_with_derivative`. Float version: `rm_orthopoly_jacobi_p_with_derivative_f32`.

```cobol
CALL "rm_orthopoly_jacobi_p_with_derivative"
    USING BY VALUE N
          BY VALUE ALPHA
          BY VALUE BETA
          BY VALUE X
          BY REFERENCE VALUE
          BY REFERENCE DERIVATIVE
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`n`**: the order of the polynomial. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).
- **`alpha`**: the first shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`beta`**: the second shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`x`**: the point where you want the value. It is a number with no unit. It must be finite (not NaN and not infinite). Most uses take `x` from -1 to 1 for this family.

**Result:** A pair: the value and the slope, both of the same type as `x`.

**It fails when:**

- `n` is above `MAX_ORDER` (1,048,576).
- `alpha` is NaN, infinite or outside its allowed range.
- `beta` is NaN, infinite or outside its allowed range.
- `x` is NaN or infinite.

### jacobi_p_all

**In plain words:** Fills a list with the values of the Jacobi polynomial for every order from 0 up to the length of the list minus one. All values are for the same point `x`. Use it when you need many orders at one point.

COBOL name: `rm_orthopoly_jacobi_p_all`. Float version: `rm_orthopoly_jacobi_p_all_f32`.

```cobol
CALL "rm_orthopoly_jacobi_p_all"
    USING BY VALUE ALPHA
          BY VALUE BETA
          BY VALUE X
          BY REFERENCE OUT
          BY VALUE LEN
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`x`**: the point where you want the values. It is a number with no unit. It must be finite (not NaN and not infinite).
- **`alpha`**: the first shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`beta`**: the second shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`out`**: the list (slice) that receives the values. The caller makes it. Its length is the number of orders. It must have 1 or more entries, and at most 1,048,577.

**Result:** Nothing. On success, `out[k]` holds the value for order `k`. On failure, `out` stays unchanged.

**It fails when:**

- `out` is empty.
- `out` has more than 1,048,577 entries (the order is above `MAX_ORDER`).
- `alpha` is NaN, infinite or outside its allowed range.
- `beta` is NaN, infinite or outside its allowed range.
- `x` is NaN or infinite.

### recurrence_coefficients

**In plain words:** Tells you the two numbers that link order `k` of a family to the next order, in the monic form. Use it when you build a Gauss rule for your own weight or check a family by hand.

COBOL name: `rm_orthopoly_recurrence_coefficients`. Float version: `rm_orthopoly_recurrence_coefficients_f32`.

```cobol
CALL "rm_orthopoly_recurrence_coefficients"
    USING BY VALUE FAMILY
          BY VALUE A
          BY VALUE B
          BY VALUE K
          BY REFERENCE ALPHA
          BY REFERENCE BETA
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`family`**: the family, as a `Family` value (for example `Family::Legendre` or `Family::Jacobi { alpha, beta }`). Its shape parameters have no unit. Laguerre and Jacobi need `alpha` and Jacobi needs `beta`, each finite and greater than -1. Gegenbauer needs `lambda`, finite, greater than -1/2 and not 0.
- **`k`**: the step. It is a whole number with no unit. It must be 0 or more and at most `MAX_ORDER` (1,048,576).

**Result:** A pair `(alpha, beta)` of numbers of the same type as the shape parameters of `family`.

**It fails when:**

- `k` is above `MAX_ORDER`.
- A shape parameter of `family` is NaN, infinite or outside its allowed range.

### recurrence_table

**In plain words:** Fills two lists with the recurrence coefficients of a family for many steps at once. Use it when you need the whole table, for example to feed `gauss_from_recurrence`.

COBOL name: `rm_orthopoly_recurrence_table`. Float version: `rm_orthopoly_recurrence_table_f32`.

```cobol
CALL "rm_orthopoly_recurrence_table"
    USING BY VALUE FAMILY
          BY VALUE A
          BY VALUE B
          BY REFERENCE ALPHA
          BY REFERENCE BETA
          BY VALUE LEN
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`family`**: the family, as a `Family` value (for example `Family::Legendre` or `Family::Jacobi { alpha, beta }`). Its shape parameters have no unit. Laguerre and Jacobi need `alpha` and Jacobi needs `beta`, each finite and greater than -1. Gegenbauer needs `lambda`, finite, greater than -1/2 and not 0.
- **`alpha`**: the list that receives the first number of each pair. It must have 1 or more entries, and at most 1,048,577.
- **`beta`**: the list that receives the second number of each pair. It must have the same length as `alpha`.

**Result:** Nothing. On success, `alpha[k]` and `beta[k]` hold the pair for step `k`.

**It fails when:**

- `alpha` is empty.
- `alpha` has more than 1,048,577 entries.
- `beta` and `alpha` have different lengths.
- A shape parameter of `family` is NaN, infinite or outside its allowed range.

### gauss_legendre

**In plain words:** Gives you the points and factors for a Gauss rule that integrates a smooth function over the range -1 to 1. Use it when you need an area under a curve and each computation of the curve is costly.

COBOL name: `rm_orthopoly_gauss_legendre`. Float version: `rm_orthopoly_gauss_legendre_f32`.

```cobol
CALL "rm_orthopoly_gauss_legendre"
    USING BY REFERENCE NODES
          BY REFERENCE WEIGHTS
          BY VALUE N
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

**It fails when:**

- `nodes` is empty.
- `nodes` has more than 1,048,576 entries.
- `weights` has a different length than `nodes`.
- The method does not converge.

### gauss_chebyshev_t

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is large near both ends. Use it when your integral has this kind of weight in it.

COBOL name: `rm_orthopoly_gauss_chebyshev_t`. Float version: `rm_orthopoly_gauss_chebyshev_t_f32`.

```cobol
CALL "rm_orthopoly_gauss_chebyshev_t"
    USING BY REFERENCE NODES
          BY REFERENCE WEIGHTS
          BY VALUE N
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

**It fails when:**

- `nodes` is empty.
- `nodes` has more than 1,048,576 entries.
- `weights` has a different length than `nodes`.

### gauss_chebyshev_u

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with the weight that is small near both ends. Use it when your integral has this kind of weight in it.

COBOL name: `rm_orthopoly_gauss_chebyshev_u`. Float version: `rm_orthopoly_gauss_chebyshev_u_f32`.

```cobol
CALL "rm_orthopoly_gauss_chebyshev_u"
    USING BY REFERENCE NODES
          BY REFERENCE WEIGHTS
          BY VALUE N
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

**It fails when:**

- `nodes` is empty.
- `nodes` has more than 1,048,576 entries.
- `weights` has a different length than `nodes`.

### gauss_lobatto_legendre

**In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses both ends of the range as nodes. Use it when your method needs the values at the ends, as in some solvers of differential equations.

COBOL name: `rm_orthopoly_gauss_lobatto_legendre`. Float version: `rm_orthopoly_gauss_lobatto_legendre_f32`.

```cobol
CALL "rm_orthopoly_gauss_lobatto_legendre"
    USING BY REFERENCE NODES
          BY REFERENCE WEIGHTS
          BY VALUE N
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576. It needs at least 2 nodes.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

**It fails when:**

- `nodes` is empty.
- `nodes` has more than 1,048,576 entries.
- `weights` has a different length than `nodes`.
- `nodes` has exactly 1 entry.
- The Newton steps do not converge in 64 steps. Then the outputs may be partly written.

### gauss_radau_legendre

**In plain words:** Gives you a Gauss rule on the range -1 to 1 that uses the left end, -1, as a node. Use it when your method needs the value at that end but not at the other.

COBOL name: `rm_orthopoly_gauss_radau_legendre`. Float version: `rm_orthopoly_gauss_radau_legendre_f32`.

```cobol
CALL "rm_orthopoly_gauss_radau_legendre"
    USING BY REFERENCE NODES
          BY REFERENCE WEIGHTS
          BY VALUE N
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576. One node is allowed.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

**It fails when:**

- `nodes` is empty.
- `nodes` has more than 1,048,576 entries.
- `weights` has a different length than `nodes`.
- The Newton steps do not converge in 64 steps. Then the outputs may be partly written.

### gauss_hermite

**In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with a bell-shaped weight (physicists' form). Use it when your integral has this kind of weight in it.

COBOL name: `rm_orthopoly_gauss_hermite`. Float version: `rm_orthopoly_gauss_hermite_f32`.

```cobol
CALL "rm_orthopoly_gauss_hermite"
    USING BY REFERENCE NODES
          BY REFERENCE WEIGHTS
          BY REFERENCE WORK
          BY VALUE N
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.
- **`work`**: scratch space that the function overwrites. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

**It fails when:**

- `nodes` is empty.
- `nodes` has more than 1,048,576 entries.
- `weights` or `work` has a different length than `nodes`.
- The method does not converge, or a node or weight cannot be stored as a number of the chosen type.

### gauss_hermite_e

**In plain words:** Gives you the points and factors for a Gauss rule on the whole number line, with the bell curve of statistics as the weight (probabilists' form). Use it when your integral has this kind of weight in it.

COBOL name: `rm_orthopoly_gauss_hermite_e`. Float version: `rm_orthopoly_gauss_hermite_e_f32`.

```cobol
CALL "rm_orthopoly_gauss_hermite_e"
    USING BY REFERENCE NODES
          BY REFERENCE WEIGHTS
          BY REFERENCE WORK
          BY VALUE N
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.
- **`work`**: scratch space that the function overwrites. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

**It fails when:**

- `nodes` is empty.
- `nodes` has more than 1,048,576 entries.
- `weights` or `work` has a different length than `nodes`.
- The method does not converge, or a node or weight cannot be stored as a number of the chosen type.

### gauss_laguerre

**In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that falls fast. Use it when your integral has this kind of weight in it.

COBOL name: `rm_orthopoly_gauss_laguerre`. Float version: `rm_orthopoly_gauss_laguerre_f32`.

```cobol
CALL "rm_orthopoly_gauss_laguerre"
    USING BY REFERENCE NODES
          BY REFERENCE WEIGHTS
          BY REFERENCE WORK
          BY VALUE N
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.
- **`work`**: scratch space that the function overwrites. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

**It fails when:**

- `nodes` is empty.
- `nodes` has more than 1,048,576 entries.
- `weights` or `work` has a different length than `nodes`.
- The method does not converge, or a node or weight cannot be stored as a number of the chosen type.

### gauss_gen_laguerre

**In plain words:** Gives you the points and factors for a Gauss rule on the range from 0 to infinity, with a weight that you tune with `alpha`. Use it when your integral has this kind of weight in it.

COBOL name: `rm_orthopoly_gauss_gen_laguerre`. Float version: `rm_orthopoly_gauss_gen_laguerre_f32`.

```cobol
CALL "rm_orthopoly_gauss_gen_laguerre"
    USING BY VALUE ALPHA
          BY REFERENCE NODES
          BY REFERENCE WEIGHTS
          BY REFERENCE WORK
          BY VALUE N
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`alpha`**: the shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.
- **`work`**: scratch space that the function overwrites. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

**It fails when:**

- `nodes` is empty.
- `nodes` has more than 1,048,576 entries.
- `weights` or `work` has a different length than `nodes`.
- `alpha` is NaN, infinite or outside its allowed range.
- The method does not converge, or a node or weight cannot be stored as a number of the chosen type.

### gauss_gegenbauer

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `lambda`. Use it when your integral has this kind of weight in it.

COBOL name: `rm_orthopoly_gauss_gegenbauer`. Float version: `rm_orthopoly_gauss_gegenbauer_f32`.

```cobol
CALL "rm_orthopoly_gauss_gegenbauer"
    USING BY VALUE LAMBDA
          BY REFERENCE NODES
          BY REFERENCE WEIGHTS
          BY REFERENCE WORK
          BY VALUE N
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`lambda`**: the shape parameter. It is a number with no unit. It must be finite, greater than -1/2 and not 0.
- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.
- **`work`**: scratch space that the function overwrites. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

**It fails when:**

- `nodes` is empty.
- `nodes` has more than 1,048,576 entries.
- `weights` or `work` has a different length than `nodes`.
- `lambda` is NaN, infinite or outside its allowed range.
- The method does not converge, or a node or weight cannot be stored as a number of the chosen type.

### gauss_jacobi

**In plain words:** Gives you the points and factors for a Gauss rule on the range -1 to 1, with a weight that you tune with `alpha` and `beta`. Use it when your integral has this kind of weight in it.

COBOL name: `rm_orthopoly_gauss_jacobi`. Float version: `rm_orthopoly_gauss_jacobi_f32`.

```cobol
CALL "rm_orthopoly_gauss_jacobi"
    USING BY VALUE ALPHA
          BY VALUE BETA
          BY REFERENCE NODES
          BY REFERENCE WEIGHTS
          BY REFERENCE WORK
          BY VALUE N
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`alpha`**: the first shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`beta`**: the second shape parameter. It is a number with no unit. It must be finite and greater than -1.
- **`nodes`**: the list that receives the nodes. The caller makes it. Its length is the number of nodes. It must have 1 or more entries, and at most 1,048,576.
- **`weights`**: the list that receives the weights. It must have the same length as `nodes`.
- **`work`**: scratch space that the function overwrites. It must have the same length as `nodes`.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

**It fails when:**

- `nodes` is empty.
- `nodes` has more than 1,048,576 entries.
- `weights` or `work` has a different length than `nodes`.
- `alpha` or `beta` is NaN, infinite or outside its allowed range.
- The method does not converge, or a node or weight cannot be stored as a number of the chosen type.

### gauss_from_recurrence

**In plain words:** Gives you a Gauss rule for your own weight, when you know its recurrence coefficients. Use it when no ready function fits your weight.

COBOL name: `rm_orthopoly_gauss_from_recurrence`. Float version: `rm_orthopoly_gauss_from_recurrence_f32`.

```cobol
CALL "rm_orthopoly_gauss_from_recurrence"
    USING BY REFERENCE ALPHA
          BY REFERENCE BETA
          BY REFERENCE NODES
          BY REFERENCE WEIGHTS
          BY REFERENCE WORK
          BY VALUE N
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`alpha`**: the first number of each recurrence pair. It has the unit of your variable. Each entry must be finite.
- **`beta`**: the second number of each recurrence pair. Entry 0 is the total mass; it sets the unit of the weights. Each entry must be finite and greater than 0. Give the monic form, not the orthonormal form.
- **`nodes`**, **`weights`** and **`work`**: lists that the caller makes. All five lists must have the same length, from 1 to 1,048,576. The nodes come out sorted.

**Result:** Nothing. On success, `nodes` and `weights` hold the rule.

**It fails when:**

- `alpha` (the first list) is empty.
- The length is above 1,048,576.
- The five lists have different lengths.
- An entry of `alpha` is NaN or infinite, or an entry of `beta` is NaN, infinite or not above 0.
- The method uses more than 30 times the length of QL sweeps, a value overflows, or a node or weight cannot be stored.

### chebyshev_series

**In plain words:** Tells you the value at `x` of a sum of Chebyshev polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

COBOL name: `rm_orthopoly_chebyshev_series`. Float version: `rm_orthopoly_chebyshev_series_f32`.

```cobol
CALL "rm_orthopoly_chebyshev_series"
    USING BY REFERENCE COEFFS
          BY VALUE LEN
          BY VALUE X
          BY REFERENCE OUT
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`coeffs`**: the factor of each polynomial; entry `k` goes with order `k`. They have the unit of the curve. It must have 1 or more entries. Each entry must be finite.
- **`x`**: the point. It has no unit. It must be finite. The accuracy limits hold for `x` from -1 to 1.

**Result:** The value of the sum, as a number of the same type as `x`.

**It fails when:**

- `coeffs` is empty.
- `coeffs` has more than 1,048,577 entries.
- An entry of `coeffs` is NaN or infinite.
- `x` is NaN or infinite.

### legendre_series

**In plain words:** Tells you the value at `x` of a sum of Legendre polynomials, when you know the factor of each one. Use it when you fitted a curve with this family and now need its value at a point.

COBOL name: `rm_orthopoly_legendre_series`. Float version: `rm_orthopoly_legendre_series_f32`.

```cobol
CALL "rm_orthopoly_legendre_series"
    USING BY REFERENCE COEFFS
          BY VALUE LEN
          BY VALUE X
          BY REFERENCE OUT
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`coeffs`**: the factor of each polynomial; entry `k` goes with order `k`. They have the unit of the curve. It must have 1 or more entries. Each entry must be finite.
- **`x`**: the point. It has no unit. It must be finite. The accuracy limits hold for `x` from -1 to 1.

**Result:** The value of the sum, as a number of the same type as `x`.

**It fails when:**

- `coeffs` is empty.
- `coeffs` has more than 1,048,577 entries.
- An entry of `coeffs` is NaN or infinite.
- `x` is NaN or infinite.

### stieltjes

**In plain words:** Finds the recurrence coefficients of a list of weighted points. Use it when you have measured points with masses and want the polynomials that fit them.

COBOL name: `rm_orthopoly_stieltjes`. Float version: `rm_orthopoly_stieltjes_f32`.

```cobol
CALL "rm_orthopoly_stieltjes"
    USING BY REFERENCE NODES
          BY REFERENCE WEIGHTS
          BY VALUE N
          BY REFERENCE ALPHA
          BY REFERENCE BETA
          BY VALUE M
          BY REFERENCE WORK
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`nodes`**: the points, `N` of them, in the unit of your variable. Each must be finite. `N` is from 1 to 1,048,576.
- **`weights`**: the mass of each point, `N` of them. Each must be finite and greater than 0.
- **`alpha`** and **`beta`**: lists that receive the coefficients. They must have the same length, from 1 up to `N`.
- **`work`**: scratch space of exactly 2 times `N` entries.

**Result:** Nothing. On success, `alpha` and `beta` hold the coefficients. `beta[0]` is the total mass.

**It fails when:**

- `nodes` is empty.
- `nodes` has more than 1,048,576 entries.
- `weights`, `alpha`, `beta` or `work` has a wrong length.
- A node is NaN or infinite, or a weight is NaN, infinite or not above 0.
- A residual norm is not above 0 or is not finite. This happens when there are too few different points.

### lanczos

**In plain words:** Finds the recurrence coefficients of a list of weighted points, with a method that stays accurate when `stieltjes` loses digits. Use it for larger lists.

COBOL name: `rm_orthopoly_lanczos`. Float version: `rm_orthopoly_lanczos_f32`.

```cobol
CALL "rm_orthopoly_lanczos"
    USING BY REFERENCE NODES
          BY REFERENCE WEIGHTS
          BY VALUE N
          BY REFERENCE ALPHA
          BY REFERENCE BETA
          BY VALUE M
          BY REFERENCE WORK
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`nodes`**: the points, `N` of them, in the unit of your variable. Each must be finite. `N` is from 1 to 1,048,576.
- **`weights`**: the mass of each point, `N` of them. Each must be finite and greater than 0.
- **`alpha`** and **`beta`**: lists that receive the coefficients. They must have the same length, from 1 up to `N`.
- **`work`**: scratch space of exactly 2 times `N` entries.

**Result:** Nothing. On success, `alpha` and `beta` hold the coefficients. `beta[0]` is the total mass.

**It fails when:**

- `nodes` is empty.
- `nodes` has more than 1,048,576 entries.
- `weights`, `alpha`, `beta` or `work` has a wrong length.
- A node is NaN or infinite, or a weight is NaN, infinite or not above 0.

### Family::check

**In plain words:** Tells you if the shape parameters of a family are allowed. Use it before you build a rule.

COBOL name: `rm_orthopoly_family_check`. Float version: `rm_orthopoly_family_check_f32`.

```cobol
CALL "rm_orthopoly_family_check"
    USING BY VALUE FAMILY
          BY VALUE A
          BY VALUE B
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`self`**: the family. Shape parameters have no unit. Laguerre and Jacobi need `alpha` greater than -1, and Jacobi needs `beta` greater than -1. Gegenbauer needs `lambda` greater than -1/2 and not 0. All must be finite.

**Result:** Nothing on success.

**It fails when:**

- A shape parameter is NaN, infinite or outside its allowed range.

### Family::support

**In plain words:** Tells you the range where the weight of the family lives. Use it to know where the nodes of a rule will fall.

COBOL name: `rm_orthopoly_family_support`. Float version: `rm_orthopoly_family_support_f32`.

```cobol
CALL "rm_orthopoly_family_support"
    USING BY VALUE FAMILY
          BY VALUE A
          BY VALUE B
          BY REFERENCE LO
          BY REFERENCE HI
    RETURNING RC
END-CALL
```

**Inputs:**

- **`self`**: the family.

**Result:** A pair with the low end and the high end of the range. An end can be infinite.

**It fails when:**

- It does not fail. It does not check the parameters.

### Family::is_symmetric

**In plain words:** Tells you if the polynomials of the family are mirror images about zero. Use it to know if the nodes of a rule come in pairs of equal size and opposite sign.

COBOL name: `rm_orthopoly_family_is_symmetric`. Float version: `rm_orthopoly_family_is_symmetric_f32`.

```cobol
CALL "rm_orthopoly_family_is_symmetric"
    USING BY VALUE FAMILY
          BY VALUE A
          BY VALUE B
          BY REFERENCE OUT
    RETURNING RC
END-CALL
```

**Inputs:**

- **`self`**: the family.

**Result:** `true` or `false`.

**It fails when:**

- It does not fail.

### chebyshev_t_propagate

**In plain words:** Tells you the value of `chebyshev_t` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

COBOL name: `rm_orthopoly_chebyshev_t_propagate`. Float version: `rm_orthopoly_chebyshev_t_propagate_f32`.

```cobol
CALL "rm_orthopoly_chebyshev_t_propagate"
    USING BY VALUE N
          BY REFERENCE VALUE
          BY REFERENCE STD-DEV
          BY REFERENCE CORR
          BY REFERENCE OUT-VALUE
          BY REFERENCE OUT-STD-DEV
          BY REFERENCE OUT-NOTE
          BY REFERENCE OUT-GRAD
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value with its standard deviation and an optional warning, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

### chebyshev_t_with_derivative_propagate

**In plain words:** Tells you the value and the slope of `chebyshev_t_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

COBOL name: `rm_orthopoly_chebyshev_t_with_derivative_propagate`. Float version: `rm_orthopoly_chebyshev_t_with_derivative_propagate_f32`.

```cobol
CALL "rm_orthopoly_chebyshev_t_with_derivative_propagate"
    USING BY VALUE N
          BY REFERENCE VALUE
          BY REFERENCE STD-DEV
          BY REFERENCE CORR
          BY REFERENCE OUT-VALUE
          BY REFERENCE OUT-STD-DEV
          BY REFERENCE OUT-NOTE
          BY REFERENCE OUT-GRAD
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

### chebyshev_u_propagate

**In plain words:** Tells you the value of `chebyshev_u` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

COBOL name: `rm_orthopoly_chebyshev_u_propagate`. Float version: `rm_orthopoly_chebyshev_u_propagate_f32`.

```cobol
CALL "rm_orthopoly_chebyshev_u_propagate"
    USING BY VALUE N
          BY REFERENCE VALUE
          BY REFERENCE STD-DEV
          BY REFERENCE CORR
          BY REFERENCE OUT-VALUE
          BY REFERENCE OUT-STD-DEV
          BY REFERENCE OUT-NOTE
          BY REFERENCE OUT-GRAD
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value with its standard deviation and an optional warning, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

### chebyshev_u_with_derivative_propagate

**In plain words:** Tells you the value and the slope of `chebyshev_u_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

COBOL name: `rm_orthopoly_chebyshev_u_with_derivative_propagate`. Float version: `rm_orthopoly_chebyshev_u_with_derivative_propagate_f32`.

```cobol
CALL "rm_orthopoly_chebyshev_u_with_derivative_propagate"
    USING BY VALUE N
          BY REFERENCE VALUE
          BY REFERENCE STD-DEV
          BY REFERENCE CORR
          BY REFERENCE OUT-VALUE
          BY REFERENCE OUT-STD-DEV
          BY REFERENCE OUT-NOTE
          BY REFERENCE OUT-GRAD
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

### gegenbauer_c_propagate

**In plain words:** Tells you the value of `gegenbauer_c` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

COBOL name: `rm_orthopoly_gegenbauer_c_propagate`. Float version: `rm_orthopoly_gegenbauer_c_propagate_f32`.

```cobol
CALL "rm_orthopoly_gegenbauer_c_propagate"
    USING BY VALUE N
          BY REFERENCE VALUE
          BY REFERENCE STD-DEV
          BY REFERENCE CORR
          BY REFERENCE OUT-VALUE
          BY REFERENCE OUT-STD-DEV
          BY REFERENCE OUT-NOTE
          BY REFERENCE OUT-GRAD
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`lambda`**: the parameter of the Gegenbauer family. It must be above -0.5 and not 0; give its standard deviation too.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value with its standard deviation and an optional warning, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

### gegenbauer_c_with_derivative_propagate

**In plain words:** Tells you the value and the slope of `gegenbauer_c_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

COBOL name: `rm_orthopoly_gegenbauer_c_with_derivative_propagate`. Float version: `rm_orthopoly_gegenbauer_c_with_derivative_propagate_f32`.

```cobol
CALL "rm_orthopoly_gegenbauer_c_with_derivative_propagate"
    USING BY VALUE N
          BY REFERENCE VALUE
          BY REFERENCE STD-DEV
          BY REFERENCE CORR
          BY REFERENCE OUT-VALUE
          BY REFERENCE OUT-STD-DEV
          BY REFERENCE OUT-NOTE
          BY REFERENCE OUT-GRAD
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`lambda`**: the parameter of the Gegenbauer family. It must be above -0.5 and not 0; give its standard deviation too.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

### hermite_h_propagate

**In plain words:** Tells you the value of `hermite_h` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

COBOL name: `rm_orthopoly_hermite_h_propagate`. Float version: `rm_orthopoly_hermite_h_propagate_f32`.

```cobol
CALL "rm_orthopoly_hermite_h_propagate"
    USING BY VALUE N
          BY REFERENCE VALUE
          BY REFERENCE STD-DEV
          BY REFERENCE CORR
          BY REFERENCE OUT-VALUE
          BY REFERENCE OUT-STD-DEV
          BY REFERENCE OUT-NOTE
          BY REFERENCE OUT-GRAD
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value with its standard deviation and an optional warning, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

### hermite_h_with_derivative_propagate

**In plain words:** Tells you the value and the slope of `hermite_h_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

COBOL name: `rm_orthopoly_hermite_h_with_derivative_propagate`. Float version: `rm_orthopoly_hermite_h_with_derivative_propagate_f32`.

```cobol
CALL "rm_orthopoly_hermite_h_with_derivative_propagate"
    USING BY VALUE N
          BY REFERENCE VALUE
          BY REFERENCE STD-DEV
          BY REFERENCE CORR
          BY REFERENCE OUT-VALUE
          BY REFERENCE OUT-STD-DEV
          BY REFERENCE OUT-NOTE
          BY REFERENCE OUT-GRAD
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

### hermite_he_propagate

**In plain words:** Tells you the value of `hermite_he` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

COBOL name: `rm_orthopoly_hermite_he_propagate`. Float version: `rm_orthopoly_hermite_he_propagate_f32`.

```cobol
CALL "rm_orthopoly_hermite_he_propagate"
    USING BY VALUE N
          BY REFERENCE VALUE
          BY REFERENCE STD-DEV
          BY REFERENCE CORR
          BY REFERENCE OUT-VALUE
          BY REFERENCE OUT-STD-DEV
          BY REFERENCE OUT-NOTE
          BY REFERENCE OUT-GRAD
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value with its standard deviation and an optional warning, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

### hermite_he_with_derivative_propagate

**In plain words:** Tells you the value and the slope of `hermite_he_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

COBOL name: `rm_orthopoly_hermite_he_with_derivative_propagate`. Float version: `rm_orthopoly_hermite_he_with_derivative_propagate_f32`.

```cobol
CALL "rm_orthopoly_hermite_he_with_derivative_propagate"
    USING BY VALUE N
          BY REFERENCE VALUE
          BY REFERENCE STD-DEV
          BY REFERENCE CORR
          BY REFERENCE OUT-VALUE
          BY REFERENCE OUT-STD-DEV
          BY REFERENCE OUT-NOTE
          BY REFERENCE OUT-GRAD
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

### jacobi_p_propagate

**In plain words:** Tells you the value of `jacobi_p` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

COBOL name: `rm_orthopoly_jacobi_p_propagate`. Float version: `rm_orthopoly_jacobi_p_propagate_f32`.

```cobol
CALL "rm_orthopoly_jacobi_p_propagate"
    USING BY VALUE N
          BY REFERENCE VALUE
          BY REFERENCE STD-DEV
          BY REFERENCE CORR
          BY REFERENCE OUT-VALUE
          BY REFERENCE OUT-STD-DEV
          BY REFERENCE OUT-NOTE
          BY REFERENCE OUT-GRAD
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`alpha`**: the parameter of the family. It must be above -1; give its standard deviation too.
- **`beta`**: the second parameter of the Jacobi family. It must be above -1; give its standard deviation too.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value with its standard deviation and an optional warning, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

### jacobi_p_with_derivative_propagate

**In plain words:** Tells you the value and the slope of `jacobi_p_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

COBOL name: `rm_orthopoly_jacobi_p_with_derivative_propagate`. Float version: `rm_orthopoly_jacobi_p_with_derivative_propagate_f32`.

```cobol
CALL "rm_orthopoly_jacobi_p_with_derivative_propagate"
    USING BY VALUE N
          BY REFERENCE VALUE
          BY REFERENCE STD-DEV
          BY REFERENCE CORR
          BY REFERENCE OUT-VALUE
          BY REFERENCE OUT-STD-DEV
          BY REFERENCE OUT-NOTE
          BY REFERENCE OUT-GRAD
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`alpha`**: the parameter of the family. It must be above -1; give its standard deviation too.
- **`beta`**: the second parameter of the Jacobi family. It must be above -1; give its standard deviation too.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

### laguerre_l_propagate

**In plain words:** Tells you the value of `laguerre_l` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

COBOL name: `rm_orthopoly_laguerre_l_propagate`. Float version: `rm_orthopoly_laguerre_l_propagate_f32`.

```cobol
CALL "rm_orthopoly_laguerre_l_propagate"
    USING BY VALUE N
          BY REFERENCE VALUE
          BY REFERENCE STD-DEV
          BY REFERENCE CORR
          BY REFERENCE OUT-VALUE
          BY REFERENCE OUT-STD-DEV
          BY REFERENCE OUT-NOTE
          BY REFERENCE OUT-GRAD
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value with its standard deviation and an optional warning, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

### laguerre_l_with_derivative_propagate

**In plain words:** Tells you the value and the slope of `laguerre_l_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

COBOL name: `rm_orthopoly_laguerre_l_with_derivative_propagate`. Float version: `rm_orthopoly_laguerre_l_with_derivative_propagate_f32`.

```cobol
CALL "rm_orthopoly_laguerre_l_with_derivative_propagate"
    USING BY VALUE N
          BY REFERENCE VALUE
          BY REFERENCE STD-DEV
          BY REFERENCE CORR
          BY REFERENCE OUT-VALUE
          BY REFERENCE OUT-STD-DEV
          BY REFERENCE OUT-NOTE
          BY REFERENCE OUT-GRAD
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

### gen_laguerre_l_propagate

**In plain words:** Tells you the value of `gen_laguerre_l` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

COBOL name: `rm_orthopoly_gen_laguerre_l_propagate`. Float version: `rm_orthopoly_gen_laguerre_l_propagate_f32`.

```cobol
CALL "rm_orthopoly_gen_laguerre_l_propagate"
    USING BY VALUE N
          BY REFERENCE VALUE
          BY REFERENCE STD-DEV
          BY REFERENCE CORR
          BY REFERENCE OUT-VALUE
          BY REFERENCE OUT-STD-DEV
          BY REFERENCE OUT-NOTE
          BY REFERENCE OUT-GRAD
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`alpha`**: the parameter of the family. It must be above -1; give its standard deviation too.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value with its standard deviation and an optional warning, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

### gen_laguerre_l_with_derivative_propagate

**In plain words:** Tells you the value and the slope of `gen_laguerre_l_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

COBOL name: `rm_orthopoly_gen_laguerre_l_with_derivative_propagate`. Float version: `rm_orthopoly_gen_laguerre_l_with_derivative_propagate_f32`.

```cobol
CALL "rm_orthopoly_gen_laguerre_l_with_derivative_propagate"
    USING BY VALUE N
          BY REFERENCE VALUE
          BY REFERENCE STD-DEV
          BY REFERENCE CORR
          BY REFERENCE OUT-VALUE
          BY REFERENCE OUT-STD-DEV
          BY REFERENCE OUT-NOTE
          BY REFERENCE OUT-GRAD
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`alpha`**: the parameter of the family. It must be above -1; give its standard deviation too.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

### legendre_p_propagate

**In plain words:** Tells you the value of `legendre_p` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

COBOL name: `rm_orthopoly_legendre_p_propagate`. Float version: `rm_orthopoly_legendre_p_propagate_f32`.

```cobol
CALL "rm_orthopoly_legendre_p_propagate"
    USING BY VALUE N
          BY REFERENCE VALUE
          BY REFERENCE STD-DEV
          BY REFERENCE CORR
          BY REFERENCE OUT-VALUE
          BY REFERENCE OUT-STD-DEV
          BY REFERENCE OUT-NOTE
          BY REFERENCE OUT-GRAD
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value with its standard deviation and an optional warning, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

### legendre_p_with_derivative_propagate

**In plain words:** Tells you the value and the slope of `legendre_p_with_derivative` with the uncertainty of the result and the full gradient. Use it when your inputs are correlated or when you need the partial derivatives.

COBOL name: `rm_orthopoly_legendre_p_with_derivative_propagate`. Float version: `rm_orthopoly_legendre_p_with_derivative_propagate_f32`.

```cobol
CALL "rm_orthopoly_legendre_p_with_derivative_propagate"
    USING BY VALUE N
          BY REFERENCE VALUE
          BY REFERENCE STD-DEV
          BY REFERENCE CORR
          BY REFERENCE OUT-VALUE
          BY REFERENCE OUT-STD-DEV
          BY REFERENCE OUT-NOTE
          BY REFERENCE OUT-GRAD
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:**

- **`n`**: the order of the polynomial, a whole number from 0 to `MAX_ORDER`. It stays exact.
- **`x`**: the point where you want the value. It is a number with no unit; give its standard deviation in the same unit.
- **`std_devs`**: the standard deviation of each real input, at least 0.
- **`corr`**: the correlation matrix, or none for independent inputs.

**Result:** The result holds the value and the slope, each with its standard deviation and an optional warning, or a reason when it is unavailable, and the gradient with one partial derivative for every input.

**It fails when:**

- The plain call refuses its input, for example when `n` is above `MAX_ORDER`.
- A standard deviation is negative, infinite or NaN, or the correlation matrix is not valid.
- Every output is unavailable because the recurrence overflowed.

### version

**In plain words:** Tells you the version text of the library. Use it to log which build you call.

COBOL name: `rm_orthopoly_version`. It has no float version and no status return.

```cobol
CALL "rm_orthopoly_version" RETURNING VERSION-PTR END-CALL
```

**Inputs:** none.

**Result:** A pointer to a static C string that ends with a zero byte. Do not free it.

**It fails when:** never.

### max_order

**In plain words:** Tells you the largest order that the library accepts (1,048,576). Use it to check an order before a call.

COBOL name: `rm_orthopoly_max_order`. It has no float version and no status return.

```cobol
CALL "rm_orthopoly_max_order" RETURNING MAX-N END-CALL
```

**Inputs:** none.

**Result:** The limit as `BINARY-DOUBLE UNSIGNED`.

**It fails when:** never.

### Associated Legendre functions, spherical harmonics and Zernike polynomials
**In plain words:** Tells you the value of an associated Legendre function, a spherical harmonic or a Zernike polynomial, with derivatives, wavefront sums and fits where the library has them. Call each one directly with `CALL`; these calls need no wrapper.
COBOL names: `rm_orthopoly_assoc_legendre_p`, `rm_orthopoly_assoc_legendre_p_all`, `rm_orthopoly_assoc_legendre_p_all_f32`, `rm_orthopoly_assoc_legendre_p_f32`, `rm_orthopoly_assoc_legendre_p_orthonormal`, `rm_orthopoly_assoc_legendre_p_orthonormal_all`, `rm_orthopoly_assoc_legendre_p_orthonormal_all_f32`, `rm_orthopoly_assoc_legendre_p_orthonormal_f32`, `rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta`, `rm_orthopoly_assoc_legendre_p_orthonormal_with_dtheta_f32`, `rm_orthopoly_assoc_legendre_p_schmidt`, `rm_orthopoly_assoc_legendre_p_schmidt_all`, `rm_orthopoly_assoc_legendre_p_schmidt_all_f32`, `rm_orthopoly_assoc_legendre_p_schmidt_f32`, `rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta`, `rm_orthopoly_assoc_legendre_p_schmidt_with_dtheta_f32`, `rm_orthopoly_assoc_legendre_p_with_dtheta`, `rm_orthopoly_assoc_legendre_p_with_dtheta_f32`, `rm_orthopoly_complex_spherical_harmonic`, `rm_orthopoly_complex_spherical_harmonic_f32`, `rm_orthopoly_real_spherical_harmonic`, `rm_orthopoly_real_spherical_harmonic_f32`, `rm_orthopoly_zernike`, `rm_orthopoly_zernike_f32`, `rm_orthopoly_zernike_fit`, `rm_orthopoly_zernike_fit_f32`, `rm_orthopoly_zernike_fit_work_len`, `rm_orthopoly_zernike_nm_to_noll`, `rm_orthopoly_zernike_nm_to_osa`, `rm_orthopoly_zernike_noll_to_nm`, `rm_orthopoly_zernike_osa_to_nm`, `rm_orthopoly_zernike_radial`, `rm_orthopoly_zernike_radial_f32`, `rm_orthopoly_zernike_radial_with_derivative`, `rm_orthopoly_zernike_radial_with_derivative_f32`, `rm_orthopoly_zernike_rms`, `rm_orthopoly_zernike_rms_f32`, `rm_orthopoly_zernike_rms_total`, `rm_orthopoly_zernike_rms_total_f32`, `rm_orthopoly_zernike_wavefront`, `rm_orthopoly_zernike_wavefront_f32`, `rm_orthopoly_zernike_wavefront_with_gradient`, `rm_orthopoly_zernike_wavefront_with_gradient_f32`, `rm_orthopoly_zernike_with_gradient`, `rm_orthopoly_zernike_with_gradient_f32`. Each name with `_f32` is the float version of the name before it.
```cobol
CALL "rm_orthopoly_zernike_radial"
    USING BY VALUE N
          BY VALUE M
          BY VALUE RHO
          BY REFERENCE OUT-VALUE
          BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```
**Inputs:** whole numbers `n`, `l` and `lmax` are `BINARY-DOUBLE UNSIGNED`; `m` is `BINARY-DOUBLE SIGNED`; `phase` (0 Condon-Shortley, 1 omitted), `norm` (0 unit, 1 orthonormal) and `order` (0 OSA, 1 Noll) are `BINARY-LONG`. Real inputs have no unit; `theta` and `phi` are in radians and `rho` is from 0 to 1. Arrays of coefficients, points and results are passed by reference with their length.
**Result:** The status is the return value (0 means success). Results are written through the pointers you pass. The tests of `cobol/tests/test_special.cob` check `zernike_radial` against its closed form and its answer to an invalid input; the gate runs them and the other calls have the arguments of `capi/include/ricemath_orthopoly.h`.
**It fails when:**
- `m` is above `l`, or `n - |m|` is odd, or `rho` is not from 0 to 1 (status 1).
- A buffer is shorter than the call needs (status 3).
### recurrence_coefficients_u

**In plain words:** Tells you the two recurrence numbers `alpha_k` and `beta_k` of `recurrence_coefficients` for family parameters with an uncertainty, together with the uncertainty of each result. Use it when a parameter of the family is a measured number.

In COBOL the call `rm_orthopoly_recurrence_coefficients_propagate` serves this function. The C calls `rm_orthopoly_recurrence_coefficients_u` and `rm_orthopoly_recurrence_coefficients_f32_u` pass a structure by value, so COBOL uses the `_propagate` call.

### recurrence_coefficients_propagate

**In plain words:** Tells you `alpha_k` and `beta_k` with their uncertainty and the full gradient. Use it when the two family parameters are correlated or when you need the partial derivatives.

Float version: `rm_orthopoly_recurrence_coefficients_propagate_f32`. The entry name is `RM-U-RECURRENCE-COEFFICIENTS-PROPAGATE` in `copy/rm-uncertain.cpy`.

```cobol
CALL "rm_orthopoly_recurrence_coefficients_propagate"
    USING BY VALUE FAM BY VALUE K BY REFERENCE VALS BY REFERENCE DEVS BY VALUE 0
          BY REFERENCE OUT-VALUES BY REFERENCE OUT-SDS BY REFERENCE OUT-NOTES
          BY REFERENCE OUT-GRADS BY REFERENCE ERR-AREA
    RETURNING RC
END-CALL
```

**Inputs:** `FAM` is the family number (5 Laguerre, 6 Gegenbauer, 7 Jacobi, or one of 0 to 4). `K` is the step. `VALS` and `DEVS` hold two `COMP-2` items each: `a` and `b`, and their standard deviations (a parameter the family does not use is exact). The correlation is `BY VALUE 0` for independent inputs.

**Result:** `OUT-VALUES(1)` and `OUT-VALUES(2)` are alpha and beta, with `OUT-SDS` and `OUT-NOTES`. `OUT-GRADS` holds four `COMP-2` items: the partial derivatives of alpha over `a` and `b`, then of beta. `RC` is 10 for a negative or non-finite standard deviation, 11 for a bad correlation and 9 for an unknown family. The test `tests/test_recurrence_uncertain.cob` replays every recurrence row of `tests/data/uncertain_reference.tsv` and one invalid input.


## Functions of the C library that this page does not list

Not in this language: chebyshev_t_u, chebyshev_t_with_derivative_u, chebyshev_u_u, chebyshev_u_with_derivative_u, gegenbauer_c_u, gegenbauer_c_with_derivative_u, gen_laguerre_l_u, gen_laguerre_l_with_derivative_u, hermite_h_u, hermite_h_with_derivative_u, hermite_he_u, hermite_he_with_derivative_u, jacobi_p_u, jacobi_p_with_derivative_u, laguerre_l_u, laguerre_l_with_derivative_u, legendre_p_u, legendre_p_with_derivative_u.
Each has a float twin with `_f32` before `_u`. These calls pass a structure by value, which `CALL` cannot do. Use the `_propagate` call of the same function.

## Release notes

Version 0.1.2 adds the COBOL page, the error example, and tests of the series, recurrence and Gauss-from-recurrence calls.

## Source

The source folder is [cobol](https://github.com/ricemath/ricemath-orthopoly/tree/main/cobol).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-orthopoly/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
