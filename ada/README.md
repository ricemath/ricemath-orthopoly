# Ada orthogonal polynomials

The native Ada 2022 package provides generic `Float` and `Long_Float` routines.
See the [Ada guide](../docs/ada.md) for installation, result types, and every
function, including associated Legendre functions, spherical harmonics, family
properties, and Zernike evaluation, indexing, fitting and wavefront operations.

Build with `gprbuild -P ada/ricemath_orthopoly.gpr`. Run the AUnit suite from the
repository root with `gprbuild -p -j2 -eI3 -P ada/tests/tests.gpr run_tests.adb`
and `target/ada/bin/run_tests`. Build output belongs in `target/ada`.
