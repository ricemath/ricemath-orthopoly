// Package orthopolycgo needs cgo and the prebuilt target/release/libricemath_orthopoly_capi.a. Gauss rules, recurrence tables, series, Stieltjes and Lanczos amortize C call cost; pure Go orthopoly is the default. Writable slices must not overlap other arguments; C retains no Go pointers.
//
// This package is for tests in a clone of the repository. Build the C library first
// (cargo build --release of the capi crate, as tools/gate.sh does). Then run
// go test -tags ricemath_capi ./cgo/... in go/. It does not work from the module cache.
package orthopolycgo
