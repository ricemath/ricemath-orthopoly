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
	equal(t, value(2000, 3.0, cheb[float64]), inf)
	equal(t, value(2001, -3.0, cheb[float64]), -inf)
	equal(t, value(2000, -3.0, cheb[float64]), inf)
	p, d := valueAndDerivative(2001, -3.0, cheb[float64])
	equal(t, []float64{p, d}, []float64{-inf, inf})
	out := make([]float32, 300)
	fill(-3, out, cheb[float32])
	equal(t, out[299], float32(-inf))
	equal(t, out[298], float32(inf))
}

func TestRecurOverflowSignUsesBothTermsOfEachStep(t *testing.T) {
	inf := math.Inf(1)
	equal(t, value(2, 0, func(int) (float64, float64, float64) { return 0, 1e200, 0 }), inf)
	equal(t, value(2, 0, func(int) (float64, float64, float64) { return 0, -1e200, 0 }), inf)
	equal(t, value(2, 1, func(int) (float64, float64, float64) { return 1, -1e200, 0 }), inf)
}

func TestRecurDerivativeOverflowStillFinishesValue(t *testing.T) {
	coef := func(int) (float64, float64, float64) { return 1e308, 2, 1 }
	p, d := valueAndDerivative(5, 0, coef)
	equal(t, p, 6.0)
	equal(t, p, value(5, 0, coef))
	equal(t, d, math.Inf(1))
}

func TestRecurFillKeepsLastFiniteTermBeforeOverflow(t *testing.T) {
	out := make([]float32, 120)
	ref := make([]float64, 120)
	fill(3, out, cheb[float32])
	fill(3, ref, cheb[float64])
	for k := range ref {
		switch {
		case ref[k] < 3.0e38 && !finite(out[k]):
			t.Fatalf("k=%d: not finite", k)
		case ref[k] > 3.5e38 && !math.IsInf(float64(out[k]), 1):
			t.Fatalf("k=%d: not +inf", k)
		}
	}
}

func TestFloatHelpers(t *testing.T) {
	equal(t, []float64{float64(epsilon[float32]()), float64(epsilon[float64]())}, []float64{0x1p-23, 0x1p-52})
	equal(t, []bool{is32[float32](), is32[float64]()}, []bool{true, false})
	equal(t, float64(maxValue[float32]()), math.MaxFloat32)
	equal(t, maxValue[float64](), math.MaxFloat64)
	nan := math.NaN()
	equal(t, []float64{fmax(1, nan), fmax(nan, 1) != fmax(nan, 1), fmin(2, nan), fmin(1, 2)}[0], 1.0)
	equal(t, fmax(2, 1.0), 2.0)
	equal(t, fmin(2, 1.0), 1.0)
	equal(t, []float64{fabs(-2.0), copysign(3, -1.0), sqrt(9.0), ln(1.0), exp(0.0), sin(0.0), cos(0.0), lgamma(1.0)},
		[]float64{2, -3, 3, 0, 1, 0, 1, 0})
}

func TestChebyshevLegendreReplays(t *testing.T) {
	type counts struct{ f64, f32 int }
	value64 := func(name string, f func(int, float64) (float64, error), g func(int, float32) (float32, error)) counts {
		return counts{
			replayEval(t, name, func(n int, _, _, x float64) (float64, error) { return f(n, x) }),
			replayEval(t, name, func(n int, _, _, x float32) (float32, error) { return g(n, x) }),
		}
	}
	equal(t, value64("chebyshev_t", ChebyshevT, ChebyshevT), counts{216, 215})
	equal(t, value64("chebyshev_u", ChebyshevU, ChebyshevU), counts{216, 215})
	equal(t, value64("legendre_p", LegendreP, LegendreP), counts{216, 216})

	der := func(name string, f func(int, float64) (float64, float64, error), g func(int, float32) (float32, float32, error)) counts {
		return counts{
			replayEvalWithDerivative(t, name, func(n int, _, _, x float64) (float64, float64, error) { return f(n, x) }),
			replayEvalWithDerivative(t, name, func(n int, _, _, x float32) (float32, float32, error) { return g(n, x) }),
		}
	}
	equal(t, der("chebyshev_t", ChebyshevTWithDerivative, ChebyshevTWithDerivative), counts{216, 215})
	equal(t, der("chebyshev_u", ChebyshevUWithDerivative, ChebyshevUWithDerivative), counts{216, 215})
	equal(t, der("legendre_p", LegendrePWithDerivative, LegendrePWithDerivative), counts{216, 216})

	all := func(name string, f func(float64, []float64) error, g func(float32, []float32) error) counts {
		return counts{
			replayEvalAll(t, name, func(_, _, x float64, out []float64) error { return f(x, out) }),
			replayEvalAll(t, name, func(_, _, x float32, out []float32) error { return g(x, out) }),
		}
	}
	equal(t, all("chebyshev_t", ChebyshevTAll, ChebyshevTAll), counts{216, 215})
	equal(t, all("chebyshev_u", ChebyshevUAll, ChebyshevUAll), counts{216, 215})
	equal(t, all("legendre_p", LegendrePAll, LegendrePAll), counts{216, 216})
}

