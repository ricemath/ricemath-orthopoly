# pyrmathorthopoly

Orthogonal polynomials (Legendre, Chebyshev, Hermite, Laguerre, Gegenbauer, Jacobi) and
Gauss quadrature rules in f64 and f32. The package calls the C library of the Rust crate
`ricemath-orthopoly` through ctypes; the wheel holds that library, and the package has no
runtime dependency.

```sh
pip install pyrmathorthopoly
```

```python
import pyrmathorthopoly as op
```

Licence: MIT OR Apache-2.0. Repository and guide:
<https://github.com/ricemath/ricemath-orthopoly-rust> (`docs/python.md`).
