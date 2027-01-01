# Exact numbers in orthopoly

An exact number has no measurement in it: an integer, a fraction of two integers in a formula, a number that a standard defines, a mathematical constant. It is rounded to the float type one time only.

## Rule

- a. A fraction is two integers and one division in the float type (`1.0 / 3.0`), never `0.3333333333333333`.
- b. Combine exact factors before the rounding: (2/3) * (9/4) is the one fraction 3/2.
- c. Fewest roundings: for 1/q divide by the integer (`x / 3.0`); else multiply by one constant.
- d. An integer exponent is a product or `powi`; 1/2 is `sqrt`, 1/3 is `cbrt`; another fixed p/q is `pow` with one constant.
- e. A mathematical constant comes from `core::f64::consts` (or `f32`), or it is one constant with 17 significant digits and its exact formula in a comment. A number that a standard defines has all its digits.
- f. A power of ten is `1eN` with N of 0 or more; never a negative power of ten: divide (`x / 1e7`).
- g. A measured, fitted or chosen number is not exact: it is written as the source prints it, with the mark `cited`.

## Marks

- `// cited: <source>` on the line (rule g).
- `// cited-begin: <source>` ... `// cited-end` for a block of lines.
- `// exact-ok: <reason>` on the line: only a tolerance or a limit of an algorithm.
- `// exact-ok-begin: <reason>` ... `// exact-ok-end`: only a table of constants of rule e.

A mark with no text after the colon stops the check. The check is `tools/check_exact_numbers.py`; the files it reads are in `tools/exact_scope.txt`.

## Scope

27 files are in the scope. Files in a folder `generated` are not.

Source files that are not in the scope (for a later task):

| File | Refused literals |
| --- | --- |
| src/uncertain.rs | 1 |
