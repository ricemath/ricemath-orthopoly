# Benchmarks of the batch API

SIMD timings require the opt-in `simd` feature; without it the benchmark reports `scalar`.

Rerun with:

```sh
cargo bench --offline --locked --features simd --bench batch -- --write docs/benchmarks.md --note "$(rustc -V)"
```

For scalar-only timings, run without the feature:

```sh
cargo bench --offline --locked --bench batch -- --write docs/benchmarks.md --note "$(rustc -V)"
```

Points: `x_k = -1 + 2 * k / lanes` for `0 <= k < lanes`. Legendre and Jacobi (`alpha = 0.5`, `beta = -0.5`) use `eval_batch`, order 50. Chebyshev uses `chebyshev_series_batch`, 64 coefficients `c_j = 1 / (j + 1)`.

For f64 and f32, each row reports the median of 7 runs in nanoseconds per lane. The three ways are the scalar loop (`legendre_p`, `jacobi_p`, or `chebyshev_series` per point), batch with the scalar kernel, and batch with the SIMD kernel. Allocations and bit checks precede timing; inputs and outputs pass through `black_box`. Each batch way runs in a fresh child process because kernel selection is cached. The scalar child sets `RICEMATH_ORTHOPOLY_BATCH_KERNEL=scalar` (kernel: scalar); the SIMD child removes the override. A target without SIMD reports its scalar fallback.

Machine: x86_64, 2 logical CPUs, features: avx2, fma, kernel: x86-64-v3 avx2, rustc 1.100.1 (20ddd0171 2026-11-25)

SIMD speed-up is batch scalar kernel time divided by batch SIMD kernel time.

| routine | type | lanes | scalar loop ns/lane | batch scalar kernel ns/lane | batch SIMD kernel ns/lane | SIMD speed-up |
|---|---|---|---|---|---|---|
| Legendre | f64 | 1000 | 322.621 | 184.486 | 178.718 | 1.032 |
| Legendre | f64 | 100000 | 283.546 | 255.667 | 272.550 | 0.938 |
| Legendre | f32 | 1000 | 246.049 | 153.722 | 133.059 | 1.155 |
| Legendre | f32 | 100000 | 248.450 | 154.547 | 87.495 | 1.766 |
| Jacobi | f64 | 1000 | 533.468 | 163.190 | 164.917 | 0.990 |
| Jacobi | f64 | 100000 | 472.309 | 164.897 | 165.961 | 0.994 |
| Jacobi | f32 | 1000 | 363.216 | 154.567 | 90.000 | 1.717 |
| Jacobi | f32 | 100000 | 363.449 | 156.203 | 90.758 | 1.721 |
| Chebyshev series | f64 | 1000 | 356.066 | 51.596 | 31.904 | 1.617 |
| Chebyshev series | f64 | 100000 | 358.722 | 52.452 | 32.059 | 1.636 |
| Chebyshev series | f32 | 1000 | 352.279 | 27.560 | 20.576 | 1.339 |
| Chebyshev series | f32 | 100000 | 353.971 | 24.634 | 23.535 | 1.047 |

The SIMD kernel is slower than the scalar kernel for: Legendre f64, 100000 lanes; Jacobi f64, 1000 lanes; Jacobi f64, 100000 lanes.

Numbers vary per machine; the gate does not compare them. Every batch result equals the scalar routine bit for bit on every target. Before timing each way, the harness checks every lane against the scalar loop and exits with the lane index on a mismatch.

Measured plain implementation: `0ad6cecef43b433da668a069a99563560ab0aa71` (library sources unchanged).

## Plain scalar calls

Run `nice -n 10 cargo bench --offline --locked -j 2 --bench plain_calls`. Release profile; median of 7 runs, 100000 calls each; black_box inputs, order and output. Order 50; x = -0.75 + (k % 1024)/1024; Jacobi alpha=0.5, beta=-0.5. Timings include input construction and validation, with no allocation in the timed loop. No speed threshold is enforced.

Legendre, Chebyshev T and Jacobi represent the common plain evaluation workload; usage telemetry is not collected.

Function | Type | Median ns/call
--- | --- | ---
`legendre_p` | f64 | 378.885
`legendre_p` | f32 | 2496.369
`chebyshev_t` | f64 | 137.235
`chebyshev_t` | f32 | 137.993
`jacobi_p` | f64 | 648.874
`jacobi_p` | f32 | 2571.949
