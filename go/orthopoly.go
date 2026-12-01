// Package orthopoly provides orthogonal polynomials and quadrature rules.
// It ports the Rust crate in this repository to standard-library Go.
package orthopoly

// Version is the version of the corresponding Rust crate.
const Version = "0.1.0"

// MaxOrder is the largest accepted polynomial order or coefficient index.
const MaxOrder = 1 << 20

// Float is the set of supported floating-point types.
type Float interface{ ~float32 | ~float64 }
