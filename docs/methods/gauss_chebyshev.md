# Methods of src/gauss_chebyshev.rs

What the code does, for each public function that is not a same-as form. Checked by `tools/bibliography.py --check`.

## gauss_chebyshev_t

**Calculates:** the `n` nodes `x_i` and weights `w_i` (`n = nodes.len()`) of the Gauss-Chebyshev rule of the first kind, `integral_{-1}^{1} f(x) / sqrt(1-x^2) dx ~ sum w_i f(x_i)`.

**Equation:** `x_i = cos(pi (i + 1/2) / n)` for `i = 0 .. n-1`, `w_i = pi / n`.

**Steps:** for `i = 0 .. ceil(n/2)-1` compute `x = cos(pi (i + 1/2)/n)` (exactly 0 for the middle node of an odd `n`); store `-x` at index `i` and `x` at index `n-1-i`, so the nodes are increasing and exactly symmetric; every weight is `pi / n`.

**Range and errors:** any `n` from 1 to `MAX_ORDER`. `Error::EmptySlice` (name `nodes`) when `nodes` is empty; `Error::OrderTooLarge` (name `nodes`) when its length is above `MAX_ORDER`; `Error::LengthMismatch` (name `weights`) when `weights.len() != nodes.len()`.

**Source:** DLMF eqs. 3.5.22 to 3.5.24 (read 2026-11-29); the cosine is the `libm` one through `Float::cos`.

## gauss_chebyshev_u

**Calculates:** the nodes and weights of the Gauss-Chebyshev rule of the second kind, weight `sqrt(1-x^2)`.

**Equation:** `theta_i = pi (i+1)/(n+1)`, `x_i = cos(theta_i)`, `w_i = pi/(n+1) sin^2(theta_i)`.

**Steps:** as `gauss_chebyshev_t`: for `i = 0 .. ceil(n/2)-1` compute the angle, its cosine and sine (for the middle node of an odd `n`, `x = 0` and `sin = 1` exactly), store `-x` at `i` and `x` at `n-1-i`, and the weight `pi/(n+1) * sin^2` at both.

**Range and errors:** `n` from 1 to `MAX_ORDER`. `Error::EmptySlice` (name `nodes`) when `nodes` is empty; `Error::OrderTooLarge` (name `nodes`) when its length is above `MAX_ORDER`; `Error::LengthMismatch` (name `weights`) when `weights.len() != nodes.len()`.

**Source:** DLMF eqs. 3.5.22 to 3.5.24 (read 2026-11-29).
