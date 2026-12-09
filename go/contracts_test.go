package orthopoly

import (
	"errors"
	"math"
	"testing"
)

// Given each reachable status, when both types raise it, then payloads hold,
// caller storage is kept and a later call is unaffected (SVERIF D5).
func TestBindingErrorContracts(t *testing.T) {
	errorContracts[float64](t)
	errorContracts[float32](t)
}

func errorContracts[T Float](t *testing.T) {
	t.Helper()
	before, err := LegendreP(2, T(0.5))
	equal(t, err, error(nil))
	_, err = LegendreP(2, T(math.NaN()))
	var invalid *InvalidInputError
	equal(t, errors.As(err, &invalid) && invalid.Name == "x" && invalid.Reason != "", true)
	_, err = LegendreP(MaxOrder+1, T(0.5))
	var order *OrderTooLargeError
	equal(t, errors.As(err, &order), true)
	equal(t, *order, OrderTooLargeError{"n", MaxOrder + 1, MaxOrder})
	nodes, weights := []T{7, 7}, []T{8}
	var length *LengthMismatchError
	equal(t, errors.As(GaussLegendre(nodes, weights), &length), true)
	equal(t, *length, LengthMismatchError{"weights", 2, 1})
	equal(t, []T{nodes[0], nodes[1], weights[0]}, []T{7, 7, 8})
	var empty *EmptySliceError
	equal(t, errors.As(LegendrePAll(T(0.5), []T{}), &empty), true)
	equal(t, *empty, EmptySliceError{"out"})
	var stalled *NoConvergenceError
	err = Stieltjes([]T{0, 0}, []T{1, 1}, make([]T, 2), make([]T, 2), make([]T, 4))
	equal(t, errors.As(err, &stalled) && stalled.Reason != "", true)
	after, err := LegendreP(2, T(0.5))
	equal(t, err, error(nil))
	equal(t, after, before)
}

// Given each family constructor, when both types call Check, Support and
// IsSymmetric, then the results follow the Rust Family semantics (SVERIF D5).
func TestFamilyContracts(t *testing.T) {
	familyContracts[float64](t)
	familyContracts[float32](t)
}

func familyContracts[T Float](t *testing.T) {
	t.Helper()
	inf := T(math.Inf(1))
	for _, tc := range []struct {
		family    Family[T]
		low, high T
		symmetric bool
	}{
		{Legendre[T](), -1, 1, true},
		{ChebyshevFirst[T](), -1, 1, true},
		{ChebyshevSecond[T](), -1, 1, true},
		{HermitePhysicists[T](), -inf, inf, true},
		{HermiteProbabilists[T](), -inf, inf, true},
		{Laguerre[T](0.5), 0, inf, false},
		{Gegenbauer[T](0.5), -1, 1, true},
		{Jacobi[T](0.5, 0.25), -1, 1, false},
	} {
		low, high := tc.family.Support()
		equal(t, tc.family.Check(), error(nil))
		equal(t, []T{low, high}, []T{tc.low, tc.high})
		equal(t, tc.family.IsSymmetric(), tc.symmetric)
	}
}

// Given an out-of-range FamilyKind, when Check is called, then it returns nil:
// the pure Go package has no unknown-family error (contract, fixed by this test).
func TestCheckOutOfRangeKind(t *testing.T) {
	for _, k := range []FamilyKind{-1, 99} {
		equal(t, Family[float64]{Kind: k}.Check(), error(nil))
		equal(t, Family[float32]{Kind: k}.Check(), error(nil))
	}
}
