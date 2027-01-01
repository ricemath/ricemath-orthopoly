# MATLAB and Octave bindings

The `ricemath.orthopoly` package calls the C library through one MEX gateway.
See [the MATLAB user page](../docs/matlab.md) for installation, examples and errors.
Generated wrappers live in `generated/+ricemath/+orthopoly/`; regenerate them with
`python3 -I tools/matlab/gen_mex.py`. Do not edit generated files.

## Associated Legendre tables

| Function | Call | Result |
| --- | --- | --- |
| `assoc_legendre_p_all` | `(lmax, x, phase)` | Unnormalised packed column |
| `assoc_legendre_p_orthonormal_all` | `(lmax, x, phase)` | Orthonormal packed column |
| `assoc_legendre_p_schmidt_all` | `(lmax, x, phase)` | Schmidt semi-normalised packed column |

Each table contains `(lmax + 1) * (lmax + 2) / 2` values. The MATLAB index for
`(l, m)` is `l * (l + 1) / 2 + m + 1`, with `0 <= m <= l <= lmax`.
`x` is real and in `[-1, 1]`. Phase 0 includes the Condon–Shortley sign; phase 1
omits it. All three inputs are scalars. A `single` input selects the C f32 export;
otherwise the result is `double`.

## Zernike wavefronts, fitting and indices

All names below are members of `ricemath.orthopoly`. Index order is 0 for OSA
and 1 for Noll. Normalisation is 0 for unit rim radial values and 1 for
orthonormal values. Angles are in radians; coordinates refer to the unit disc.

| Function | Call | Result |
| --- | --- | --- |
| `zernike_nm_to_osa` | `(n, m)` | OSA index `j`, starting at 0 |
| `zernike_nm_to_noll` | `(n, m)` | Noll index `j`, starting at 1 |
| `zernike_osa_to_nm` | `(j)` | Struct with `n`, `m` |
| `zernike_noll_to_nm` | `(j)` | Struct with `n`, `m` |
| `zernike_wavefront` | `(coeffs, order, norm, rho, theta)` | Scalar wavefront |
| `zernike_wavefront_with_gradient` | `(coeffs, order, norm, x, y)` | Struct with `value`, `dx`, `dy` |
| `zernike_rms` | `(coeffs, order, norm)` | Scalar RMS without piston |
| `zernike_rms_total` | `(coeffs, order, norm)` | Scalar RMS with piston |
| `zernike_fit` | `(order, norm, xs, ys, values, ncoeffs)` | Fitted coefficient column |
| `zernike_fit_work_len` | `(ncoeffs)` | Number of real elements in the C fit workspace |

The coefficient vector starts with piston in both index orders. It may be a
row or column; results with one value are scalars. Gradient components use
Cartesian coordinates. The vectors `xs`, `ys` and `values` must have equal lengths;
`ncoeffs` chooses the fitted column length. The gateway allocates the fit workspace
and frees it after each call. The workspace query is exposed for C interoperability;
MATLAB callers do not pass a workspace. It returns `(ncoeffs + 1)^2` or raises
`order_too_large` when the length cannot be represented exactly as a double.

A `single` input selects f32 for wavefronts, RMS and fitting, including when other
inputs are double. Index conversion and workspace queries return double regardless
of input precision. Index converters support scalar expansion and array inputs as
other scalar wrappers do. Slice calls accept scalar parameters and real vectors.
Invalid shapes, fractional orders, invalid enum values and points outside the
unit disc raise `ricemath:orthopoly:<status>`. A fit with too few points or a
rank-deficient sample matrix also raises a library error.

## Validation

`tests/test_language_gaps.m` replays the generated associated Legendre and Zernike
references in `../tests/fixtures/`. It checks both precisions, normalisations,
index orders, table layout, coefficient recovery and rejected input. The existing
`tests/run_tests.m` discovers this test automatically. The full binding suite also
replays Rust fixture results and checks shapes, errors, documentation and packaging.
