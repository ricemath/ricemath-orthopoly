# Methods of src/assoc_legendre.rs

What the code does, for each public function that is not a same-as form. Checked by `tools/bibliography.py --check`.

## assoc_legendre_p

**Calculates:** the associated Legendre function `P_l^m(x)`, `x = cos(theta)` (dimensionless), with the phase `(-1)^m` for `Phase::CondonShortley` and without it for `Phase::Omitted`.

**Equation:** `P_l^m(x) = (1-x^2)^(m/2) d^m P_l(x)/dx^m`, times `(-1)^m` with the phase.

**Steps:** the sectorial value `P_m^m = (2m-1)!! (1-x^2)^(m/2)` is built in a normalised copy, then `P_{m+1}^m = (2m+1) x P_m^m`, then the recurrence `(l-m) P_l^m = (2l-1) x P_{l-1}^m - (l+m-1) P_{l-2}^m`. A power-of-two exponent kept next to the values stops underflow and overflow. The scale factor of the normalisation is applied at the end.

**Range and errors:** `Error::OrderTooLarge` (name `l`) when `l > MAX_ORDER`; `Error::InvalidInput` (name `m`) when `m > l`; `Error::InvalidInput` (name `x`) when `x` is NaN, infinite or outside `[-1, 1]`.

**Derivation (complete) (not yet written):** the recurrence is stated but not derived from the definition here, and no source was read. Not complete.

## assoc_legendre_p_orthonormal

**Calculates:** `sqrt((2l+1)/(4 pi) (l-m)!/(l+m)!) P_l^m(x)`.

**Equation:** as `assoc_legendre_p`, times the orthonormal factor.

**Steps:** the sectorial value `P_m^m = (2m-1)!! (1-x^2)^(m/2)` is built in a normalised copy, then `P_{m+1}^m = (2m+1) x P_m^m`, then the recurrence `(l-m) P_l^m = (2l-1) x P_{l-1}^m - (l+m-1) P_{l-2}^m`. A power-of-two exponent kept next to the values stops underflow and overflow. The scale factor of the normalisation is applied at the end.

**Range and errors:** `Error::OrderTooLarge` (name `l`) when `l > MAX_ORDER`; `Error::InvalidInput` (name `m`) when `m > l`; `Error::InvalidInput` (name `x`) when `x` is NaN, infinite or outside `[-1, 1]`.

**Derivation (complete) (not yet written):** the recurrence is stated but not derived from the definition here, and no source was read. Not complete.

## assoc_legendre_p_schmidt

**Calculates:** `sqrt((2 - delta_m0) (l-m)!/(l+m)!) P_l^m(x)` (Schmidt semi-normalised).

**Equation:** as `assoc_legendre_p`, times the Schmidt factor.

**Steps:** the sectorial value `P_m^m = (2m-1)!! (1-x^2)^(m/2)` is built in a normalised copy, then `P_{m+1}^m = (2m+1) x P_m^m`, then the recurrence `(l-m) P_l^m = (2l-1) x P_{l-1}^m - (l+m-1) P_{l-2}^m`. A power-of-two exponent kept next to the values stops underflow and overflow. The scale factor of the normalisation is applied at the end.

**Range and errors:** `Error::OrderTooLarge` (name `l`) when `l > MAX_ORDER`; `Error::InvalidInput` (name `m`) when `m > l`; `Error::InvalidInput` (name `x`) when `x` is NaN, infinite or outside `[-1, 1]`.

**Derivation (complete) (not yet written):** the recurrence is stated but not derived from the definition here, and no source was read. Not complete.

## assoc_legendre_p_with_dtheta

**Calculates:** the pair `(P_l^m, dP_l^m/dtheta)` for the colatitude `theta` in radians.

**Equation:** `d/dtheta P_l^m(cos theta)`; computed from the derivative of the same recurrence, so there is no division by `sin(theta)` and the result is finite at the poles.

**Steps:** the sectorial value `P_m^m = (2m-1)!! (1-x^2)^(m/2)` is built in a normalised copy, then `P_{m+1}^m = (2m+1) x P_m^m`, then the recurrence `(l-m) P_l^m = (2l-1) x P_{l-1}^m - (l+m-1) P_{l-2}^m`. A power-of-two exponent kept next to the values stops underflow and overflow. The scale factor of the normalisation is applied at the end.

**Range and errors:** `Error::OrderTooLarge` (name `l`), `Error::InvalidInput` (name `m`) when `m > l`, and `Error::InvalidInput` (name `theta`) when `theta` is not finite or outside `[0, pi]`.

