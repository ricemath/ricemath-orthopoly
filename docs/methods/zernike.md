# Methods of src/zernike.rs

What the code does, for each public function that is not a same-as form. Checked by `tools/bibliography.py --check`.

Common facts. `n` is the radial degree, `m` the azimuthal frequency with `|m| <= n` and `n - |m|` even; `a = |m|`, `k = (n - a)/2`. `rho` and the point `(x, y)` are in units of the disc radius (the disc is `rho <= 1`); `theta` is in radians. A coefficient and the wavefront have the same unit, and the root-mean-square error has that unit too. No source was read for the Zernike polynomials (`read: none`, `locator: missing`; see `spec/zernike_polynomials.yaml`); the methods below are the code written from the definition.

## zernike_radial

**Calculates:** the radial polynomial `R_n^m(rho)`.

**Equation:** `R_n^m(rho) = (-1)^k rho^a P_k^(a,0)(1 - 2 rho^2)`, where `P_k^(a,0)` is the Jacobi polynomial of degree `k` with parameters `(a, 0)`.

**Steps:**

1. `check_nm`: `n <= MAX_ORDER`, `|m| <= n`, `n - |m|` even.
2. `check_rho`: `rho` finite and in `[0, 1]`.
3. Evaluate `P_k^(a,0)(1 - 2 rho^2)` with `jacobi_p` (its three-term recurrence in the degree).
4. Multiply by `(-1)^k` and by `rho^a` (`powu`, square and multiply).

**Range and errors:** `Error::OrderTooLarge` (name `n`), `Error::InvalidInput` (names `m`, `rho`).

**Source and derivation:** the form `R = rho^a S(rho^2)` with `S` of degree `k`, orthogonal for the weight `rho` on `[0, 1]`, turns into the Jacobi weight `(1 - u)^a` with `u = 1 - 2 s`, `s = rho^2`; this fixes `S` up to a factor. The factor `(-1)^k` makes `R(1) = 1`; that step uses the value of `P_k^(a,0)` at `-1`, which no source read here gives. So no complete derivation and no read source: the function stays in the gap list.

## zernike_radial_with_derivative

**Calculates:** the pair `(R_n^m(rho), dR_n^m/drho)`.

**Equation:** with `S(rho) = (-1)^k P_k^(a,0)(1 - 2 rho^2)`: `R = rho^a S`, `R' = a rho^(a-1) S - 4 (-1)^k rho^(a+1) dP/du`, with `dP/du` the Jacobi derivative at `u = 1 - 2 rho^2` (chain rule: `du/drho = -4 rho`). The first term is 0 for `a = 0`.

**Steps:** the checks of `zernike_radial`; then `radial_pair`: `jacobi_p_with_derivative` gives `P` and `dP/du`, and the two lines above give the pair.

**Range and errors:** the same as `zernike_radial`.

**Source and derivation:** the chain rule is complete, but the value `R` depends on the Jacobi form of `zernike_radial`, which has no read source. The function stays in the gap list for the same reason.

## zernike

**Calculates:** `Z_n^m(rho, theta)` with the chosen normalisation.

**Equation:** `Z = N R_n^|m|(rho) cos(m theta)` for `m >= 0` (no cosine factor when `m = 0`) and `Z = N R_n^|m|(rho) sin(|m| theta)` for `m < 0`. `N = 1` for `Unit`; for `Orthonormal`, `N = sqrt(n + 1)` when `m = 0` and `N = sqrt(2 (n + 1))` otherwise.

**Steps:** `check_nm`, `check_rho`, `theta` finite; `R` from `zernike_radial` times `N` (`norm_factor`); for `m != 0` multiply by `cos(a theta)` (`m > 0`) or `sin(a theta)` (`m < 0`).

**Range and errors:** as `zernike_radial`, and `Error::InvalidInput` (name `theta`) for a nonfinite `theta`.

**Source and derivation:** the normalisation factors come from the mean-square value over the disc; they are not derived here from a read source. The radial part has no read source (see `zernike_radial`). The function stays in the gap list.

## zernike_with_gradient

**Calculates:** the triple `(Z, dZ/dx, dZ/dy)` at the point `(x, y)` in the unit disc.

**Equation:** `Z = N S(s) c(x, y)` with `s = x^2 + y^2`, `S(s) = (-1)^k P_k^(a,0)(1 - 2 s)` and `c = Re (x + i y)^a` for `m > 0`, `c = Im (x + i y)^a` for `m < 0`, `c = 1` for `m = 0`. Then `Z_x = N (2 x S'(s) c + S c_x)` and `Z_y = N (2 y S'(s) c + S c_y)`, with `S'(s) = -2 (-1)^k dP/du`; `c_x`, `c_y` follow from `d/dx (x + i y)^a = a (x + i y)^(a-1)` and `d/dy = i a (x + i y)^(a-1)`.

