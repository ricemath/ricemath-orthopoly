Plan: port Stieltjes and Lanczos of src/discrete.rs to go/discrete.go; write go/discrete_test.go (replay of discrete.tsv and discrete_f32.tsv, edge cases, completeness test of src/lib.rs against Go functions).
Why: parts 1 to 6 ported every other public function; this row finishes the Go package.
Read src/discrete.rs, tests/discrete.rs, replay_discrete and the Go test helpers. Next: write both files, run go test, run tools/gate.sh.
