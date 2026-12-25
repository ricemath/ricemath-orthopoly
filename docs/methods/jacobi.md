# Methods of src/jacobi.rs

What the code does, for each public function that is not a same-as form. Checked by `tools/bibliography.py --check`.

## jacobi_p

**Calculates:** the Jacobi polynomial `P_n^(alpha,beta)(x)` (argument order `n, alpha, beta, x`) of order `n` at the point `x` (no unit; `x` is a plain number).

**Equation:** `p_{k+1} = (a_k x + b_k) p_k - c_k p_{k-1}`, `p_{-1} = 0`, `p_0 = 1`, with for `k = 0`: `a_0 = (alpha+beta+2)/2`, `b_0 = (alpha-beta)/2`, `c_0 = 0`; for `k >= 1` with `s = 2k+alpha+beta` and `den = 2(k+1)(k+alpha+beta+1)`: `a_k = (s+1)(s+2)/den`, `b_k = (s+1)(alpha^2-beta^2)/(den s)`, `c_k = 2(k+alpha)(k+beta)(s+2)/(den s)`. In the usual form: the three-term recurrence of DLMF 18.9.2 for `k >= 1`; the first step `p_1 = (alpha+1) + (alpha+beta+2)(x-1)/2` is written directly so that the 0/0 of 18.9.2 at `k = 0` when `alpha+beta` is 0 or -1 does not occur.

**Steps:**

1. Check `n <= MAX_ORDER` (1 048 576) and that `x` is finite and that `alpha` and `beta` are allowed (`Family::Jacobi::check`).
2. Set `p_{-1} = 0` and `p_0 = 1`.
3. For `k = 0 .. n-1` compute `p_{k+1} = (a_k x + b_k) p_k - c_k p_{k-1}` with the coefficients above (`recur::value`).
4. If a new term is not finite, stop and return an infinity. Its sign is found by following the sign of `a_j x + b_j` for the remaining steps, so an overflow is a result and not an error.
5. Return `p_n`.

**Range and errors:** `n` is at most `MAX_ORDER`; `x` is any finite number (the value overflows to an infinity of the right sign above the largest finite value). `Error::OrderTooLarge` (name `n`) when `n > MAX_ORDER`; `Error::InvalidInput` (name `alpha` or `beta`) when it is not finite or not above -1; `Error::InvalidInput` (name `x`) when `x` is NaN or infinite.

**Source:** the recurrence and its coefficients are published in DLMF eq. 18.9.1 and Table 18.9.1; the coefficients in the code are checked against them by the tests that use the fixtures.

## jacobi_p_with_derivative

**Calculates:** the pair `(p_n(x), p_n'(x))`: the Jacobi polynomial `P_n^(alpha,beta)(x)` (argument order `n, alpha, beta, x`) and its first derivative in `x`.

**Equation:** differentiating `p_{k+1} = (a_k x + b_k) p_k - c_k p_{k-1}` in `x` (the coefficients for `k = 0`: `a_0 = (alpha+beta+2)/2`, `b_0 = (alpha-beta)/2`, `c_0 = 0`; for `k >= 1` with `s = 2k+alpha+beta` and `den = 2(k+1)(k+alpha+beta+1)`: `a_k = (s+1)(s+2)/den`, `b_k = (s+1)(alpha^2-beta^2)/(den s)`, `c_k = 2(k+alpha)(k+beta)(s+2)/(den s)` do not depend on `x`) gives `d_{k+1} = a_k p_k + (a_k x + b_k) d_k - c_k d_{k-1}` with `d_{-1} = 0`, `d_0 = 0` (because `p_0 = 1` is constant).

**Steps:** as for [`jacobi_p`](#jacobi_p), and in the same loop the derivative term `d_{k+1}` is computed from the old `p_k`, `d_k`, `d_{k-1}` (`recur::value_and_derivative`). If the value or the derivative is not finite, the derivative gets the signed infinity of the sign rule and the value is finished by the plain loop, so the value is the same as from `jacobi_p`.

**Range and errors:** the same as `jacobi_p`.

**Derivation (complete):** the derivative recurrence above follows from the stated recurrence by the product rule: `d/dx[(a_k x + b_k) p_k] = a_k p_k + (a_k x + b_k) p_k'` and `d/dx[c_k p_{k-1}] = c_k p_{k-1}'`, with `p_0' = 0`. The published derivative formula (DLMF 18.9.15) is a cross-check only: the oracle of the tests uses it; the code does not.