func TestChebyshevOverflowGivesInfinity(t *testing.T) {
	v, err := ChebyshevT(2000, float64(3))
	equal(t, []any{v, err}, []any{math.Inf(1), error(nil)})
	v, err = ChebyshevT(2001, float64(-3))
	equal(t, []any{v, err}, []any{math.Inf(-1), error(nil)})
	w, err := ChebyshevT(200, float32(-3))
	equal(t, []any{w, err}, []any{float32(math.Inf(1)), error(nil)})
}

func TestChebyshevAllNaNKeepsOut(t *testing.T) {
	out := []float64{9, 9, 9}
	err := ChebyshevTAll(math.NaN(), out)
	equal(t, errors.Is(err, ErrInvalidInput) && errorName(err) == "x", true)
	equal(t, out, []float64{9, 9, 9})
	equal(t, errorName(LegendrePAll(0.5, []float64{})), "out")
	equal(t, errors.Is(ChebyshevUAll(math.Inf(1), out), ErrInvalidInput), true)
}

func TestNegativeOrderNamesN(t *testing.T) {
	_, err := ChebyshevT(-1, 0.5)
	equal(t, errors.Is(err, ErrInvalidInput) && errorName(err) == "n", true)
	_, _, err = LegendrePWithDerivative(-1, 0.5)
	equal(t, errorName(err), "n")
	_, err = ChebyshevU(MaxOrder+1, 0.5)
	equal(t, errors.Is(err, ErrOrderTooLarge), true)
}

func TestLegendrePAllValues(t *testing.T) {
	out := make([]float64, 5)
	if err := LegendrePAll(0.5, out[:3]); err != nil {
		t.Fatal(err)
	}
	equal(t, out[:3], []float64{1, 0.5, -0.125})
	equal(t, out[3:], []float64{0, 0})
}

func TestDerivativeOfTIsNTimesU(t *testing.T) {
	for n := 1; n < 80; n++ {
		for i := 0; i <= 64; i++ {
			x := -1 + float64(i)/32
			_, d, err := ChebyshevTWithDerivative(n, x)
			u, err2 := ChebyshevU(n-1, x)
			if err != nil || err2 != nil {
				t.Fatal(err, err2)
			}
			nf := float64(n)
			tol := 16 * (nf + 1) * 0x1p-52 * nf * (nf + 1)
			if math.Abs(d-nf*u) > tol {
				t.Fatalf("n=%d x=%v: %v vs %v", n, x, d, nf*u)
			}
		}
	}
}

func TestDerivativeMeetsTheDerivativeIdentity(t *testing.T) {
	for n := 1; n < 60; n++ {
		for i := 0; i <= 40; i++ {
			x := -1 + float64(i)/20
			p, d, err := LegendrePWithDerivative(n, x)
			q, err2 := LegendreP(n-1, x)
			if err != nil || err2 != nil {
				t.Fatal(err, err2)
			}
			lhs := (1 - x*x) * d
			rhs := float64(n) * (q - x*p)
			tol := 64 * (float64(n) + 1) * 0x1p-52 * (1 + math.Abs(d))
			if math.Abs(lhs-rhs) > tol {
				t.Fatalf("n=%d x=%v: %v vs %v", n, x, lhs, rhs)
			}
		}
	}
}
