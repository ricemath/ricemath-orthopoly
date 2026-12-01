package orthopoly

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-orthopoly-rust/go/internal/fixture"
)

func familyReplays[T Float](t *testing.T) {
	for _, f := range []struct {
		name  string
		v     func(int, T, T, T) (T, error)
		d     func(int, T, T, T) (T, T, error)
		all   func(T, T, T, []T) error
		count int
	}{
		{"hermite_h", func(n int, _, _, x T) (T, error) { return HermiteH(n, x) }, func(n int, _, _, x T) (T, T, error) { return HermiteHWithDerivative(n, x) }, func(_, _, x T, o []T) error { return HermiteHAll(x, o) }, 216},
		{"hermite_he", func(n int, _, _, x T) (T, error) { return HermiteHe(n, x) }, func(n int, _, _, x T) (T, T, error) { return HermiteHeWithDerivative(n, x) }, func(_, _, x T, o []T) error { return HermiteHeAll(x, o) }, 216},
		{"laguerre_l", func(n int, _, _, x T) (T, error) { return LaguerreL(n, x) }, func(n int, _, _, x T) (T, T, error) { return LaguerreLWithDerivative(n, x) }, func(_, _, x T, o []T) error { return LaguerreLAll(x, o) }, 144},
		{"gen_laguerre_l", func(n int, a, _, x T) (T, error) { return GenLaguerreL(n, a, x) }, func(n int, a, _, x T) (T, T, error) { return GenLaguerreLWithDerivative(n, a, x) }, func(a, _, x T, o []T) error { return GenLaguerreLAll(a, x, o) }, 576},
		{"gegenbauer_c", func(n int, a, _, x T) (T, error) { return GegenbauerC(n, a, x) }, func(n int, a, _, x T) (T, T, error) { return GegenbauerCWithDerivative(n, a, x) }, func(a, _, x T, o []T) error { return GegenbauerCAll(a, x, o) }, 1080},
		{"jacobi_p", JacobiP[T], JacobiPWithDerivative[T], JacobiPAll[T], 1296},
	} {
		t.Run(f.name, func(t *testing.T) {
			want := f.count
			if is32[T]() {
				for _, r := range readEval[T](t, f.name) {
					_ = r
				}
				want = 0
				for _, r := range readEval[T](t, f.name) {
					if r.errName == "" {
						want++
					}
				}
			}
			equal(t, []int{replayEval(t, f.name, f.v), replayEvalWithDerivative(t, f.name, f.d), replayEvalAll(t, f.name, f.all)}, []int{want, want, want})
		})
	}
}

func TestHermiteLaguerreGegenbauerJacobiReplays(t *testing.T) {
	familyReplays[float64](t)
	familyReplays[float32](t)
}

func seriesReplays[T Float](t *testing.T) {
	file := "../tests/fixtures/series.tsv"
	if is32[T]() {
		file = "../tests/fixtures/series_f32.tsv"
	}
	table, err := fixture.Read(file)
	if err != nil {
		t.Fatal(err)
	}
	equal(t, len(table.Rows), 280)
	var fails []string
	for i, r := range table.Rows {
		num := func(key string) float64 {
			v, ok, e := fixture.Float(r[table.Col(key)])
			if e != nil || !ok {
				t.Fatalf("row %d %s: %v", i, key, e)
			}
			return v
		}
		cs, e := fixture.Floats(r[table.Col("coeffs")])
		if e != nil {
			t.Fatal(e)
		}
		coeffs := make([]T, len(cs))
		for j, c := range cs {
			coeffs[j] = T(c)
		}
		f, p := ChebyshevSeries[T], ChebyshevT[T]
		if r[table.Col("function")] == "legendre_series" {
			f, p = LegendreSeries[T], LegendreP[T]
		}
		x := T(num("x"))
		y, e := f(coeffs, x)
		if e != nil {
			t.Fatal(e)
		}
		bound := num("k") * float64(epsilon[T]()) * num("mag")
		at := fmt.Sprintf("%s row=%d", file, i)
		within(&fails, at, "O", float64(y), num("o"), bound)
		sum := T(0)
		for j, c := range coeffs {
			v, e := p(j, x)
			if e != nil {
				t.Fatal(e)
			}
			sum = T(c*v) + sum
		}
		within(&fails, at, "P", float64(y), float64(sum), 2*bound)
	}
	if len(fails) > 0 {
		t.Error(strings.Join(fails, "\n"))
	}
}

func TestSeriesReplays(t *testing.T) { seriesReplays[float64](t); seriesReplays[float32](t) }

