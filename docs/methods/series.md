# Methods of src/series.rs

What the code does, for each public function that is not a same-as form. Checked by `tools/bibliography.py --check`.

## chebyshev_series

**Calculates:** `S(x) = sum_{k=0}^{N-1} c_k T_k(x)` with `N = coeffs.len()` (no unit; `x` and the coefficients are plain numbers of one type).

**Equation:** `T_{k+1}(x) = 2 x T_k(x) - T_{k-1}(x)`, `T_0 = 1`, `T_1 = x`. Clenshaw sums: `b_{N} = b_{N+1} = 0`, `b_k = c_k + 2 x b_{k+1} - b_{k+2}` for `k = N-1 .. 1`, and `S(x) = c_0 + x b_1 - b_2`.

**Steps:**

1. Check that `coeffs` is not empty (and not longer than `MAX_ORDER + 1`), that each coefficient is finite and that `x` is finite.
2. Set the two accumulators `b1 = b2 = 0`.
3. Split off `c_0`. For the other coefficients, from the last to `c_1`: `b = c + 2 (x b1) - b2`, then `b2 = b1`, `b1 = b`.
4. Return `c_0 + x b1 - b2`. One coefficient returns `c_0` for every `x`.

**Range and errors:** every finite `x`; the accuracy bound is stated on `[-1, 1]`. An overflow for a large `|x|` is not an error. `Error::EmptySlice`, `Error::OrderTooLarge`, `Error::InvalidInput` (names `coeffs`, `x`).

**Source:** Clenshaw (1955) names this summation; it was not read (`read: none`). The recurrence is DLMF 18.9.1 with Table 18.9.1 (read 2026-11-29).

Derivation (complete): with `b_k` as above and `b_N = b_{N+1} = 0`, write `c_k = b_k - 2 x b_{k+1} + b_{k+2}` for `1 <= k <= N-1` and `c_0 = b_0 - 2 x b_1 + b_2` (this defines `b_0`). Then `S = sum_k (b_k - 2 x b_{k+1} + b_{k+2}) T_k`. Collect the factor of each `b_j`: for `j >= 2` it is `T_j - 2 x T_{j-1} + T_{j-2} = 0` by the recurrence; for `j = 1` it is `T_1 - 2 x T_0 = x - 2x = -x`; for `j = 0` it is `T_0 = 1`. So `S = b_0 - x b_1 = (c_0 + 2 x b_1 - b_2) - x b_1 = c_0 + x b_1 - b_2`.

## legendre_series

**Calculates:** `S(x) = sum_{k=0}^{N-1} c_k P_k(x)` with `N = coeffs.len()` (no unit).

**Equation:** `P_{k+1}(x) = A_k x P_k(x) - C_k P_{k-1}(x)` with `A_k = (2k+1)/(k+1)`, `C_k = k/(k+1)`, `P_0 = 1`. Clenshaw sums: `b_N = b_{N+1} = 0`, `b_k = c_k + A_k x b_{k+1} - C_{k+1} b_{k+2}`, and `S(x) = b_0`.

**Steps:**

1. The same checks as `chebyshev_series`.
2. Set `b1 = b2 = 0`.
3. For `k = N-1` down to `0`: `A = (2k+1)/(k+1)`, `C = (k+1)/(k+2)`, `b = c_k + A (x b1) - C b2`, then `b2 = b1`, `b1 = b`.
4. Return `b1` (this is `b_0`).

**Range and errors:** the same as `chebyshev_series`.

**Source:** Clenshaw (1955) names the method for Chebyshev series; it was not read (`read: none`). The recurrence and its coefficients are DLMF 18.9.1 and Table 18.9.1 (read 2026-11-29).

Derivation (complete): write `c_k = b_k - A_k x b_{k+1} + C_{k+1} b_{k+2}` for `0 <= k <= N-1`. Then `S = sum_k (b_k - A_k x b_{k+1} + C_{k+1} b_{k+2}) P_k`. The factor of `b_j` is `P_j - A_{j-1} x P_{j-1} + C_{j-1} P_{j-2}`, which is `0` for `j >= 2` by the recurrence at index `j-1`; for `j = 1` it is `P_1 - A_0 x P_0 = x - x = 0` (`A_0 = 1`); for `j = 0` it is `P_0 = 1`. So `S = b_0`.
