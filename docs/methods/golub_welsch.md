# Methods of src/golub_welsch.rs

What the code does, for each public function that is not a same-as form. Checked by `tools/bibliography.py --check`.

## gauss_from_recurrence

**Calculates:** the nodes and weights of the Gauss rule of the weight whose monic recurrence is given by `alpha_k` (diagonal) and `beta_k` (`beta_0` = the integral of the weight).

**Equation:** the nodes are the eigenvalues of the symmetric tridiagonal Jacobi matrix with diagonal `alpha_k` and off-diagonal `sqrt(beta_k)` (`k >= 1`); `w_i = beta_0 z_i^2`, `z_i` = first component of the unit eigenvector.

**Steps:**
1. Check lengths: `alpha`, `beta`, `weights` and `work` all have length `n = nodes.len()`; `alpha` finite; `beta` finite and positive.
2. Copy `alpha` to `nodes`; `work[k-1] = sqrt(beta_k)`.
3. Implicit QL (`implicit_ql`): shift `e^2/(delta + sign(delta) hypot(delta, e))` with `delta = (d_{l+1} - d_l)/2`, a rotation sweep from `m-1` down to `l`, only the first row of the eigenvector matrix is carried into `weights`; split when `|e_m| <= eps max(|d_m|, |d_{m+1}|)`; at most `30 n` sweeps.
4. `weights = beta_0 z^2`.
5. Refine: two Newton steps per node on the monic polynomial built by the recurrence (`christoffel`), then `w = beta_0 / sum_k q_k(x)^2` (Christoffel numbers) with the orthonormal `q_k`.
6. Insertion sort of nodes and weights, ascending.

**Range and errors:** `n` from 1 to `MAX_ORDER`. `Error::EmptySlice`, `Error::LengthMismatch` (names `weights`, `work`, `alpha`, `beta`), `Error::InvalidInput` (names `alpha`, `beta`), `Error::NoConvergence` (sweep limit, overflow, a Christoffel weight that overflows or underflows).

**Source:** the eigenvalue form of the rule is DLMF 3.5 (eqs. 3.5.18, 3.5.20_1, 3.5.30, 3.5.31; read 2026-11-29). The QL algorithm is not taken from a read source.
