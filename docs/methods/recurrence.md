# Methods of src/recurrence.rs

What the code does, for each public function that is not a same-as form. Checked by `tools/bibliography.py --check`.

## recurrence_coefficients

**Calculates:** the pair `(alpha_k, beta_k)` of the monic recurrence `x p_k = p_{k+1} + alpha_k p_k + beta_k p_{k-1}` of a family, for one index `k` (no unit; the family parameters are plain numbers). `beta_0` is the integral of the weight.

**Equation:** the closed forms of `coefficients` in `src/recurrence.rs`, with `n = k`:

- Legendre: `alpha = 0`; `beta_0 = 2`; `beta_k = n^2 / (4 n^2 - 1)`.
- Chebyshev T: `alpha = 0`; `beta_0 = pi`, `beta_1 = 1/2`, `beta_k = 1/4` for `k >= 2`.
- Chebyshev U: `alpha = 0`; `beta_0 = pi/2`, `beta_k = 1/4`.
- Hermite H: `alpha = 0`; `beta_0 = sqrt(pi)`, `beta_k = n/2`. Hermite He: `alpha = 0`; `beta_0 = sqrt(2 pi)`, `beta_k = n`.
- Laguerre (parameter `a`): `alpha_k = 2n + a + 1`; `beta_0 = Gamma(a + 1)` (as `exp(ln_gamma(a + 1))`), `beta_k = n (n + a)`.
- Gegenbauer (parameter `l`): `alpha = 0`; `beta_0 = exp(ln(pi)/2 + ln_gamma(l + 1/2) - ln_gamma(l + 1))`, `beta_1 = 1 / (2 (l + 1))`, `beta_k = n (n + 2l - 1) / (4 (n + l)(n + l - 1))` for `k >= 2`.
- Jacobi (parameters `a`, `b`; `s = a + b`, `t = 2n + s`): `alpha = 0` when `a == b`; else `alpha_0 = (b - a)/(s + 2)` and `alpha_k = (b - a) s / (t (t + 2))`. `beta_0 = exp((s + 1) ln 2 + ln_gamma(a + 1) + ln_gamma(b + 1) - ln_gamma(s + 2))`, `beta_1 = 4 (1 + a)(1 + b) / ((2 + s)^2 (3 + s))`, `beta_k = 4 n (n + a)(n + b)(n + s) / (t^2 (t + 1)(t - 1))` for `k >= 2`.

**Steps:**

1. Check `k <= MAX_ORDER` (error name `k`).
2. Check the family parameters with `Family::check`.
3. Evaluate the closed form for the family. There is no loop and no iteration. The cancelled forms for `k = 0` and `k = 1` avoid a division by zero in the general formula (for example `t = 0` for Jacobi at `a + b = 0`, `k = 0`).

**Range and errors:** `k` from 0 to `MAX_ORDER`. `Error::OrderTooLarge` (name `k`) when `k > MAX_ORDER`; `Error::InvalidInput` (name `alpha`, `beta` or `lambda`) when a parameter is NaN, infinite or outside its rule.

**Source:** the monic recurrence, the Jacobi matrix and the weights are in DLMF 3.5.18, 3.5.20_1, 3.5.30, 3.5.31 and Table 18.3.1; the Jacobi coefficients are checked against DLMF 18.9.2. The locators and the read date are those of `spec/recurrence_coefficients.yaml` (read 2026-11-29). The closed forms in the code are the monic conversion of those recurrences; the tests compare them with an independent 60-digit route.

## recurrence_table

**Calculates:** the pairs `(alpha_k, beta_k)` of `recurrence_coefficients` for `k = 0 .. n-1` in two caller slices.

**Equation:** the same as `recurrence_coefficients`; `alpha[k]` and `beta[k]` hold the pair of index `k`.

**Steps:**

1. Check that `alpha` is not empty and has at most `MAX_ORDER + 1` entries; check that `beta` has the same length.
2. Check the family parameters with `Family::check`. On an error no slice is changed.
3. For each `k` write the pair from the closed forms of `recurrence_coefficients` (one evaluation for each index, no recurrence between the indices).

**Range and errors:** `Error::EmptySlice` (name `alpha`), `Error::OrderTooLarge` (name `alpha`), `Error::LengthMismatch` (name `beta`), `Error::InvalidInput` for the parameters.

**Source:** the same as `recurrence_coefficients`.
