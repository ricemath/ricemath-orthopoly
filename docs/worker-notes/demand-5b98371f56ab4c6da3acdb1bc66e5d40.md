I will clear the JavaScript strict TypeScript findings with JSDoc types while preserving runtime behavior.
I will inspect the repository rules and current lint configuration before changing the wrapper.
I will run the strict TypeScript check before and after the change, then run the project gate.
I will keep fixtures, public declarations, arithmetic, and unrelated files unchanged.
Initial configured TypeScript check passes because the adjacent declaration shadows the JavaScript; an explicit source check will expose the missing types. The JavaScript has no baseline entry to lower.
The explicit strict source check now passes after JSDoc-only annotations and type assertions. I am adding a regression check to the existing Node type test so adjacent declarations cannot hide future source errors.
Workspace clippy and lint-standard checks pass. The regression check initially rejected an empty CLI --types argument; I replaced it with an isolated type root and preserved the optional-tsc behavior.
Full gate is running. The standalone Node type test reaches the missing WebAssembly artifact after its strict check; the gate builds that artifact before rerunning it. Public declarations and Rust baseline are unchanged.
Verified the runtime AST matches the base after removing comments and redundant parentheses. Compiler-API checks report exactly 69 original diagnostics and zero current diagnostics. The regression compiler process has a 30-second timeout.
The workspace fixture suite passed, and the no-default-features suite is progressing without failures. Review confirms only the wrapper, its existing Node type test, and the required worker notes changed.
No-std host tests, rustdoc, microcontroller build, and scalar batch tests pass. The gate is building and checking the aarch64 target before the C and WebAssembly checks.
The enhanced Node type check passes against the built WebAssembly module: all 3 exports, 9 declarations, and 48 routines match. C smoke passed all 569 checks. WebAssembly smoke and bitwise replay are running next.
WebAssembly smoke passed 40,665 checks; replay passed 14,724 f64 and 14,532 f32 calls with equal bits. The gate stopped at staticcheck because its default cache is read-only. I will rerun with writable temporary cache locations.
The gate rerun uses temporary writable caches. Its lint checks pass again; workspace and no-std checks are replaying before the remaining Go and Python steps.
The rerun still has no test failures. The explicit JavaScript regression passes with the built module; all public declaration files and baseline counts remain identical to the base.
The cache-adjusted rerun passed Rust, no-std, aarch64, C, and enhanced Node type checks. It is repeating WebAssembly smoke before the remaining Go and Python checks.
Writable caches resolved staticcheck: Go staticcheck/golangci-lint report zero issues and race tests pass. WebAssembly smoke and all bitwise replay calls pass again.
Go cross-builds pass. Python lint and all 92 ctypes tests pass. The gate is compiling and testing the pyo3 package; no source changes were needed outside the JavaScript scope.
Completed: the full cache-adjusted tools/gate.sh run ended with GATE GREEN, including 125 pyo3 tests. All 69 JavaScript findings are cleared, the runtime AST is unchanged, all replay bits match, and no JavaScript baseline entry existed to lower.
