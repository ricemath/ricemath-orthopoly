package orthopoly

import (
	"errors"
	"math"
	"testing"
)

type classicalCase[T Float] struct {
	name   string
	family Family[T]
	fill   func([]T, []T, []T) error
	mult   int
}

func classicalCases[T Float](a, b T) []classicalCase[T] {
	return []classicalCase[T]{
		{"gauss_hermite", HermitePhysicists[T](), GaussHermite[T], 1},
		{"gauss_hermite_e", HermiteProbabilists[T](), GaussHermiteE[T], 1},
		{"gauss_laguerre", Laguerre(T(0)), GaussLaguerre[T], 1},
		{"gauss_gen_laguerre", Laguerre(a), func(x, w, s []T) error { return GaussGenLaguerre(a, x, w, s) }, 4},
		{"gauss_gegenbauer", Gegenbauer(a), func(x, w, s []T) error { return GaussGegenbauer(a, x, w, s) }, 4},
		{"gauss_jacobi", Jacobi(a, b), func(x, w, s []T) error { return GaussJacobi(a, b, x, w, s) }, 6},
	}
}

// Given both precisions, when classical rules replay, then O, X, P and moments pass.
func TestHermiteLaguerreGegenbauerJacobiReplay(t *testing.T) {
	classicalReplay[float64](t, false)
	classicalReplay[float32](t, false)
}

func classicalReplay[T Float](t *testing.T, solver bool) {
	for i, c := range classicalCases(T(0.5), T(0.5)) {
		t.Run(c.name+map[bool]string{true: "/f32", false: "/f64"}[is32[T]()], func(t *testing.T) {
			count := replayRule(t, c.name, func(a, b T, x, w []T) error {
				r := classicalCases(a, b)[i]
				s := make([]T, len(x))
				if !solver {
					return r.fill(x, w, s)
				}
				alpha, beta := make([]T, len(x)), make([]T, len(x))
				if err := RecurrenceTable(r.family, alpha, beta); err != nil {
					return err
				}
				return GaussFromRecurrence(alpha, beta, x, w, s)
			})
			equal(t, count, c.mult*map[bool]int{true: 9, false: 11}[is32[T]()])
			t.Logf("%d rules", count)
		})
	}
}

// Given invalid slices or parameters, when wrappers run, then errors preserve all slices.
func TestClassicalJacobiSliceAndParameterErrorsPreserveOutputs(t *testing.T) {
	classicalInvalid[float64](t)
	classicalInvalid[float32](t)
}

func classicalInvalid[T Float](t *testing.T) {
	for _, v := range []float64{math.NaN(), math.Inf(1), math.Inf(-1), -1, -0.5, 0} {
		for _, c := range classicalCases(T(v), T(v)) {
			for _, lens := range [][3]int{{0, 0, 0}, {2, 1, 1}, {2, 2, 1}, {2, 2, 2}} {
				x, w, s := []T{7, 7}, []T{8, 8}, []T{9, 9}
				want, name := ErrLengthMismatch, "weights"
				switch {
				case lens[0] == 0:
					want, name = ErrEmptySlice, "nodes"
				case lens[1] == 2 && lens[2] == 1:
					name = "work"
				case lens[2] == 2:
					err := c.family.Check()
					if err == nil {
						continue
					}
					want, name = ErrInvalidInput, errorName(err)
				}
				err := c.fill(x[:lens[0]], w[:lens[1]], s[:lens[2]])
				if !errors.Is(err, want) || errorName(err) != name {
					t.Fatalf("%s: %v", c.name, err)
				}
				equal(t, [][]T{x, w, s}, [][]T{{7, 7}, {8, 8}, {9, 9}})
			}
		}
		x, w, s := []T{7}, []T{8}, []T{9}
		err := GaussJacobi(T(0), T(v), x, w, s)
		if v <= -1 || math.IsNaN(v) || math.IsInf(v, 0) {
			if !errors.Is(err, ErrInvalidInput) || errorName(err) != "beta" {
				t.Fatal(err)
			}
			equal(t, [][]T{x, w, s}, [][]T{{7}, {8}, {9}})
		}
	}
}

// Given recurrence tables, when wrappers run, then both precisions match the public solver bitwise.
func TestClassicalWrappersMatchFromRecurrenceBitwise(t *testing.T) {
	classicalBits[float64](t)
	classicalBits[float32](t)
}

func classicalBits[T Float](t *testing.T) {
	cases := classicalCases(T(-0.5), T(0.5))
	cases[4] = classicalCases(T(-0.25), T(0.5))[4]
	for _, c := range cases {
		for _, n := range []int{1, 2, 5, 16} {
			x, w, s := make([]T, n), make([]T, n), make([]T, n)
			equal(t, c.fill(x, w, s), error(nil))
			a, b := make([]T, n), make([]T, n)
			equal(t, RecurrenceTable(c.family, a, b), error(nil))
			rx, rw := make([]T, n), make([]T, n)
			equal(t, GaussFromRecurrence(a, b, rx, rw, s), error(nil))
			for i := range x {
				equal(t, math.Float64bits(float64(x[i])), math.Float64bits(float64(rx[i])))
				equal(t, math.Float64bits(float64(w[i])), math.Float64bits(float64(rw[i])))
			}
		}
	}
}
