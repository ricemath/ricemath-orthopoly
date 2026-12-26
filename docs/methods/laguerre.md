# Methods of src/laguerre.rs

What the code does, for each public function that is not a same-as form. Checked by `tools/bibliography.py --check`.

## laguerre_l

**Calculates:** the Laguerre polynomial `L_n` (weight `e^-x` on `[0, inf)`) of order `n` at the point `x` (no unit; `x` is a plain number).

**Equation:** `p_{k+1} = (a_k x + b_k) p_k - c_k p_{k-1}`, `p_{-1} = 0`, `p_0 = 1`, with `a_k = -1/(k+1)`, `b_k = (2k+1)/(k+1)`, `c_k = k/(k+1)` (the case `alpha = 0` of `gen_laguerre_l`). In the usual form: `(k+1) p_{k+1} = (2k+1-x) p_k - k p_{k-1}`.

**Steps:**

1. Check `n <= MAX_ORDER` (1 048 576) and that `x` is finite.
2. Set `p_{-1} = 0` and `p_0 = 1`.
3. For `k = 0 .. n-1` compute `p_{k+1} = (a_k x + b_k) p_k - c_k p_{k-1}` with the coefficients above (`recur::value`).
4. If a new term is not finite, stop and return an infinity. Its sign is found by following the sign of `a_j x + b_j` for the remaining steps, so an overflow is a result and not an error.
5. Return `p_n`.

**Range and errors:** `n` is at most `MAX_ORDER`; `x` is any finite number (the value overflows to an infinity of the right sign above the largest finite value). `Error::OrderTooLarge` (name `n`) when `n > MAX_ORDER`; `Error::InvalidInput` (name `x`) when `x` is NaN or infinite.

**Source:** the recurrence and its coefficients are published in DLMF eq. 18.9.1 and Table 18.9.1; the coefficients in the code are checked against them by the tests that use the fixtures.

## laguerre_l_with_derivative

**Calculates:** the pair `(p_n(x), p_n'(x))`: the Laguerre polynomial `L_n` (weight `e^-x` on `[0, inf)`) and its first derivative in `x`.

**Equation:** differentiating `p_{k+1} = (a_k x + b_k) p_k - c_k p_{k-1}` in `x` (the coefficients `a_k = -1/(k+1)`, `b_k = (2k+1)/(k+1)`, `c_k = k/(k+1)` (the case `alpha = 0` of `gen_laguerre_l`) do not depend on `x`) gives `d_{k+1} = a_k p_k + (a_k x + b_k) d_k - c_k d_{k-1}` with `d_{-1} = 0`, `d_0 = 0` (because `p_0 = 1` is constant).

**Steps:** as for [`laguerre_l`](#laguerre_l), and in the same loop the derivative term `d_{k+1}` is computed from the old `p_k`, `d_k`, `d_{k-1}` (`recur::value_and_derivative`). If the value or the derivative is not finite, the derivative gets the signed infinity of the sign rule and the value is finished by the plain loop, so the value is the same as from `laguerre_l`.

**Range and errors:** the same as `laguerre_l`.

**Derivation (complete):** the derivative recurrence above follows from the stated recurrence by the product rule: `d/dx[(a_k x + b_k) p_k] = a_k p_k + (a_k x + b_k) p_k'` and `d/dx[c_k p_{k-1}] = c_k p_{k-1}'`, with `p_0' = 0`. The published derivative formula (DLMF 18.9.23) is a cross-check only: the oracle of the tests uses it; the code does not.

## gen_laguerre_l

**Calculates:** the generalised Laguerre polynomial `L_n^(alpha)(x)` (argument order `n, alpha, x`) of order `n` at the point `x` (no unit; `x` is a plain number).

**Equation:** `p_{k+1} = (a_k x + b_k) p_k - c_k p_{k-1}`, `p_{-1} = 0`, `p_0 = 1`, with `a_k = -1/(k+1)`, `b_k = (2k+1+alpha)/(k+1)`, `c_k = (k+alpha)/(k+1)`. In the usual form: `(k+1) p_{k+1} = (2k+1+alpha-x) p_k - (k+alpha) p_{k-1}`.

**Steps:**

1. Check `n <= MAX_ORDER` (1 048 576) and that `x` is finite and that `alpha` is allowed (`Family::Laguerre::check`).
2. Set `p_{-1} = 0` and `p_0 = 1`.
3. For `k = 0 .. n-1` compute `p_{k+1} = (a_k x + b_k) p_k - c_k p_{k-1}` with the coefficients above (`recur::value`).
4. If a new term is not finite, stop and return an infinity. Its sign is found by following the sign of `a_j x + b_j` for the remaining steps, so an overflow is a result and not an error.
5. Return `p_n`.

**Range and errors:** `n` is at most `MAX_ORDER`; `x` is any finite number (the value overflows to an infinity of the right sign above the largest finite value). `Error::OrderTooLarge` (name `n`) when `n > MAX_ORDER`; `Error::InvalidInput` (name `alpha`) when `alpha` is not finite or not above -1; `Error::InvalidInput` (name `x`) when `x` is NaN or infinite.

**Source:** the recurrence and its coefficients are published in DLMF eq. 18.9.1 and Table 18.9.1; the coefficients in the code are checked against them by the tests that use the fixtures.

## gen_laguerre_l_with_derivative

**Calculates:** the pair `(p_n(x), p_n'(x))`: the generalised Laguerre polynomial `L_n^(alpha)(x)` (argument order `n, alpha, x`) and its first derivative in `x`.

**Equation:** differentiating `p_{k+1} = (a_k x + b_k) p_k - c_k p_{k-1}` in `x` (the coefficients `a_k = -1/(k+1)`, `b_k = (2k+1+alpha)/(k+1)`, `c_k = (k+alpha)/(k+1)` do not depend on `x`) gives `d_{k+1} = a_k p_k + (a_k x + b_k) d_k - c_k d_{k-1}` with `d_{-1} = 0`, `d_0 = 0` (because `p_0 = 1` is constant).

**Steps:** as for [`gen_laguerre_l`](#gen_laguerre_l), and in the same loop the derivative term `d_{k+1}` is computed from the old `p_k`, `d_k`, `d_{k-1}` (`recur::value_and_derivative`). If the value or the derivative is not finite, the derivative gets the signed infinity of the sign rule and the value is finished by the plain loop, so the value is the same as from `gen_laguerre_l`.

**Range and errors:** the same as `gen_laguerre_l`.

**Derivation (complete):** the derivative recurrence above follows from the stated recurrence by the product rule: `d/dx[(a_k x + b_k) p_k] = a_k p_k + (a_k x + b_k) p_k'` and `d/dx[c_k p_{k-1}] = c_k p_{k-1}'`, with `p_0' = 0`. The published derivative formula (DLMF 18.9.23) is a cross-check only: the oracle of the tests uses it; the code does not.
