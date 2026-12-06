Plan: clear the go::gocritic findings in 10 Go files with no behaviour change.
Found: tools/lint/baseline.txt has no go entries and no go file holds an expect line, so there is no baseline to lower.
Problem: golangci-lint exits 3 when run from the repo root, and the permission rules block cd chains, so I cannot see the findings.
Next: try `go vet` via -C and golangci-lint with a module flag to get the findings.
- 2026-12-06T22:33:47Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-2d2f3b52959e4787bfe91d1acd7ffaea.md, go/chebyshev.go, go/discrete.go, go/gegenbauer_jacobi.go, go/hermite.go, go/laguerre.go, go/legendre.go, go/recur.go, go/recurrence.go.
- 2026-12-06T22:34:48Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/worker-notes/demand-2d2f3b52959e4787bfe91d1acd7ffaea.md, go/chebyshev.go, go/discrete.go, go/gegenbauer_jacobi.go, go/hermite.go, go/laguerre.go, go/legendre.go, go/recur.go, go/recurrence.go.
- 2026-12-06T22:35:48Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: docs/worker-notes/demand-2d2f3b52959e4787bfe91d1acd7ffaea.md, go/chebyshev.go, go/discrete.go, go/gegenbauer_jacobi.go, go/hermite.go, go/laguerre.go, go/legendre.go, go/recur.go, go/recurrence.go.
- 2026-12-06T22:36:48Z launcher: no commit for 60 s; 331 s elapsed. Files changed so far: docs/worker-notes/demand-2d2f3b52959e4787bfe91d1acd7ffaea.md, go/chebyshev.go, go/discrete.go, go/gegenbauer_jacobi.go, go/hermite.go, go/laguerre.go, go/legendre.go, go/recur.go, go/recurrence.go.
