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

func TestChebyshevLegendreReplays(t *testing.T) {
	for _, c := range []struct {
		name  string
		n32   int
		v64   func(int, float64) (float64, error)
		v32   func(int, float32) (float32, error)
		d64   func(int, float64) (float64, float64, error)
		d32   func(int, float32) (float32, float32, error)
		a64   func(float64, []float64) error
		a32   func(float32, []float32) error
		count int
	}{
		{"chebyshev_t", 215, ChebyshevT, ChebyshevT, ChebyshevTWithDerivative, ChebyshevTWithDerivative, ChebyshevTAll, ChebyshevTAll, 216},
		{"chebyshev_u", 215, ChebyshevU, ChebyshevU, ChebyshevUWithDerivative, ChebyshevUWithDerivative, ChebyshevUAll, ChebyshevUAll, 216},
		{"legendre_p", 216, LegendreP, LegendreP, LegendrePWithDerivative, LegendrePWithDerivative, LegendrePAll, LegendrePAll, 216},
	} {
		got := []int{
			replayEval(t, c.name, func(n int, _, _, x float64) (float64, error) { return c.v64(n, x) }),
			replayEval(t, c.name, func(n int, _, _, x float32) (float32, error) { return c.v32(n, x) }),
			replayEvalWithDerivative(t, c.name, func(n int, _, _, x float64) (float64, float64, error) { return c.d64(n, x) }),
			replayEvalWithDerivative(t, c.name, func(n int, _, _, x float32) (float32, float32, error) { return c.d32(n, x) }),
			replayEvalAll(t, c.name, func(_, _, x float64, out []float64) error { return c.a64(x, out) }),
			replayEvalAll(t, c.name, func(_, _, x float32, out []float32) error { return c.a32(x, out) }),
		}
		equal(t, got, []int{c.count, c.n32, c.count, c.n32, c.count, c.n32})
	}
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
