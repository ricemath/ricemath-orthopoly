package orthopoly

import (
	"errors"
	"math"
	"testing"
)

func gaussRules[T Float]() map[string]func([]T, []T) error {
	return map[string]func([]T, []T) error{
		"gauss_legendre": GaussLegendre[T], "gauss_chebyshev_t": GaussChebyshevT[T],
		"gauss_chebyshev_u": GaussChebyshevU[T], "gauss_lobatto_legendre": GaussLobattoLegendre[T],
		"gauss_radau_legendre": GaussRadauLegendre[T],
	}
}

// Given both fixture precisions, when each rule runs, then O, X, P and every moment pass.
func TestGaussReplay(t *testing.T) {
	gaussReplay[float64](t)
	gaussReplay[float32](t)
}

func gaussReplay[T Float](t *testing.T) {
	for name, rule := range gaussRules[T]() {
		t.Run(name+map[bool]string{true: "/f32", false: "/f64"}[is32[T]()], func(t *testing.T) {
			count := replayRule(t, name, func(_, _ T, nodes, weights []T) error { return rule(nodes, weights) })
			want := map[bool]int{true: 9, false: 11}[is32[T]()]
			if name == "gauss_lobatto_legendre" {
				want--
			}
			// The explicit Gauss rows of tools/oracle (gauss_legendre n=6,
			// gauss_lobatto_legendre n=7) add one rule each.
			if name == "gauss_legendre" || name == "gauss_lobatto_legendre" {
				want++
			}
			equal(t, count, want)
			t.Logf("%d rules", count)
		})
	}
}

// Given invalid slices, when a rule runs, then its first input error leaves both outputs intact.
func TestGaussInvalidInputsLeaveOutputsUnchanged(t *testing.T) {
	gaussInvalid[float64](t)
	gaussInvalid[float32](t)
}

func gaussInvalid[T Float](t *testing.T) {
	for name, rule := range gaussRules[T]() {
		for _, c := range []struct {
			n, w  int
			want  error
			field string
		}{
			{0, 1, ErrEmptySlice, "nodes"},
			{3, 2, ErrLengthMismatch, "weights"},
			{MaxOrder + 1, 1, ErrOrderTooLarge, "nodes"},
		} {
			nodes, weights := make([]T, c.n), make([]T, c.w)
			for i := range nodes {
				nodes[i] = 9
			}
			for i := range weights {
				weights[i] = 7
			}
			err := rule(nodes, weights)
			if !errors.Is(err, c.want) || errorName(err) != c.field {
				t.Fatalf("%s: got %v, want %v naming %s", name, err, c.want, c.field)
			}
			for _, x := range nodes {
				if x != 9 {
					t.Fatal(name, "changed nodes")
				}
			}
			for _, w := range weights {
				if w != 7 {
					t.Fatal(name, "changed weights")
				}
			}
		}
	}
	nodes, weights := []T{9}, []T{7}
	err := GaussLobattoLegendre(nodes, weights)
	if !errors.Is(err, ErrInvalidInput) || errorName(err) != "nodes" {
		t.Fatal(err)
	}
	equal(t, []any{nodes, weights}, []any{[]T{9}, []T{7}})
	equal(t, GaussRadauLegendre(nodes, weights), error(nil))
	equal(t, []any{nodes, weights}, []any{[]T{-1}, []T{2}})
}

// Given two nodes, when Legendre runs, then the first root agrees with -sqrt(1/3).
func TestGaussLegendreTwoNodes(t *testing.T) {
	nodes, weights := make([]float64, 2), make([]float64, 2)
	equal(t, GaussLegendre(nodes, weights), error(nil))
	if math.Abs(nodes[0]+math.Sqrt(1.0/3)) > 1e-15 {
		t.Fatal(nodes)
	}
}