**Steps:** `check_nm`, `x` and `y` finite, `x^2 + y^2 <= 1` by `hypot`. Then `term_xy`: the Jacobi value and derivative; `(x + i y)^(a-1)` and `(x + i y)^a` by repeated complex multiplication; the three results. No division by `rho` occurs, so the values are finite at the centre.

**Range and errors:** `Error::InvalidInput` (names `x`, `y`, `m`), `Error::OrderTooLarge` (name `n`).

**Source and derivation:** the chain and product rules are complete, but the Jacobi form has no read source (see `zernike_radial`). The function stays in the gap list.

## osa_to_nm

**Calculates:** the pair `(n, m)` of the OSA/ANSI single index `j` (counted from 0).

**Equation:** `j = (n (n + 2) + m) / 2`. Each `n` is a block of `n + 1` indices that starts at `n (n + 1) / 2`; `m` rises from `-n` in steps of 2.

**Steps:** `n = floor((sqrt(8 j + 1) - 1) / 2)` by an integer square root (`block_of`); check `n <= MAX_ORDER`; `m = 2 j - n (n + 2)`, computed in 128 bits.

**Range and errors:** `Error::OrderTooLarge` (name `j`) when the block degree is above `MAX_ORDER`; `Error::InvalidInput` (name `j`) when `m` does not fit.

**Source:** this is the rule adopted by the crate, written as a definition. The name of the convention was not checked in a source read here.

## nm_to_osa

**Calculates:** the OSA/ANSI index `j` of `(n, m)`.

**Equation:** `j = (n (n + 2) + m) / 2`.

**Steps:** `check_nm`; evaluate the equation in 128 bits; check that it fits.

**Range and errors:** as `check_nm`; `Error::OrderTooLarge` (name `j`) if the index does not fit.

**Source:** as `osa_to_nm`.

## noll_to_nm

**Calculates:** the pair `(n, m)` of the Noll single index `j` (counted from 1).

**Equation:** with `p0 = j - 1`: `n` is the largest integer with `n (n + 1) / 2 <= p0`; the position in the block is `p = p0 - n (n + 1) / 2`. `|m| = 2 ceil(p / 2)` for even `n`, and `|m| = 2 floor(p / 2) + 1` for odd `n`. The sign of `m` is `+` when `|m| = 0` or `j` is even, and `-` when `j` is odd.

**Steps:** reject `j = 0`; find `n` with `block_of` and check `n <= MAX_ORDER`; compute `p`, `|m|` and the sign by the rules above.

**Range and errors:** `Error::InvalidInput` (name `j`) for `j = 0` or when `m` does not fit; `Error::OrderTooLarge` (name `j`).

**Source:** this is the rule adopted by the crate, written as a definition (the first 15 terms are in `docs/expansion/zernike-polynomials-rs.md`). The name of the convention was not checked in a source read here.

## nm_to_noll

**Calculates:** the Noll index `j` of `(n, m)`.

**Equation:** the inverse of `noll_to_nm`. With `base = n (n + 1) / 2`: for `m = 0`, `j = base + 1`. Otherwise two indices share `|m|`; the first candidate is `base + |m|`, and `j` is that value or the next one so that `j` is even for `m > 0` and odd for `m < 0`.

**Steps:** `check_nm`; the rule above in 64-bit integers; check that the index fits.

**Range and errors:** as `check_nm`; `Error::OrderTooLarge` (name `j`) if the index does not fit.

**Source:** as `noll_to_nm`.

## zernike_wavefront

**Calculates:** `W(rho, theta) = sum_i c_i Z_i(rho, theta)`, in the unit of the coefficients.

**Steps:** check that the coefficients are finite, `rho` in `[0, 1]`, `theta` finite; for each `i` convert the index (`osa_to_nm` for OSA, `noll_to_nm(i + 1)` for Noll) and add `c_i * zernike(n, m, rho, theta, norm)`, in the order of `i`.

**Range and errors:** the errors of `zernike` and of the index conversion; `Error::InvalidInput` (name `coeffs`) for a nonfinite coefficient.

**Source:** the sum is the definition of a wavefront in this basis; the terms are those of `zernike`.

## zernike_wavefront_with_gradient

**Calculates:** `(W, dW/dx, dW/dy)` at the point `(x, y)` in the unit disc.

**Steps:** the checks of `zernike_with_gradient` and of the coefficients; for each `i` convert the index and add `c_i` times the triple of `term_xy` to the three sums. The derivative of a sum is the sum of the derivatives.

