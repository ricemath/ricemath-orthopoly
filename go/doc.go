// Package orthopoly calculates classical orthogonal polynomials and Gaussian quadrature rules.
//
// It is a port of the Rust crate of the same repository. The package is pure Go. It uses the
// standard library only: it needs no cgo and no other module.
//
// # Functions
//
// The package evaluates the Legendre, Chebyshev, Hermite, Laguerre, Gegenbauer and Jacobi
// polynomials, their derivatives and their series. It gives recurrence coefficients and tables
// for these families. It gives Gauss rules from the recurrence ([GaussFromRecurrence]) and
// the classical rules, for example [GaussLegendre] and [GaussJacobi]. It also has [Stieltjes]
// and [Lanczos] for other weights.
//
// # Types
//
// Each routine is generic over [Float], the type set of float32 and float64. Orders are int.
// The largest order is [MaxOrder]. [Family] names a family of polynomials.
//
// # Errors
//
// A routine returns an error and does not panic on bad input. The error types are
// [InvalidInputError], [OrderTooLargeError], [LengthMismatchError], [EmptySliceError] and
// [NoConvergenceError]. Each type has a sentinel for errors.Is: [ErrInvalidInput],
// [ErrOrderTooLarge], [ErrLengthMismatch], [ErrEmptySlice] and [ErrNoConvergence]. Use
// errors.As to read the fields of an error.
//
// # Examples
//
// The examples of this package are in example_test.go. They show on pkg.go.dev with the
// functions. The file README.md of the module folder has the first example in full.
package orthopoly
