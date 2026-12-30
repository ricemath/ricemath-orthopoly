# Release notes

## Unreleased

<!-- parts -->
- CI: the GitHub gate check runs with corrected tool versions from the updated shared image.

- R: the package links the static library of the C library, so it loads after the build folder is removed. The "Side by side" example of the R page now runs, and a test runs the examples of the R page in order.
- Pages: new pages for Kotlin, PHP, Swift and Visual Basic (package in preparation); the Languages line of every page links them; `tools/gate.sh` runs a `gate.sh` of each folder when it exists.
- C library: the shared library now records only its name (not the build folder), so a program linked with it starts from any install folder on Linux and macOS.
- Python: `Family` is now one integer enum (`enum.IntEnum`) in both the compiled and the ctypes form, as the docs and type stub say. Its members are real integers, so `isinstance(op.Family.JACOBI, int)` is true, they pickle and copy, and you can pass a member or a plain integer to any function with the same result. An unknown integer gives the same error in both forms.
- Tests (Python): new `python/pyo3/tests/test_family.py` checks the enum in both forms and a stub test that finds a missing name, a missing member and a member that is not an int.
- Tests (zernike): `invalid_index_inputs_give_errors` no longer expects `OrderTooLarge` for `usize::MAX / 4` on every width: that index has order about 46340 on a 32-bit system, below `MAX_ORDER`. The `OrderTooLarge` check now runs on 64-bit systems only (`index_above_max_order_gives_order_too_large`, index 2^40); `largest_32_bit_index_gives_index_back` checks that `u32::MAX` (order 92681, the largest index of a 32-bit system) gives a pair that gives the index back, with the expected (n, m) computed in u64. No library result changes.
- Tests (capi): the C tests `measured`, `propagate`, `page_examples` and `c_release` build the static library through one helper (`capi/tests/capi_lib/`) into `<repository>/target/capi-tests`, so they pass whatever `CARGO_TARGET_DIR` or `CARGO_BUILD_TARGET` is set; a failed build or an empty `nm` listing fails the test with the error text and the path of the library. No test is removed or skipped.
- Tests (capi): the exported-symbol check of `capi/tests/measured.rs` reads `nm` through one helper (`capi/tests/nm_names/`) that takes the defined global names of the Linux and the macOS form, removes the leading `_` only on Apple targets, and reads the listing also after an error exit. The check now runs on musl (Alpine) too, where it was skipped; a missing symbol or an empty listing still fails. Tests of the helper use fixed texts of both forms. No library result changes.
- CI: the gate and `release-ci.yml` (native, Alpine and emulated jobs) run the tests of the core crate from the unpacked `.crate` package, with no python3, node or git; `Cargo.toml` `include` leaves out the tests that read repository files or start other programs. Tests that no longer run in the package, and run in the gate and in the other crates' jobs only: `bibliography_check`, `bindings_uncertainty_docs`, `cobol_functions`, `cobol_uncertain`, `cobol_uncertain_coverage`, `docs_functions`, `fortran_r_functions`, `function_coverage`, `java_release`, `uncertain_guide`, `validation_report_coverage`, `wheels_manylinux`; on the platforms, `capi` tests `c_release`, `c_release_workflow` and `page_examples` no longer run.
- Rust API change (for release 0.2.0): `Measured`, `Warning`, `WarningKind`, `Uncertain`, `Unavailable` and `Field` are now the shared types of `ricemath-core` (`ricemath_core::measured`), re-exported at the same paths, so a measured value goes between the ricemath libraries with no conversion; `Fraction` is also re-exported, for `Measured::from_fraction`. `Measured::new` gives the shared error (`From` it into `UncertainError` with `?`, same texts); the fields of `Uncertain` and `Unavailable` are unchanged; `Measured` is read with `value()` and `std_dev()`. The new dependency is `ricemath-core` (alias `num_core`), through a checked copy in `vendor/generated/num-core/` until version 0.1.3 is published. No value, warning or error text changes; the C, WebAssembly and Python results are the same.
- R, Fortran, COBOL and Excel XLL: `recurrence_coefficients_u` and `recurrence_coefficients_propagate` are in the language packages (R `op_recurrence_coefficients_u` and `op_recurrence_coefficients_propagate`; the Fortran generic `rm_orthopoly_recurrence_coefficients` with measured arguments; the COBOL `_propagate` call, now with a test; the XLL function `ORTHOPOLY.RECURRENCE_COEFFICIENTS_U`). Their tests replay the recurrence rows of `tests/data/uncertain_reference.tsv` and no test skips them by name.
- Rust: an overflow of the shared recurrence (`recur::fill`, `value`, `value_and_derivative`) takes its sign only from ordered factors, never from the sign bit of a NaN coefficient; `jacobi_p_with_derivative` and `jacobi_p_all` now return the same signed infinity on every platform where order 2 overflows (for example alpha = beta = 1e200). Finite results do not change; new test `tests/jacobi_overflow_sign.rs`.
- CI: the `gate` workflow runs on pushes only to `main`, `dev-*`, `release/**` and tags, and on pull requests; a newer push cancels the older run of the same branch, except for tags and `release/` branches.
- Rust: `ricemath_orthopoly::uncertain::recurrence_coefficients_u` and `recurrence_coefficients_propagate` take the real parameters of a `Family` as measured numbers (alpha, beta, lambda) and return `alpha_k` and `beta_k` with the standard deviation and the exact gradient of each; they are reached through the module path only, with no crate-root re-export. Plain calls do not change.
- Excel add-in: the associated Legendre functions, spherical harmonics and Zernike polynomials now have 24 custom functions in `excel/` (`ORTHOPOLY.ASSOC_LEGENDRE_P`, `ORTHOPOLY.COMPLEX_SPHERICAL_HARMONIC`, `ORTHOPOLY.ZERNIKE`, `ORTHOPOLY.ZERNIKE_FIT` and others; a result with several values is a row, `phase`, `norm` and `order` are optional numbers); a Node test compares them with `tests/fixtures/assoc_legendre.tsv` and `zernike.tsv`, and `docs/excel.md` has a section with a checked example for each.
- WebAssembly and JavaScript: the associated Legendre functions, spherical harmonics and Zernike polynomials now have members of `o.f64` and `o.f32` in `wasm/js` (objects for results with several values, `phase`, `norm` and `order` as options); the fixture replay compares them with the reference files.
- C#, Java, Python (ctypes): the associated Legendre functions, spherical harmonics and Zernike polynomials of the C library now have methods in C# and Java (`double` and `float`) and functions in Python; tests compare them with `tests/fixtures/assoc_legendre.tsv` and `zernike.tsv`.
- C#: each polynomial method (value and `WithDerivative`) and `RecurrenceCoefficients` has an overload with the same name that takes `Measured(Value, StdDev)` for each real input and returns a `MeasuredResult` (value, standard deviation, gradient, warnings) over the C `_propagate` functions; `Measured.Exact` is for an exact input; the `...Propagate` methods take spans and a correlation matrix; new error kinds `BadStdDev`, `BadCorrelation` and `Unavailable`. Plain calls do not change. Tests: overload resolution of plain double and float calls, replay of `tests/data/uncertain_reference.tsv`, and the README example.
- Ada: the generic packages `Ricemath_Orthopoly_Gauss_Classical` (`Gauss_Hermite`, `Gauss_Hermite_E`, `Gauss_Laguerre`, `Gauss_Gen_Laguerre`, `Gauss_Gegenbauer`, `Gauss_Jacobi`) and `Ricemath_Orthopoly_Gauss_Lobatto` (`Gauss_Lobatto_Legendre`, `Gauss_Radau_Legendre`) with replay tests; the Ada user page no longer lists them as missing.
- Tests: a test that starts another program (`cc`, `c++`, `python3`, `nm`) prints `SKIP: <program> is not installed` and passes when the program is missing, so `cargo test` runs with Rust only. With `RICEMATH_REPO_TESTS=1` a missing program fails the test; `tools/gate.sh` now exports it before the first `cargo test`. Tests that run a C compiler or a tool of this repository are for Unix only.
- Gate: new check `tools/check_function_coverage.py` compares the C header function list with `cobol/`, `fortran/` and `r/`. A missing function needs a one-line reason in the tool; a stale or unknown reason fails. See `docs/contributing.md`.
- COBOL: new test `tests/cobol_uncertain_coverage.rs` computes, on each run, the functions with a `_u` or `_propagate` form in `capi/include/` and names those with no -U entry in `cobol/`. It finds none missing today. The gate runs it as its own step, and a test on a temporary copy of `cobol/` with one entry removed shows that the check names the removed function.

