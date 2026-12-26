# Methods of src/family.rs

What the code does, for each public function that is not a same-as form. Checked by `tools/bibliography.py --check`.

## Family

The enum `Family<T>` has eight variants (Legendre, ChebyshevT, ChebyshevU, HermiteH, HermiteHe, Laguerre{alpha}, Gegenbauer{lambda}, Jacobi{alpha,beta}). The three methods below read it. The parameter ranges and supports follow DLMF Table 18.3.1.

## Family::check

**Calculates:** whether the parameters of the family are allowed.

**Rule:** Laguerre needs `alpha` finite and `alpha > -1`; Gegenbauer needs `lambda` finite, `lambda > -1/2` and `lambda != 0`; Jacobi needs `alpha` and `beta` finite and each above -1; every other variant has no parameter and always passes.

**Steps:** a `match` on the variant; the test `check_above` rejects NaN, infinity and values at or below the bound; the Gegenbauer case then rejects `lambda == 0`.

**Errors:** `Error::InvalidInput` with the name `alpha`, `beta` or `lambda` and the reason text.

**Source:** this is a definition of the accepted range, taken from DLMF Table 18.3.1 (read 2026-11-29); the case `lambda = 0` is excluded because the code's recurrence for `C_n^(0)` is not defined (the normalisation of Table 18.3.1 divides by `lambda`).

## Family::support

**Calculates:** the interval `(low, high)` on which the weight of the family is positive.

**Rule:** Hermite (both forms): `(-inf, +inf)`; Laguerre: `(0, +inf)`; all others: `(-1, 1)`.

**Steps:** a `match` on the variant; no calculation.

**Errors:** none.

**Source:** a definition from DLMF Table 18.3.1 (read 2026-11-29).

## Family::is_symmetric

**Calculates:** whether the weight is an even function of `x`, so that `p_n(-x) = (-1)^n p_n(x)`.

**Rule:** false for Laguerre; for Jacobi true exactly when `alpha == beta`; true for all other variants.

**Steps:** a `match` on the variant and one float comparison.

**Errors:** none.

**Source:** a definition read from the weights of DLMF Table 18.3.1 (read 2026-11-29).
