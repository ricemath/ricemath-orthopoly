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
		{"hermite_h", func(n int, _, _, x T) (T, error) { return HermiteH(n, x) }, func(n int, _, _, x T) (T, T, error) { return HermiteHWithDerivative(n, x) }, func(_, _, x T, o []T) error { return HermiteHAll(x, o) }, 110},
		{"hermite_he", func(n int, _, _, x T) (T, error) { return HermiteHe(n, x) }, func(n int, _, _, x T) (T, T, error) { return HermiteHeWithDerivative(n, x) }, func(_, _, x T, o []T) error { return HermiteHeAll(x, o) }, 110},
		{"laguerre_l", func(n int, _, _, x T) (T, error) { return LaguerreL(n, x) }, func(n int, _, _, x T) (T, T, error) { return LaguerreLWithDerivative(n, x) }, func(_, _, x T, o []T) error { return LaguerreLAll(x, o) }, 144},
		{"gen_laguerre_l", func(n int, a, _, x T) (T, error) { return GenLaguerreL(n, a, x) }, func(n int, a, _, x T) (T, T, error) { return GenLaguerreLWithDerivative(n, a, x) }, func(a, _, x T, o []T) error { return GenLaguerreLAll(a, x, o) }, 576},
		{"gegenbauer_c", func(n int, a, _, x T) (T, error) { return GegenbauerC(n, a, x) }, func(n int, a, _, x T) (T, T, error) { return GegenbauerCWithDerivative(n, a, x) }, func(a, _, x T, o []T) error { return GegenbauerCAll(a, x, o) }, 1080},
		{"jacobi_p", JacobiP[T], JacobiPWithDerivative[T], JacobiPAll[T], 1296},
	} {
		t.Run(f.name, func(t *testing.T) {
			want := map[bool]int{false: f.count, true: map[string]int{"hermite_h": 94, "hermite_he": 99, "laguerre_l": 143, "gen_laguerre_l": 572, "gegenbauer_c": 1079, "jacobi_p": 1295}[f.name]}[is32[T]()]
			equal(t, []int{replayEval(t, f.name, f.v), replayEvalWithDerivative(t, f.name, f.d), replayEvalAll(t, f.name, f.all)}, []int{want, want, want})
			nan := T(math.NaN())
			_, e := f.v(MaxOrder+1, nan, nan, nan)
			equal(t, errors.Is(e, ErrOrderTooLarge) && errorName(e) == "n", true)
			_, _, e = f.d(MaxOrder+1, nan, nan, nan)
			equal(t, errors.Is(e, ErrOrderTooLarge) && errorName(e) == "n", true)
			equal(t, errors.Is(f.all(nan, nan, nan, nil), ErrEmptySlice), true)
			out := []T{9, 9, 9}
			equal(t, errors.Is(f.all(nan, nan, nan, out), ErrInvalidInput), true)
			equal(t, out, []T{9, 9, 9})
		})
	}
}

func TestHermiteLaguerreGegenbauerJacobiReplays(t *testing.T) {
	familyReplays[float64](t)
	familyReplays[float32](t)
}

func seriesReplays[T Float](t *testing.T) {
	file := map[bool]string{false: "../tests/fixtures/series.tsv", true: "../tests/fixtures/series_f32.tsv"}[is32[T]()]
	table, err := fixture.Read(file)
	equal(t, err, error(nil))
	equal(t, len(table.Rows), 280)
	var fails []string
	for i, r := range table.Rows {
		nums, e := fixture.Floats(strings.Join([]string{r[table.Col("x")], r[table.Col("o")], r[table.Col("mag")], r[table.Col("k")]}, ","))
		equal(t, e, error(nil))
		cs, e := fixture.Floats(r[table.Col("coeffs")])
		equal(t, e, error(nil))
		coeffs := make([]T, len(cs))
		for j, c := range cs {
			coeffs[j] = T(c)
		}
		f, p := ChebyshevSeries[T], ChebyshevT[T]
		if r[table.Col("function")] == "legendre_series" {
			f, p = LegendreSeries[T], LegendreP[T]
		}
		x := T(nums[0])
		y, e := f(coeffs, x)
		equal(t, e, error(nil))
		bound := nums[3] * float64(epsilon[T]()) * nums[2]
		at := fmt.Sprintf("%s row=%d", file, i)
		within(&fails, at, "O", float64(y), nums[1], bound)
		sum := 0.0
		for j, c := range coeffs {
			v, e := p(j, x)
			equal(t, e, error(nil))
			sum = float64(c)*float64(v) + sum
		}
		within(&fails, at, "P", float64(y), sum, 2*bound)
	}
	equal(t, fails, []string(nil))
	seriesBoundaries[T](t)
}

func TestSeriesReplaysAndBoundaries(t *testing.T) {
	seriesReplays[float64](t)
	seriesReplays[float32](t)
}

func TestFamilyRulesSupportSymmetry(t *testing.T) {
	equal(t, Legendre[float64]().Check(), error(nil))
	equal(t, Laguerre(-0.5).Check(), error(nil))
	lo, hi := ChebyshevFirst[float64]().Support()
	equal(t, []float64{lo, hi}, []float64{-1, 1})
	lo, hi = Laguerre(0.0).Support()
	equal(t, []float64{lo, hi}, []float64{0, inf})
	lo32, hi32 := Laguerre(float32(0)).Support()
	equal(t, []float32{lo32, hi32}, []float32{0, float32(inf)})
	equal(t, []bool{HermiteProbabilists[float64]().IsSymmetric(), Jacobi(0.5, -0.5).IsSymmetric(), Jacobi(0.5, 0.5).IsSymmetric()}, []bool{true, false, true})
	equal(t, errors.Is(Laguerre(float32(-1)).Check(), ErrInvalidInput), true)
	for _, v := range []float64{0, -0.5, math.NaN(), inf} {
		equal(t, errorName(Gegenbauer(v).Check()), "lambda")
	}
	equal(t, errorName(Jacobi(0.0, -1.0).Check()), "beta")
}

func TestLaguerreInvalidAlpha(t *testing.T) {
	_, e := GenLaguerreL(3, -1.0, 0.5)
	equal(t, errors.Is(e, ErrInvalidInput) && errorName(e) == "alpha", true)
	_, _, e = GenLaguerreLWithDerivative(0, -1.0, math.NaN())
	equal(t, errorName(e), "alpha")
	out := []float64{9, 9, 9}
	equal(t, errorName(GenLaguerreLAll(-1.0, math.NaN(), out)), "alpha")
	equal(t, out, []float64{9, 9, 9})
	equal(t, errorName(GenLaguerreLAll(0.0, math.NaN(), out)), "x")
	equal(t, out, []float64{9, 9, 9})
}

func seriesResult[T Float](v T, e error) []any { return []any{v, e} }

func seriesBoundaries[T Float](t *testing.T) {
	for _, f := range []func([]T, T) (T, error){ChebyshevSeries[T], LegendreSeries[T]} {
		equal(t, []any{seriesResult(f([]T{1}, maxValue[T]())), seriesResult(f([]T{1, 1}, 2)), seriesResult(f([]T{1, 1}, -2))}, []any{[]any{T(1), nil}, []any{T(3), nil}, []any{T(-1), nil}})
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