- Python: the workflow `wheels.yml` builds a source package that needs no built C library and wheels for free-threaded Python 3.14t (feature `free-threaded`); the artifacts are named `extra-...` and are not published.
- COBOL: a user page `cobol/README.md` for every C call (series, recurrence, Gauss-from-recurrence, family and the all-orders and derivative calls are called directly with `CALL`, so no wrapper is needed); new test `cobol/tests/test_series.cob` and example `error.cob`; the gate runs the tests of `fortran/` and `cobol/`. The `_u` calls pass a structure by value and are named on the page as not available in COBOL (use `_propagate`).
- COBOL: the user page now has sections for `chebyshev_u_propagate`, `version` and `max_order` and names `chebyshev_u_u` in the list of calls that need a structure by value; new test `cobol/tests/test_info.cob` and `tests/cobol_functions.rs` check that each C function is on the page or has a reason.
- COBOL: copybook `rm-uncertain.cpy`, the example `uncertain.cob` and a user page for the measured `_propagate` calls; plain calls do not change.
- C archive: the release has an archive for Windows on ARM64 (`aarch64-pc-windows-msvc`) and extra archives for Linux and Windows x86-64 at levels `x86-64-v3` and `x86-64-v4` (built without fused multiply-add and replayed against the baseline results); the normal archives do not change.
- R: the README names which of `op_eval_all` and `op_eval_derivative` stands for each C function `<name>_all` and `<name>_with_derivative`; no new function is needed.
- Rust: new module `zernike` with radial and full Zernike polynomials, derivatives in x and y, Noll and OSA/ANSI index maps, wavefront evaluation, a least-squares fit and the rms wavefront error; other languages follow.
- Rust: new module `assoc_legendre` with associated Legendre functions (plain, orthonormal, Schmidt), angle derivatives, full tables and real and complex spherical harmonics at one point; other languages follow.
- C#: the NuGet package `RiceMath.Orthopoly` holds the C library for six platforms. The workflow `nuget.yml` builds, tests and publishes it on a `v*` tag.
- C archive: the prebuilt archive has the optional header `ricemath_orthopoly_uncertain.h` next to the plain header; the release workflow checks its listing and compiles it in C99 and C++11.
- C library: optional header `ricemath_orthopoly_measured.h` with measured calls `rm_orthopoly_<name>_u` and `rm_orthopoly_<name>_f32_u` for the polynomial functions and their `_with_derivative` forms. The plain header and the plain results do not change.
- Ada: the generic package `Ricemath_Orthopoly_Uncertain` has same-name overloads of the polynomial functions that take `Measured` inputs (value and `Std_Dev`) and return the value, the standard deviation, the gradient and a note. Plain calls do not change.

