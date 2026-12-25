# Methods of src/gauss_lobatto.rs

What the code does, for each public function that is not a same-as form. Checked by `tools/bibliography.py --check`.

## gauss_lobatto_legendre

**Calculates:** the `n` nodes and weights of the Gauss-Lobatto-Legendre rule (both end points `-1` and `1` are nodes).

**Equation:** inner nodes are the zeros of `P_{n-1}'`; `w_0 = w_{n-1} = 2/(n(n-1))`, inner `w_i = 2 / (n(n-1) P_{n-1}(x_i)^2)`.

**Steps:**
1. `n = 1` is an error. Set the end nodes and their weight.
2. For each inner index `i = 1 .. ceil(n/2)-1` the start value is `-cos(pi i/(n-1))` (0 for the middle node).
3. Newton on `P_{n-1}'` with `P''` taken from the Legendre differential equation, `P'' = (2 x P' - n(n-1) P)/(1 - x^2)`; at most 64 steps, stop at `|step| <= 4 eps`; an iterate that leaves `(-1, 1)` or is not finite gives `Error::NoConvergence`.
4. Weight from the formula; mirror node and weight to `n-1-i`.

**Range and errors:** `n >= 2` (`Error::InvalidInput`, name `nodes`, for `n = 1`); `Error::EmptySlice` (name `nodes`) when `nodes` is empty; `Error::OrderTooLarge` (name `nodes`) when its length is above `MAX_ORDER`; `Error::LengthMismatch` (name `weights`) when `weights.len() != nodes.len()`.

**Source:** none read. Not complete: the weight formula is not derived here.

## gauss_radau_legendre

**Calculates:** the `n` nodes and weights of the Gauss-Radau-Legendre rule with the fixed node `-1`.

**Equation:** the other nodes are the zeros of `(P_{n-1}(x) + P_n(x))/(1+x)`; `w_0 = 2/n^2`, `w_i = (1 - x_i) / (n^2 P_{n-1}(x_i)^2)`.

**Steps:** the start value for `i = 1 .. n-1` is `-cos(pi (i + 1/4)/n)`; Newton with step `s / (s' - s/(1+x))` where `s = P_{n-1} + P_n` (this is the Newton step of `s/(1+x)`); at most 64 steps, stop at `|step| <= 4 eps`; leaving `(-1, 1)` or a non-finite value gives `Error::NoConvergence`. Then the weight formula.

**Range and errors:** `n >= 1`; `Error::EmptySlice` (name `nodes`) when `nodes` is empty; `Error::OrderTooLarge` (name `nodes`) when its length is above `MAX_ORDER`; `Error::LengthMismatch` (name `weights`) when `weights.len() != nodes.len()`.

**Source:** none read. Not complete: the weight formula is not derived here.
