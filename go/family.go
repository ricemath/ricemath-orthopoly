package orthopoly

import "math"

// FamilyKind identifies a classical orthogonal polynomial family.
type FamilyKind int

// Classical family identifiers.
const (
	KindLegendre FamilyKind = iota
	KindChebyshevT
	KindChebyshevU
	KindHermiteH
	KindHermiteHe
	KindLaguerre
	KindGegenbauer
	KindJacobi
)

// Family describes a weight and its parameters; unused parameters are zero.
//
// Kind          Weight                      Support       Parameter rule
// Legendre      1                           [-1,1]        none
// ChebyshevT    (1-x²)^(-1/2)                [-1,1]        none
// ChebyshevU    (1-x²)^(1/2)                 [-1,1]        none
// HermiteH      exp(-x²)                     (-inf,inf)    none
// HermiteHe     exp(-x²/2)                   (-inf,inf)    none
// Laguerre      x^alpha exp(-x)              [0,inf)       alpha > -1
// Gegenbauer    (1-x²)^(lambda-1/2)          [-1,1]        lambda > -1/2, != 0
// Jacobi        (1-x)^alpha (1+x)^beta       [-1,1]        alpha, beta > -1
type Family[T Float] struct {
	Kind                FamilyKind
	Alpha, Beta, Lambda T
}

// Legendre constructs the unit weight.
func Legendre[T Float]() Family[T] { return Family[T]{Kind: KindLegendre} }

// ChebyshevFirst constructs the first-kind Chebyshev weight.
func ChebyshevFirst[T Float]() Family[T] { return Family[T]{Kind: KindChebyshevT} }

// ChebyshevSecond constructs the second-kind Chebyshev weight.
func ChebyshevSecond[T Float]() Family[T] { return Family[T]{Kind: KindChebyshevU} }

// HermitePhysicists constructs the physicists’ Hermite weight.
func HermitePhysicists[T Float]() Family[T] { return Family[T]{Kind: KindHermiteH} }

// HermiteProbabilists constructs the probabilists’ Hermite weight.
func HermiteProbabilists[T Float]() Family[T] { return Family[T]{Kind: KindHermiteHe} }

// Laguerre constructs the Laguerre weight with parameter alpha.
func Laguerre[T Float](alpha T) Family[T] { return Family[T]{Kind: KindLaguerre, Alpha: alpha} }

// Gegenbauer constructs the Gegenbauer weight with parameter lambda.
func Gegenbauer[T Float](lambda T) Family[T] { return Family[T]{Kind: KindGegenbauer, Lambda: lambda} }

// Jacobi constructs the Jacobi weight with parameters alpha and beta.
func Jacobi[T Float](alpha, beta T) Family[T] {
	return Family[T]{Kind: KindJacobi, Alpha: alpha, Beta: beta}
}

// Check validates finite parameters, checking Jacobi alpha before beta.
func (f Family[T]) Check() error {
	reason := "must be finite and greater than -1"
	switch f.Kind {
	case KindLegendre, KindChebyshevT, KindChebyshevU, KindHermiteH, KindHermiteHe:
		return nil
	case KindLaguerre:
		return checkAbove("alpha", f.Alpha, -1, reason)
	case KindGegenbauer:
		reason = "must be finite, greater than -1/2 and not 0"
		if f.Lambda == 0 {
			return &InvalidInputError{"lambda", reason}
		}
		return checkAbove("lambda", f.Lambda, -0.5, reason)
	case KindJacobi:
		if e := checkAbove("alpha", f.Alpha, -1, reason); e != nil {
			return e
		}
		return checkAbove("beta", f.Beta, -1, reason)
	}
	return nil
}

// Support returns the ends of the weight's support.
func (f Family[T]) Support() (T, T) {
	if f.Kind == KindHermiteH || f.Kind == KindHermiteHe {
		return T(math.Inf(-1)), T(math.Inf(1))
	}
	if f.Kind == KindLaguerre {
		return 0, T(math.Inf(1))
	}
	return -1, 1
}

// IsSymmetric reports whether the weight is even.
func (f Family[T]) IsSymmetric() bool {
	return f.Kind != KindLaguerre && (f.Kind != KindJacobi || f.Alpha == f.Beta)
}
