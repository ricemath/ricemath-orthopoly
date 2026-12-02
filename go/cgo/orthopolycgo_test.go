//go:build cgo

package orthopolycgo

import (
	"errors"
	"math"
	"reflect"
	"testing"

	op "github.com/ricemath/ricemath-orthopoly-rust/go"
	"github.com/ricemath/ricemath-orthopoly-rust/go/internal/fixture"
)

// Given invalid Jacobi input, when called, then typed errors preserve every slice.
func TestErrors(t *testing.T) {
	x, w, s := []float64{7, 7, 7}, []float64{8, 8, 8}, []float64{9, 9, 9}
	err := GaussJacobi(-1, 0, x, w, s)
	var invalid *op.InvalidInputError
	if !errors.Is(err, op.ErrInvalidInput) || !errors.As(err, &invalid) || invalid.Name != "alpha" {
		t.Fatal(err)
	}
	if !reflect.DeepEqual(x, []float64{7, 7, 7}) || !reflect.DeepEqual(w, []float64{8, 8, 8}) || !reflect.DeepEqual(s, []float64{9, 9, 9}) {
		t.Fatal("outputs changed")
	}
	var empty *op.EmptySliceError
	err = GaussLegendre(nil, nil)
	if !errors.Is(err, op.ErrEmptySlice) || !errors.As(err, &empty) || empty.Name != "nodes" {
		t.Fatal(err)
	}
	var got, want *op.LengthMismatchError
	err = GaussLegendre(x, w[:2])
	pure := op.GaussLegendre(x, w[:2])
	if !errors.Is(err, op.ErrLengthMismatch) || !errors.As(err, &got) || !errors.As(pure, &want) || *got != *want {
		t.Fatal(err, pure)
	}
}

func BenchmarkGaussJacobiGo(b *testing.B) {
	benchmark(b, 64, func(x, w, s []float64) error { return op.GaussJacobi(0.25, 0.5, x, w, s) })
}

func BenchmarkGaussJacobiCgo(b *testing.B) {
	benchmark(b, 64, func(x, w, s []float64) error { return GaussJacobi(0.25, 0.5, x, w, s) })
}

func BenchmarkGaussLegendreGo(b *testing.B) {
	benchmark(b, 128, func(x, w, _ []float64) error { return op.GaussLegendre(x, w) })
}

func BenchmarkGaussLegendreCgo(b *testing.B) {
	benchmark(b, 128, func(x, w, _ []float64) error { return GaussLegendre(x, w) })
}

func benchmark(b *testing.B, n int, f func([]float64, []float64, []float64) error) {
	x, w, s := make([]float64, n), make([]float64, n), make([]float64, n)
	b.ResetTimer()
	for b.Loop() {
		if err := f(x, w, s); err != nil {
			b.Fatal(err)
		}
	}
}

// Comparison rejects NaNs and counts exact bits separately from tolerance agreement.
func compare[T op.Float](t *testing.T, a, b T, bound float64) int {
	t.Helper()
	if !(math.Abs(float64(a)-float64(b)) <= bound) {
		t.Fatalf("%v != %v (bound %g)", a, b, bound)
	}
	if math.Float64bits(float64(a)) == math.Float64bits(float64(b)) {
		return 1
	}
	return 0
}
