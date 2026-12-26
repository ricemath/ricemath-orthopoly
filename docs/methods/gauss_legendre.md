# Methods of src/gauss_legendre.rs

What the code does, for each public function that is not a same-as form. Checked by `tools/bibliography.py --check`.

## gauss_legendre

**Calculates:** the `n` nodes and weights of the Gauss-Legendre rule on `[-1, 1]`, weight 1.

**Equation:** the nodes are the zeros of `P_n`; `w_i = 2 / ((1 - x_i^2) P_n'(x_i)^2)`.

**Steps:**
1. For `i = 0 .. ceil(n/2)-1`: the start value is `cos(pi (i + 3/4) / (n + 1/2))` (0 for the middle node of an odd `n`, which needs no iteration).
2. Newton iteration `x <- x - P_n(x)/P_n'(x)` using `legendre_p_with_derivative`; stop when `|step| <= 2 eps |x|`; at most 100 steps, else `Error::NoConvergence`.
3. Weight from the formula above, evaluated at the converged node.
4. Store `-x` at `i` and `x` at `n-1-i` (symmetry), the weight at both.

**Range and errors:** `n` from 1 to `MAX_ORDER`. `Error::EmptySlice` (name `nodes`) when `nodes` is empty; `Error::OrderTooLarge` (name `nodes`) when its length is above `MAX_ORDER`; `Error::LengthMismatch` (name `weights`) when `weights.len() != nodes.len()`. `Error::NoConvergence` when Newton does not converge in 100 steps.

**Source:** the weight formula is DLMF eq. 3.5.21 (read 2026-11-29).
