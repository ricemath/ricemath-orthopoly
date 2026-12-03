package orthopoly

import (
	"errors"
	"math"
	"testing"
)

var inf = math.Inf(1)

func TestRecurSmallOrders(t *testing.T) {
	equal(t, []float64{value(0, 0.3, coefT[float64]), value(2, 0.5, coefT[float64])}, []float64{1, -0.5})
	p, d := valueAndDerivative(3, 1.0, coefT[float64])
	equal(t, []float64{p, d}, []float64{1, 9})
	out := make([]float64, 4)
	fill(0.5, out, coefT[float64])
	equal(t, out, []float64{1, 0.5, -0.5, -1})
}

func TestRecurOverflowGivesSignedInfinity(t *testing.T) {
	equal(t, []float64{value(2000, 3.0, coefT[float64]), value(2001, -3.0, coefT[float64]), value(2000, -3.0, coefT[float64])},
		[]float64{inf, -inf, inf})
	p, d := valueAndDerivative(2001, -3.0, coefT[float64])
	equal(t, []float64{p, d}, []float64{-inf, inf})
	out := make([]float32, 300)
	fill(-3, out, coefT[float32])
	equal(t, []float32{out[298], out[299]}, []float32{float32(inf), float32(-inf)})
}

func TestRecurOverflowSignUsesBothTermsOfEachStep(t *testing.T) {
	c := func(a, b float64) coefFunc[float64] { return func(int) (float64, float64, float64) { return a, b, 0 } }
	equal(t, []float64{value(2, 0, c(0, 1e200)), value(2, 0, c(0, -1e200)), value(2, 1, c(1, -1e200))}, []float64{inf, inf, inf})
}

func TestRecurDerivativeOverflowStillFinishesValue(t *testing.T) {
	coef := func(int) (float64, float64, float64) { return 1e308, 2, 1 }
	p, d := valueAndDerivative(5, 0, coef)
	equal(t, []float64{p, value(5, 0, coef), d}, []float64{6, 6, inf})
}

func TestRecurFillKeepsLastFiniteTermBeforeOverflow(t *testing.T) {
	out, ref := make([]float32, 120), make([]float64, 120)
	fill(3, out, coefT[float32])
	fill(3, ref, coefT[float64])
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
	c := func(n int) []int { return []int{n, n, n} }
	equal(t, replays(t, "chebyshev_t", ChebyshevT[float64], ChebyshevTWithDerivative[float64], ChebyshevTAll[float64]), c(216))
	equal(t, replays(t, "chebyshev_t", ChebyshevT[float32], ChebyshevTWithDerivative[float32], ChebyshevTAll[float32]), c(215))
	equal(t, replays(t, "chebyshev_u", ChebyshevU[float64], ChebyshevUWithDerivative[float64], ChebyshevUAll[float64]), c(216))
	equal(t, replays(t, "chebyshev_u", ChebyshevU[float32], ChebyshevUWithDerivative[float32], ChebyshevUAll[float32]), c(215))
	equal(t, replays(t, "legendre_p", LegendreP[float64], LegendrePWithDerivative[float64], LegendrePAll[float64]), c(216))
	equal(t, replays(t, "legendre_p", LegendreP[float32], LegendrePWithDerivative[float32], LegendrePAll[float32]), c(216))
}

func TestChebyshevErrorsAndOverflow(t *testing.T) {
	v, err := ChebyshevT(2000, float64(3))
	if err != nil {
		t.Fatal(err)
	}
	w, err := ChebyshevT(2001, float64(-3))
	if err != nil {
		t.Fatal(err)
	}
	equal(t, []float64{v, w}, []float64{inf, -inf})
	out := []float64{9, 9, 9}
	err = ChebyshevTAll(math.NaN(), out)
	equal(t, errors.Is(err, ErrInvalidInput) && errorName(err) == "x", true)
	equal(t, out, []float64{9, 9, 9})
	_, err = ChebyshevT(-1, 0.5)
	equal(t, errors.Is(err, ErrInvalidInput) && errorName(err) == "n", true)
}

func TestLegendrePAllValues(t *testing.T) {
	out := make([]float64, 5)
	equal(t, LegendrePAll(0.5, out[:3]), error(nil))
	equal(t, out, []float64{1, 0.5, -0.125, 0, 0})
}

func TestDerivativeIdentities(t *testing.T) {
	for n := 1; n < 80; n++ {
		nf := float64(n)
		for i := 0; i <= 64; i++ {
			x := -1 + float64(i)/32
			_, d, err := ChebyshevTWithDerivative(n, x)
			if err != nil {
				t.Fatal(err)
			}
			u, err := ChebyshevU(n-1, x)
			if err != nil {
				t.Fatal(err)
			}
			p, e, err := LegendrePWithDerivative(n, x)
			if err != nil {
				t.Fatal(err)
			}
			q, err := LegendreP(n-1, x)
			if err != nil {
				t.Fatal(err)
			}
			if math.Abs(d-nf*u) > 16*(nf+1)*0x1p-52*nf*(nf+1) ||
				math.Abs((1-x*x)*e-nf*(q-x*p)) > 64*(nf+1)*0x1p-52*(1+math.Abs(e)) {
				t.Fatalf("n=%d x=%v: %v vs %v", n, x, d, nf*u)
			}
		}
	}
}
