Implement the assigned SIMD benchmark harness, generated measurements, format test, and README section.
Read the repository plan and allowed sources first; preserve core code, fixtures, dependencies, and gate scripts.
Start with a failing Rust document test, then check quick and full benchmarks and run the project gate.
The launcher owns commits; report measured speed-ups in the final handoff.
The new format tests failed on the absent harness/document as expected; implemented separate-process kernel measurements and the scoped README/Cargo additions, now checking clippy.
