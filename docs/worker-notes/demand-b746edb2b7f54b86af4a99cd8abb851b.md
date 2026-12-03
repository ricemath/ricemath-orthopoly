Continue the retained families lint refactor and resolve the fixture manifest review failure.
Inspect repository rules, generator provenance, and the existing implementation before changes.
Use the authorized fixture generator to refresh provenance; verify fixture values remain unchanged.
Run focused lint and fixture checks, then the declared project gate.
Reproduced the stale families.py manifest hash; focused Ruff check passes. Checking installed oracle dependencies before regenerating fixtures without changing values.
