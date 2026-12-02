// Package orthopolycgo uses cgo and the prebuilt target/release/libricemath_orthopoly_capi.a
// for Gauss rules, recurrence tables, series, Stieltjes and Lanczos. Slice work amortizes
// the C call cost; scalar evaluations stay in the default pure Go package orthopoly.
// Writable slices must not overlap other arguments. C retains no Go pointers.
package orthopolycgo
