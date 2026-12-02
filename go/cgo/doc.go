// Package orthopolycgo calls the Rust C library through cgo for Gauss rules,
// recurrence tables, series, Stieltjes and Lanczos. Slice work amortizes the C
// call cost; scalar polynomial evaluations are not wrapped. It requires cgo,
// a C compiler and target/release/libricemath_orthopoly_capi.a built first.
// The pure Go package orthopoly is the default. Writable slices must not overlap
// any other argument, as required by the C API. C retains no Go pointers.
package orthopolycgo
