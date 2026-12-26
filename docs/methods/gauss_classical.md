# Methods of src/gauss_classical.rs

What the code does, for each public function that is not a same-as form. Checked by `tools/bibliography.py --check`.

## gauss_hermite

**Calculates:** the `n` nodes and weights of the Gauss-Hermite (weight `e^(-x^2)`) rule (`n = nodes.len()`).

**Steps:**
1. Check `nodes`, `weights`, `work` have the same length `n`, and check the family parameters (`Family::check`).
2. Fill the monic recurrence coefficients of `the physicists' Hermite family` with `recurrence_table`, `alpha_k` in `nodes` and `beta_k` in `weights`; check `alpha` finite and `beta` finite and positive.
3. `work[k-1] = sqrt(beta_k)`; run the same implicit QL, Newton refinement and Christoffel weights as `gauss_from_recurrence` (`golub_welsch::gauss_in_place`) with the mass `beta_0`.

**Equation and source:** nodes are eigenvalues of the Jacobi matrix of the recurrence, `w_i = beta_0 / sum q_k(x_i)^2` (DLMF 3.5.28).

**Range and errors:** `n` from 1 to `MAX_ORDER`; `Error::EmptySlice`, `Error::LengthMismatch`, the parameter errors of `Family::check`, `Error::NoConvergence` as in `gauss_from_recurrence`.

## gauss_hermite_e

**Calculates:** the `n` nodes and weights of the Gauss-Hermite (weight `e^(-x^2/2)`, probabilists') rule (`n = nodes.len()`).

**Steps:**
1. Check `nodes`, `weights`, `work` have the same length `n`, and check the family parameters (`Family::check`).
2. Fill the monic recurrence coefficients of `the probabilists' Hermite family` with `recurrence_table`, `alpha_k` in `nodes` and `beta_k` in `weights`; check `alpha` finite and `beta` finite and positive.
3. `work[k-1] = sqrt(beta_k)`; run the same implicit QL, Newton refinement and Christoffel weights as `gauss_from_recurrence` (`golub_welsch::gauss_in_place`) with the mass `beta_0`.

**Equation and source:** nodes are eigenvalues of the Jacobi matrix of the recurrence, `w_i = beta_0 / sum q_k(x_i)^2` (DLMF 3.5.28 (the rule is the scaled form of it)).

**Range and errors:** `n` from 1 to `MAX_ORDER`; `Error::EmptySlice`, `Error::LengthMismatch`, the parameter errors of `Family::check`, `Error::NoConvergence` as in `gauss_from_recurrence`.

## gauss_laguerre

**Calculates:** the `n` nodes and weights of the Gauss-Laguerre (weight `e^-x` on `[0, inf)`) rule (`n = nodes.len()`).

**Steps:**
1. Check `nodes`, `weights`, `work` have the same length `n`, and check the family parameters (`Family::check`).
2. Fill the monic recurrence coefficients of `the Laguerre family with `alpha = 0`` with `recurrence_table`, `alpha_k` in `nodes` and `beta_k` in `weights`; check `alpha` finite and `beta` finite and positive.
3. `work[k-1] = sqrt(beta_k)`; run the same implicit QL, Newton refinement and Christoffel weights as `gauss_from_recurrence` (`golub_welsch::gauss_in_place`) with the mass `beta_0`.

**Equation and source:** nodes are eigenvalues of the Jacobi matrix of the recurrence, `w_i = beta_0 / sum q_k(x_i)^2` (DLMF 3.5.27).

**Range and errors:** `n` from 1 to `MAX_ORDER`; `Error::EmptySlice`, `Error::LengthMismatch`, the parameter errors of `Family::check`, `Error::NoConvergence` as in `gauss_from_recurrence`.

## gauss_gen_laguerre

**Calculates:** the `n` nodes and weights of the generalised Gauss-Laguerre (weight `x^alpha e^-x`) rule (`n = nodes.len()`).

**Steps:**
1. Check `nodes`, `weights`, `work` have the same length `n`, and check the family parameters (`Family::check`).
2. Fill the monic recurrence coefficients of `the Laguerre family with the given `alpha`` with `recurrence_table`, `alpha_k` in `nodes` and `beta_k` in `weights`; check `alpha` finite and `beta` finite and positive.
3. `work[k-1] = sqrt(beta_k)`; run the same implicit QL, Newton refinement and Christoffel weights as `gauss_from_recurrence` (`golub_welsch::gauss_in_place`) with the mass `beta_0`.

**Equation and source:** nodes are eigenvalues of the Jacobi matrix of the recurrence, `w_i = beta_0 / sum q_k(x_i)^2` (DLMF 3.5.27).

**Range and errors:** `n` from 1 to `MAX_ORDER`; `Error::EmptySlice`, `Error::LengthMismatch`, the parameter errors of `Family::check`, `Error::NoConvergence` as in `gauss_from_recurrence`.

## gauss_gegenbauer

**Calculates:** the `n` nodes and weights of the Gauss-Gegenbauer (weight `(1-x^2)^(lambda-1/2)`) rule (`n = nodes.len()`).

**Steps:**
1. Check `nodes`, `weights`, `work` have the same length `n`, and check the family parameters (`Family::check`).
2. Fill the monic recurrence coefficients of `the Gegenbauer family with the given `lambda`` with `recurrence_table`, `alpha_k` in `nodes` and `beta_k` in `weights`; check `alpha` finite and `beta` finite and positive.
3. `work[k-1] = sqrt(beta_k)`; run the same implicit QL, Newton refinement and Christoffel weights as `gauss_from_recurrence` (`golub_welsch::gauss_in_place`) with the mass `beta_0`.

**Equation and source:** nodes are eigenvalues of the Jacobi matrix of the recurrence, `w_i = beta_0 / sum q_k(x_i)^2` (DLMF 3.5 as listed above).

**Range and errors:** `n` from 1 to `MAX_ORDER`; `Error::EmptySlice`, `Error::LengthMismatch`, the parameter errors of `Family::check`, `Error::NoConvergence` as in `gauss_from_recurrence`.

## gauss_jacobi

**Calculates:** the `n` nodes and weights of the Gauss-Jacobi (weight `(1-x)^alpha (1+x)^beta`) rule (`n = nodes.len()`).

**Steps:**
1. Check `nodes`, `weights`, `work` have the same length `n`, and check the family parameters (`Family::check`).
2. Fill the monic recurrence coefficients of `the Jacobi family with the given `alpha` and `beta`` with `recurrence_table`, `alpha_k` in `nodes` and `beta_k` in `weights`; check `alpha` finite and `beta` finite and positive.
3. `work[k-1] = sqrt(beta_k)`; run the same implicit QL, Newton refinement and Christoffel weights as `gauss_from_recurrence` (`golub_welsch::gauss_in_place`) with the mass `beta_0`.

**Equation and source:** nodes are eigenvalues of the Jacobi matrix of the recurrence, `w_i = beta_0 / sum q_k(x_i)^2` (DLMF 3.5.26).

**Range and errors:** `n` from 1 to `MAX_ORDER`; `Error::EmptySlice`, `Error::LengthMismatch`, the parameter errors of `Family::check`, `Error::NoConvergence` as in `gauss_from_recurrence`.