## Rust 0.1.2 and Python 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

## Python 0.1.1 (2026-12-13)

- First Python release: the package `pyrmathorthopoly` on PyPI. It calls the Rust core, so it gives the same results as the Rust crate.

## JavaScript 0.1.1 (2026-12-11)

- First JavaScript and TypeScript release: the package `@ricemath/orthopoly` on npm. It runs the Rust core as WebAssembly, so it gives the same results as the Rust crate.

## Rust 0.1.1 (2026-12-08)

- The version number of the crate is now 0.1.1, the same as in the Python and JavaScript packages. The functions do not change.

## Rust 0.1.0 (2026-12-08)

First release of the crate `ricemath-orthopoly` on crates.io.

- Polynomial values for `f32` and `f64`: `legendre_p`, `chebyshev_t`, `chebyshev_u`, `hermite_h`, `hermite_he`, `laguerre_l`, `gen_laguerre_l`, `gegenbauer_c` and `jacobi_p`. Each has a form with the derivative (`_with_derivative`) and a form that fills a list of orders (`_all`). This makes 27 functions.
- Recurrence coefficients of each family: `recurrence_coefficients` and `recurrence_table`.
- Gauss rules (nodes and weights): `gauss_legendre`, `gauss_chebyshev_t`, `gauss_chebyshev_u`, `gauss_lobatto_legendre`, `gauss_radau_legendre`, `gauss_from_recurrence`, `gauss_hermite`, `gauss_hermite_e`, `gauss_laguerre`, `gauss_gen_laguerre`, `gauss_gegenbauer` and `gauss_jacobi`.
- Sums of series: `chebyshev_series` and `legendre_series`.
- Recurrence coefficients of a list of weighted points: `stieltjes` and `lanczos`.
- All 45 functions are at the top level of the crate and in their modules. The types `Float`, `Family` and `Error`, and the constant `MAX_ORDER`, are public.
- The crate works without the standard library (`no_std`), makes no memory requests, has no unsafe code in the default build and uses only `libm` as a dependency.
- The optional feature `simd` turns on fast batch code. The default build uses plain scalar code.
- Results are checked against high-precision values and against a second source. The [measured report](docs/validation-report.json) shows the accuracy for both number types.
- The repository also holds a C library (`capi/`), a WebAssembly module (`wasm/`), and pages for Go, Perl, MATLAB and Octave, and Excel. These are in the repository and are not in a package registry.
- Python: `Family` is now the same integer enum in compiled and ctypes use, so enum members and plain integer codes work the same way.