**Derivation (complete) (not yet written):** the recurrence is stated but not derived from the definition here, and no source was read. Not complete.

## assoc_legendre_p_orthonormal_with_dtheta

**Calculates:** the orthonormal pair `(N P_l^m, d(N P_l^m)/dtheta)`.

**Equation:** as `assoc_legendre_p_with_dtheta` with the orthonormal factor `N`.

**Steps:** the sectorial value `P_m^m = (2m-1)!! (1-x^2)^(m/2)` is built in a normalised copy, then `P_{m+1}^m = (2m+1) x P_m^m`, then the recurrence `(l-m) P_l^m = (2l-1) x P_{l-1}^m - (l+m-1) P_{l-2}^m`. A power-of-two exponent kept next to the values stops underflow and overflow. The scale factor of the normalisation is applied at the end.

**Range and errors:** `Error::OrderTooLarge` (name `l`), `Error::InvalidInput` (name `m`) when `m > l`, and `Error::InvalidInput` (name `theta`) when `theta` is not finite or outside `[0, pi]`.

**Derivation (complete) (not yet written):** the recurrence is stated but not derived from the definition here, and no source was read. Not complete.

## assoc_legendre_p_schmidt_with_dtheta

**Calculates:** the Schmidt pair `(N P_l^m, d(N P_l^m)/dtheta)`.

**Equation:** as `assoc_legendre_p_with_dtheta` with the Schmidt factor `N`.

**Steps:** the sectorial value `P_m^m = (2m-1)!! (1-x^2)^(m/2)` is built in a normalised copy, then `P_{m+1}^m = (2m+1) x P_m^m`, then the recurrence `(l-m) P_l^m = (2l-1) x P_{l-1}^m - (l+m-1) P_{l-2}^m`. A power-of-two exponent kept next to the values stops underflow and overflow. The scale factor of the normalisation is applied at the end.

**Range and errors:** `Error::OrderTooLarge` (name `l`), `Error::InvalidInput` (name `m`) when `m > l`, and `Error::InvalidInput` (name `theta`) when `theta` is not finite or outside `[0, pi]`.

**Derivation (complete) (not yet written):** the recurrence is stated but not derived from the definition here, and no source was read. Not complete.

## complex_spherical_harmonic

**Calculates:** the complex spherical harmonic `Y_l^m(theta, phi)` as `(re, im)`, `theta` and `phi` in radians.

**Equation:** `Y_l^m = N_lm P_l^|m|(cos theta) e^(i m phi)`; with the phase `Y_l^(-m) = (-1)^m conj(Y_l^m)`, without it `Y_l^(-m) = conj(Y_l^m)`.

**Steps:** the sectorial value `P_m^m = (2m-1)!! (1-x^2)^(m/2)` is built in a normalised copy, then `P_{m+1}^m = (2m+1) x P_m^m`, then the recurrence `(l-m) P_l^m = (2l-1) x P_{l-1}^m - (l+m-1) P_{l-2}^m`. A power-of-two exponent kept next to the values stops underflow and overflow. The scale factor of the normalisation is applied at the end.

**Range and errors:** `Error::OrderTooLarge` (name `l`), `Error::InvalidInput` (names `m` when `|m| > l`, `theta` outside `[0, pi]`, `phi` not finite).

**Derivation (complete) (not yet written):** the recurrence is stated but not derived from the definition here, and no source was read. Not complete.

## real_spherical_harmonic

**Calculates:** the real spherical harmonic: for `m > 0` `sqrt(2) N_lm P_l^m(cos theta) cos(m phi)`, for `m < 0` `sqrt(2) N_l|m| P_l^|m| sin(|m| phi)`, for `m = 0` `N_l0 P_l(cos theta)`.

**Equation:** as given in the calculation line.

**Steps:** the sectorial value `P_m^m = (2m-1)!! (1-x^2)^(m/2)` is built in a normalised copy, then `P_{m+1}^m = (2m+1) x P_m^m`, then the recurrence `(l-m) P_l^m = (2l-1) x P_{l-1}^m - (l+m-1) P_{l-2}^m`. A power-of-two exponent kept next to the values stops underflow and overflow. The scale factor of the normalisation is applied at the end.

**Range and errors:** as `complex_spherical_harmonic`.

**Derivation (complete) (not yet written):** the recurrence is stated but not derived from the definition here, and no source was read. Not complete.
