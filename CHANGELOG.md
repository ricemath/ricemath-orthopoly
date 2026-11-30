# Changelog

## Unreleased

- Repository seeded from the ricemath-fluid-friction seed (gate, rules, licences).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Error`, `MAX_ORDER`, `Family`, the input checks,
  and the forward three-term recurrence with its derivative and a signed-infinity overflow rule.
- Legendre `P_n` and Chebyshev `T_n`, `U_n`: value, value with derivative and fill form, with unit tests and
  the replay of every fixture row (f64 and f32).
- Stub modules and specs for the other 36 routines; fixtures for all of them with an mpmath oracle and scipy
  values; fixture and spec checks in the gate.
