package orthopoly

import (
	"errors"
	"math"
	"testing"
)

// Given recurrence tables, when the solver replays, then all six families pass O, X, P and moments.
func TestGolubWelschFromRecurrenceReplay(t *testing.T) {
	classicalReplay[float64](t, true)
	classicalReplay[float32](t, true)
}

// Given invalid coefficients or lengths, when solving, then the first error precedes every write.
func TestFromRecurrenceValidatesBeforeWriting(t *testing.T) {
	fromRecurrenceInvalid[float64](t)
	fromRecurrenceInvalid[float32](t)
}

func fromRecurrenceInvalid[T Float](t *testing.T) {
	for _, name := range []string{"alpha", "beta"} {
		for _, v := range []float64{math.NaN(), math.Inf(1), math.Inf(-1), 0, -1} {
			if name == "alpha" && !math.IsNaN(v) && !math.IsInf(v, 0) {
				continue
			}
			a, b := []T{0, 0, 0}, []T{2, 1, 1}
			if name == "alpha" {
				a[2] = T(v)
			} else {
				b[2] = T(v)
			}
			x, w, s := []T{7, 7, 7}, []T{8, 8, 8}, []T{9, 9, 9}
			err := GaussFromRecurrence(a, b, x, w, s)
			if !errors.Is(err, ErrInvalidInput) || errorName(err) != name {
				t.Fatal(err)
			}
			equal(t, [][]T{x, w, s, a, b}, [][]T{{7, 7, 7}, {8, 8, 8}, {9, 9, 9}, a, b})
		}
	}
	for i, name := range []string{"weights", "work", "alpha", "beta"} {
		x, w, s, a, b := []T{7, 7}, []T{8, 8}, []T{9, 9}, []T{0, 0}, []T{2, 1}
		lens := []int{1, 1, 1, 1}
		for j := 0; j < i; j++ {
			lens[j] = 2
		}
		err := GaussFromRecurrence(a[:lens[2]], b[:lens[3]], x, w[:lens[0]], s[:lens[1]])
		if !errors.Is(err, ErrLengthMismatch) || errorName(err) != name {
			t.Fatal(err)
		}
		equal(t, [][]T{x, w, s}, [][]T{{7, 7}, {8, 8}, {9, 9}})
	}
}