func TestFamilyRulesSupportSymmetry(t *testing.T) {
	for _, f := range []Family[float64]{Legendre[float64](), ChebyshevFirst[float64](), ChebyshevSecond[float64](), HermitePhysicists[float64](), HermiteProbabilists[float64](), Laguerre(-0.5), Gegenbauer(-0.25), Jacobi(0.5, 0.5)} {
		equal(t, f.Check(), error(nil))
	}
	equal(t, errors.Is(Laguerre(float32(-1)).Check(), ErrInvalidInput), true)
	for _, v := range []float64{0, -0.5, math.NaN(), inf} {
		equal(t, errorName(Gegenbauer(v).Check()), "lambda")
	}
	equal(t, errorName(Jacobi(0.0, -1.0).Check()), "beta")
	lo, hi := ChebyshevFirst[float64]().Support()
	equal(t, []float64{lo, hi}, []float64{-1, 1})
	lo, hi = Laguerre(0.0).Support()
	equal(t, []float64{lo, hi}, []float64{0, inf})
	lo, hi = HermitePhysicists[float64]().Support()
	equal(t, []float64{lo, hi}, []float64{-inf, inf})
	equal(t, []bool{HermiteProbabilists[float64]().IsSymmetric(), Jacobi(0.5, -0.5).IsSymmetric(), Jacobi(0.5, 0.5).IsSymmetric(), Laguerre(0.0).IsSymmetric()}, []bool{true, false, true, false})
}

func TestHermiteLaguerreValidationOrderAndUnchangedOutput(t *testing.T) {
	nan := math.NaN()
	for _, f := range []func(int, float64) (float64, error){HermiteH[float64], HermiteHe[float64], LaguerreL[float64]} {
		_, e := f(MaxOrder+1, nan)
		equal(t, errors.Is(e, ErrOrderTooLarge) && errorName(e) == "n", true)
	}
	for _, f := range []func(int, float64) (float64, float64, error){HermiteHWithDerivative[float64], HermiteHeWithDerivative[float64], LaguerreLWithDerivative[float64]} {
		_, _, e := f(MaxOrder+1, nan)
		equal(t, errors.Is(e, ErrOrderTooLarge) && errorName(e) == "n", true)
	}
	_, e := GenLaguerreL(MaxOrder+1, -1.0, nan)
	equal(t, errorName(e), "n")
	_, _, e = GenLaguerreLWithDerivative(MaxOrder+1, -1.0, nan)
	equal(t, errorName(e), "n")
	_, e = GenLaguerreL(3, -1.0, 0.5)
	equal(t, errors.Is(e, ErrInvalidInput) && errorName(e) == "alpha", true)
	_, _, e = GenLaguerreLWithDerivative(0, -1.0, nan)
	equal(t, errorName(e), "alpha")
	for _, f := range []func(float64, []float64) error{HermiteHAll[float64], HermiteHeAll[float64], LaguerreLAll[float64], func(x float64, o []float64) error { return GenLaguerreLAll(-1, x, o) }} {
		equal(t, errors.Is(f(nan, nil), ErrEmptySlice), true)
		o := []float64{9, 9, 9}
		equal(t, errors.Is(f(inf, o), ErrInvalidInput), true)
		equal(t, o, []float64{9, 9, 9})
	}
	o := []float64{9, 9, 9}
	equal(t, errorName(GenLaguerreLAll(-1.0, nan, o)), "alpha")
	equal(t, o, []float64{9, 9, 9})
	equal(t, errorName(GenLaguerreLAll(0.0, nan, o)), "x")
	equal(t, o, []float64{9, 9, 9})
}

func seriesBoundaries[T Float](t *testing.T) {
	for _, f := range []func([]T, T) (T, error){ChebyshevSeries[T], LegendreSeries[T]} {
		for _, v := range []struct {
			c    []T
			x, w T
		}{{[]T{1}, maxValue[T](), 1}, {[]T{1, 1}, 2, 3}, {[]T{1, 1}, -2, -1}} {
			y, e := f(v.c, v.x)
			equal(t, e, error(nil))
			equal(t, y, v.w)
		}
		_, e := f(nil, 0)
		equal(t, errors.Is(e, ErrEmptySlice), true)
		for _, bad := range []T{T(inf), T(-inf), T(math.NaN())} {
			_, e = f([]T{1, bad}, bad)
			equal(t, errorName(e), "coeffs")
			_, e = f([]T{1}, bad)
			equal(t, errorName(e), "x")
		}
		c := make([]T, MaxOrder+2)
		c[0] = 1
		y, e := f(c[:MaxOrder+1], 0)
		equal(t, e, error(nil))
		equal(t, y, T(1))
		_, e = f(c, 0)
		equal(t, errors.Is(e, ErrOrderTooLarge) && errorName(e) == "coeffs", true)
	}
}

func TestSeriesAcceptFiniteInputsAndCheckBoundaries(t *testing.T) {
	seriesBoundaries[float64](t)
	seriesBoundaries[float32](t)
}