**Range and errors:** as `zernike_with_gradient`.

**Source:** the definition of the sum; the terms are those of `zernike_with_gradient`.

## zernike_fit_work_len

**Calculates:** the length of the work slice that `zernike_fit` needs for `ncoeffs` coefficients: `(ncoeffs + 1)^2` (saturating).

**Steps:** `ncoeffs + 1` squared, with saturating multiplication. The split is `ncoeffs^2` for the triangular factor `R`, `ncoeffs` for the transformed right side `d`, and `ncoeffs` for one row of the design matrix; `(c + 1)^2 = c^2 + 2c + 1`, so one element is spare.

**Range and errors:** none.

**Source:** the definition of the layout of `zernike_fit`.

## zernike_fit

**Calculates:** the coefficients `c` that minimise `sum_p (sum_i c_i Z_i(x_p, y_p) - v_p)^2` for the points `p`, in the unit of the values.

**Equation:** least squares `min || A c - v ||`, with `A[p][i] = Z_i(x_p, y_p)`.

**Steps:**

1. Check the lengths (`xs`, `ys`, `values` equal; `work` at least `zernike_fit_work_len`), at least as many points as coefficients, each point in the unit disc and each value finite.
2. Clear the work area; split it into `R` (`nc x nc`, upper triangular), `d` and one row.
3. For each point: compute its row of `A` with `term_xy`; for `i = 0 .. nc-1` skip a zero entry, else make the Givens rotation `h = hypot(R_ii, a_i)`, `c = R_ii / h`, `s = a_i / h`, set `R_ii = h`, rotate the rest of the row of `R` with the rest of the new row, and rotate `d_i` with the value `b`.
4. Tolerance `tol = max_i |R_ii| * eps * nc`.
5. Back substitution from the last coefficient: `c_i = (d_i - sum_{j>i} R_ij c_j) / R_ii`; if `|R_ii| <= tol` the error is `points do not fix the coefficients`.

**Range and errors:** `Error::LengthMismatch` (names `ys`, `values`, `work`), `Error::InvalidInput` (names `points`, `values`, `x`, `y`), `Error::EmptySlice`.

Derivation (complete): an orthogonal map `Q` keeps the Euclidean norm, so `|| A c - v || = || Q A c - Q v ||`. A Givens rotation `[[c, s], [-s, c]]` with `c = r / h`, `s = a / h`, `h = sqrt(r^2 + a^2)` is orthogonal (`c^2 + s^2 = 1`) and maps `(r, a)` to `(h, 0)`. Applying one rotation for each entry of each new row gives `Q A = [R; 0]` with `R` upper triangular and `Q v = [d; e]`. Then `|| A c - v ||^2 = || R c - d ||^2 + || e ||^2`, which is smallest when `R c = d` (if `R` has no zero on the diagonal), and back substitution solves it. The rank test `tol` is a choice of the code, not a result of the derivation.

## zernike_rms

**Calculates:** the root-mean-square wavefront error over the unit disc without the piston term (`n = 0`), in the unit of the coefficients.

**Equation:** `rms = sqrt(sum_{n_i > 0} c_i^2 w_i)`, `w_i = 1` for `Orthonormal`, and `w_i = 1 / (g (n_i + 1))` for `Unit`, with `g = 1` for `m = 0` and `g = 2` otherwise.

**Steps:** check the coefficients; for each `i` convert the index; skip `n = 0`; add `c_i^2 w_i`; return the square root.

**Range and errors:** `Error::InvalidInput` (name `coeffs`) and the index errors.

Derivation (complete): start from the stated facts that the terms `Z_i` are orthogonal on the disc and that the `Orthonormal` terms have mean square 1 (the definition of that normalisation, tested but not proved here). Then `mean(W^2) = sum_i c_i^2 mean(Z_i^2) = sum_i c_i^2`. A `Unit` term is an `Orthonormal` term divided by the factor `N_i = sqrt(g (n_i + 1))`, so its mean square is `1 / (g (n_i + 1))`. The piston `Z_0^0` is the constant 1 (`Unit`) and every other term is orthogonal to it, so it carries the whole mean; the variance, the mean square without the mean, is the sum without the `n = 0` term.

## zernike_rms_total

**Calculates:** the root-mean-square value of the wavefront over the disc including the piston term.

**Equation and steps:** as `zernike_rms`, but the `n = 0` term is kept in the sum.

**Range and errors:** as `zernike_rms`.

Derivation (complete): as the derivation of `zernike_rms`, with `mean(W^2) = sum_i c_i^2 mean(Z_i^2)` over all terms.
