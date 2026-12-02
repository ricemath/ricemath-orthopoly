// Package orthopolycgo needs cgo and the prebuilt target/release/libricemath_orthopoly_capi.a.
// Gauss rules, recurrence tables, series, Stieltjes and Lanczos amortize C call cost; pure Go orthopoly is the default.
// Writable slices must not overlap other arguments; C retains no Go pointers.
package orthopolycgo
