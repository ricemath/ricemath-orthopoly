Continue the retained families lint refactor and resolve the fixture manifest review failure.
Inspect repository rules, generator provenance, and the existing implementation before changes.
Use the authorized fixture generator to refresh provenance; verify fixture values remain unchanged.
Run focused lint and fixture checks, then the declared project gate.
Reproduced the stale families.py manifest hash; focused Ruff check passes. Checking installed oracle dependencies before regenerating fixtures without changing values.
Oracle dependencies are available locally at the fixture versions; default Python differs from the recorded header. Looking for the recorded interpreter to avoid fixture header churn.
Started the unchanged fixture generator into target/oracle-refactory-3 using local mpmath/numpy/scipy. Will compare every generated table before copying its source-hash entry into MANIFEST.
Ruff and lint checker/self-test pass; the self-test intentionally prints rejected mutation diagnostics. Public Rust/C/JavaScript API paths match the dependency base. Generator is still running.
Generator has written initial tables and continues through Gauss references. Started required workspace clippy with offline locked dependencies and two build jobs.
