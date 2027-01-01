Continue the existing C number forms implementation and resolve the retained COBOL coverage failure.
Read repository rules and inspect the existing missing-name mechanism before editing.
Run focused coverage tests and applicable generator/lint checks; the whole gate is reserved for the factory.
Preserve existing plain-function behavior and generated fixture data.
Reproduced the retained COBOL failure at assoc_legendre_p_i64; the shared coverage page already defers ratio/i64 forms, but older page tests do not recognize them. mw-test cannot collect this Rust project (unsupported --collect-only), so use focused cargo tests.
Updated COBOL, Fortran and R page checks to defer only number-form names with a declared plain C function, and added the stated reason to their pages. Shared number-form and 13-language coverage checks pass; correcting a reference-level compile error in the focused Rust checks.
COBOL, Fortran/R, uncertain coverage, number-form tool, function coverage and plain-API checks pass. Deferred exceptions now cover ratio/i64 only, preserving existing f32 coverage; C/PHP/Swift/Kotlin/MATLAB generator checks and user-page checks pass. Running C boundary tests and workspace clippy next.
