# Methods of src/discrete.rs

What the code does, for each public function that is not a same-as form. Checked by `tools/bibliography.py --check`.

## stieltjes

**Calculates:** the recurrence coefficients `alpha_k`, `beta_k` of the orthonormal polynomials of the discrete measure with nodes `x_i` and weights `w_i`.

**Equation:** `beta_0 = sum w_i`; `alpha_k = sum w_i x_i q_k(x_i)^2`; the next polynomial is `r = (x - alpha_k) q_k - sqrt(beta_k) q_{k-1}`, `beta_{k+1} = sum w_i r_i^2`, `q_{k+1} = r / sqrt(beta_{k+1})`.

**Steps:** `work` (length `2 N`) holds the previous and the current polynomial values at the nodes. Start `q_0 = 1/sqrt(beta_0)`; for each `k < alpha.len()` compute `alpha_k`, stop after the last one, else form the residual, its norm (a non-finite or non-positive norm gives `Error::NoConvergence`), scale. The scaling keeps every value of size 1 so that nothing overflows.

**Range and errors:** weights finite and positive, nodes finite, `1 <= alpha.len() <= N`, `beta.len() == alpha.len()`, `work.len() == 2 N`; else `EmptySlice`, `LengthMismatch` or `InvalidInput`.

**Source:** none read (see the register). Not complete.

## lanczos

**Calculates:** the same `alpha_k`, `beta_k` as `stieltjes`, by orthogonal similarity of a tridiagonal matrix (stable where Stieltjes loses accuracy).

**Steps:** the diagonal and off-diagonal of the Jacobi matrix are kept in `work`. The nodes are added one at a time: the new node is put at the front, a plane rotation with `c = sqrt(w_m)/r`, `s = sqrt(mass)/r` (`r = hypot(sqrt(w_m), sqrt(mass))`) mixes it with the first row, and the bulge is chased down the matrix by further rotations (`j = 0 .. m-1`). At the end `alpha` is the diagonal, `beta_0` the sum of the weights and `beta_k` the square of the off-diagonal.

**Range and errors:** as `stieltjes` (no `NoConvergence`).

**Source:** none read. Not complete.
