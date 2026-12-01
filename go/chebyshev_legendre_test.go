package orthopoly

import (
	"errors"
	"math"
	"testing"
)

func cheb[T Float](k int) (T, T, T) { return coefT[T](k) }

func TestRecurSmallOrders(t *testing.T) {
	equal(t, value(0, 0.3, cheb[float64]), 1.0)
	equal(t, value(2, 0.5, cheb[float64]), -0.5)
	p, d := valueAndDerivative(3, 1.0, cheb[float64])
	equal(t, []float64{p, d}, []float64{1, 9})
	out := make([]float64, 4)
	fill(0.5, out, cheb[float64])
	equal(t, out, []float64{1, 0.5, -0.5, -1})
}

func TestRecurOverflowGivesSignedInfinity(t *testing.T) {
	inf := math.Inf(1)
	equal(t, []float64{value(2000, 3.0, cheb[float64]), value(2001, -3.0, cheb[float64]), value(2000, -3.0, cheb[float64])},
		[]float64{inf, -inf, inf})
	p, d := valueAndDerivative(2001, -3.0, cheb[float64])
	equal(t, []float64{p, d}, []float64{-inf, inf})
	out := make([]float32, 300)
	fill(-3, out, cheb[float32])
	equal(t, []float32{out[298], out[299]}, []float32{float32(inf), float32(-inf)})
}

func TestRecurOverflowSignUsesBothTermsOfEachStep(t *testing.T) {
	c := func(a, b float64) func(int) (float64, float64, float64) {
		return func(int) (float64, float64, float64) { return a, b, 0 }
	}
	inf := math.Inf(1)
	equal(t, []float64{value(2, 0, c(0, 1e200)), value(2, 0, c(0, -1e200)), value(2, 1, c(1, -1e200))}, []float64{inf, inf, inf})
}

func TestRecurDerivativeOverflowStillFinishesValue(t *testing.T) {
	coef := func(int) (float64, float64, float64) { return 1e308, 2, 1 }
	p, d := valueAndDerivative(5, 0, coef)
	equal(t, []float64{p, value(5, 0, coef), d}, []float64{6, 6, math.Inf(1)})
}

func TestRecurFillKeepsLastFiniteTermBeforeOverflow(t *testing.T) {
	out, ref := make([]float32, 120), make([]float64, 120)
	fill(3, out, cheb[float32])
	fill(3, ref, cheb[float64])
	for k := range ref {
		if (ref[k] < 3.0e38 && !finite(out[k])) || (ref[k] > 3.5e38 && !math.IsInf(float64(out[k]), 1)) {
			t.Fatalf("k=%d: wrong term %v", k, out[k])
		}
	}
}

func TestFloatHelpers(t *testing.T) {
	equal(t, []float64{float64(epsilon[float32]()), epsilon[float64](), float64(maxValue[float32]()), maxValue[float64]()},
		[]float64{0x1p-23, 0x1p-52, math.MaxFloat32, math.MaxFloat64})
	nan := math.NaN()
	equal(t, []float64{fmax(1, nan), fmin(2, nan), fmax(2, 1.0), fmin(2, 1.0), fabs(-2.0), copysign(3, -1.0), sqrt(9.0), ln(1.0), exp(0.0), sin(0.0), cos(0.0), lgamma(1.0)},
		[]float64{1, 2, 2, 1, 2, -3, 3, 0, 1, 0, 1, 0})
}

func replays[T Float](t *testing.T, name string, v func(int, T) (T, error), d func(int, T) (T, T, error), a func(T, []T) error) []int {
	return []int{
		replayEval(t, name, func(n int, _, _, x T) (T, error) { return v(n, x) }),
		replayEvalWithDerivative(t, name, func(n int, _, _, x T) (T, T, error) { return d(n, x) }),
		replayEvalAll(t, name, func(_, _, x T, out []T) error { return a(x, out) }),
	}
}

func TestChebyshevLegendreReplays(t *testing.T) {
	equal(t, replays(t, "chebyshev_t", ChebyshevT[float64], ChebyshevTWithDerivative[float64], ChebyshevTAll[float64]), []int{216, 216, 216})
	equal(t, replays(t, "chebyshev_t", ChebyshevT[float32], ChebyshevTWithDerivative[float32], ChebyshevTAll[float32]), []int{215, 215, 215})
	equal(t, replays(t, "chebyshev_u", ChebyshevU[float64], ChebyshevUWithDerivative[float64], ChebyshevUAll[float64]), []int{216, 216, 216})
	equal(t, replays(t, "chebyshev_u", ChebyshevU[float32], ChebyshevUWithDerivative[float32], ChebyshevUAll[float32]), []int{215, 215, 215})
	equal(t, replays(t, "legendre_p", LegendreP[float64], LegendrePWithDerivative[float64], LegendrePAll[float64]), []int{216, 216, 216})
	equal(t, replays(t, "legendre_p", LegendreP[float32], LegendrePWithDerivative[float32], LegendrePAll[float32]), []int{216, 216, 216})
}

func TestChebyshevOverflowGivesInfinity(t *testing.T) {
	v, err := ChebyshevT(2000, float64(3))
	w, err2 := ChebyshevT(2001, float64(-3))
	equal(t, []any{v, err, w, err2}, []any{math.Inf(1), error(nil), math.Inf(-1), error(nil)})
}

func TestChebyshevAllNaNKeepsOut(t *testing.T) {
	out := []float64{9, 9, 9}
	err := ChebyshevTAll(math.NaN(), out)
	equal(t, errors.Is(err, ErrInvalidInput) && errorName(err) == "x", true)
	equal(t, out, []float64{9, 9, 9})
}

func TestNegativeOrderNamesN(t *testing.T) {
	_, err := ChebyshevT(-1, 0.5)
	equal(t, errors.Is(err, ErrInvalidInput) && errorName(err) == "n", true)
}

func TestLegendrePAllValues(t *testing.T) {
	out := make([]float64, 5)
	equal(t, LegendrePAll(0.5, out[:3]), error(nil))
	equal(t, out, []float64{1, 0.5, -0.125, 0, 0})
}

func TestDerivativeOfTIsNTimesU(t *testing.T) {
	for n := 1; n < 80; n++ {
		nf := float64(n)
		for i := 0; i <= 64; i++ {
			x := -1 + float64(i)/32
			_, d, _ := ChebyshevTWithDerivative(n, x)
			u, _ := ChebyshevU(n-1, x)
			if math.Abs(d-nf*u) > 16*(nf+1)*0x1p-52*nf*(nf+1) {
				t.Fatalf("n=%d x=%v: %v vs %v", n, x, d, nf*u)
			}
		}
	}
}

func TestDerivativeMeetsTheDerivativeIdentity(t *testing.T) {
	for n := 1; n < 60; n++ {
		for i := 0; i <= 40; i++ {
			x := -1 + float64(i)/20
			p, d, _ := LegendrePWithDerivative(n, x)
			q, _ := LegendreP(n-1, x)
			if math.Abs((1-x*x)*d-float64(n)*(q-x*p)) > 64*(float64(n)+1)*0x1p-52*(1+math.Abs(d)) {
				t.Fatalf("n=%d x=%v", n, x)
			}
		}
	}
}
