Resolve the merge conflict in capi/tests/smoke.c while preserving both branches’ test coverage.
Inspect the conflicting checks and combine their intent without changing library behavior.
Run the C smoke test and repository gate, then leave the resolved files for the launcher to commit.
