Plan: clear the go::gocritic findings in 10 Go files with no behaviour change.
Found: tools/lint/baseline.txt has no go entries and no go file holds an expect line, so there is no baseline to lower.
Problem: golangci-lint exits 3 when run from the repo root, and the permission rules block cd chains, so I cannot see the findings.
Next: try `go vet` via -C and golangci-lint with a module flag to get the findings.
