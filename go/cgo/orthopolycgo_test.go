//go:build cgo

package orthopolycgo

import (
	"errors"
	"math"
	"reflect"
	"strings"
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

var routines = map[string][4]any{
	"gauss_legendre":         {op.GaussLegendre[float64], GaussLegendre, op.GaussLegendre[float32], GaussLegendreF32},
	"gauss_chebyshev_t":      {op.GaussChebyshevT[float64], GaussChebyshevT, op.GaussChebyshevT[float32], GaussChebyshevTF32},
	"gauss_chebyshev_u":      {op.GaussChebyshevU[float64], GaussChebyshevU, op.GaussChebyshevU[float32], GaussChebyshevUF32},
	"gauss_lobatto_legendre": {op.GaussLobattoLegendre[float64], GaussLobattoLegendre, op.GaussLobattoLegendre[float32], GaussLobattoLegendreF32},
	"gauss_radau_legendre":   {op.GaussRadauLegendre[float64], GaussRadauLegendre, op.GaussRadauLegendre[float32], GaussRadauLegendreF32},
	"gauss_hermite":          {op.GaussHermite[float64], GaussHermite, op.GaussHermite[float32], GaussHermiteF32},
	"gauss_hermite_e":        {op.GaussHermiteE[float64], GaussHermiteE, op.GaussHermiteE[float32], GaussHermiteEF32},
	"gauss_laguerre":         {op.GaussLaguerre[float64], GaussLaguerre, op.GaussLaguerre[float32], GaussLaguerreF32},
	"gauss_gen_laguerre":     {op.GaussGenLaguerre[float64], GaussGenLaguerre, op.GaussGenLaguerre[float32], GaussGenLaguerreF32},
	"gauss_gegenbauer":       {op.GaussGegenbauer[float64], GaussGegenbauer, op.GaussGegenbauer[float32], GaussGegenbauerF32},
	"gauss_jacobi":           {op.GaussJacobi[float64], GaussJacobi, op.GaussJacobi[float32], GaussJacobiF32},
	"gauss_from_recurrence":  {op.GaussFromRecurrence[float64], GaussFromRecurrence, op.GaussFromRecurrence[float32], GaussFromRecurrenceF32},
	"recurrence_table":       {op.RecurrenceTable[float64], RecurrenceTable, op.RecurrenceTable[float32], RecurrenceTableF32},
	"chebyshev_series":       {op.ChebyshevSeries[float64], ChebyshevSeries, op.ChebyshevSeries[float32], ChebyshevSeriesF32},
	"legendre_series":        {op.LegendreSeries[float64], LegendreSeries, op.LegendreSeries[float32], LegendreSeriesF32},
	"stieltjes":              {op.Stieltjes[float64], Stieltjes, op.Stieltjes[float32], StieltjesF32},
	"lanczos":                {op.Lanczos[float64], Lanczos, op.Lanczos[float32], LanczosF32},
}

// evaluate adapts the shared fixture inputs to either public precision signature.
func evaluate(t *testing.T, f any, args ...any) [][]float64 {
	t.Helper()
	fn := reflect.ValueOf(f)
	in := make([]reflect.Value, len(args))
	for i, arg := range args {
		typ := fn.Type().In(i)
		in[i] = reflect.New(typ).Elem()
		switch v := arg.(type) {
		case []float64:
			in[i] = reflect.MakeSlice(typ, len(v), len(v))
			for j, x := range v {
				in[i].Index(j).SetFloat(x)
			}
		case op.Family[float64]:
			in[i].FieldByName("Kind").SetInt(int64(v.Kind))
			for name, x := range map[string]float64{"Alpha": v.Alpha, "Beta": v.Beta, "Lambda": v.Lambda} {
				in[i].FieldByName(name).SetFloat(x)
			}
		default:
			in[i].Set(reflect.ValueOf(arg).Convert(typ))
		}
	}
	out := fn.Call(in)
	if err := out[len(out)-1].Interface(); err != nil {
		t.Fatal(err)
	}
	var result [][]float64
	for _, v := range in {
		if v.Kind() == reflect.Slice {
			a := make([]float64, v.Len())
			for j := range a {
				a[j] = v.Index(j).Float()
			}
			result = append(result, a)
		}
	}
	if len(out) == 2 {
		result = [][]float64{{out[0].Float()}}
	}
	return result
}

// Given every fixture row, when both public APIs run, then their values agree within row bounds.
func TestAgreement(t *testing.T) {
	for precision, suffix := range []string{".tsv", "_f32.tsv"} {
		eps := math.Ldexp(1, -52)
		if precision == 1 {
			eps = math.Ldexp(1, -23)
		}
		rules := map[string][2][]float64{}
		for _, file := range []string{"gauss", "recurrence", "series", "discrete"} {
			agreementFile(t, precision, suffix, eps, rules, file)
		}
	}
}

func agreementFile(t *testing.T, precision int, suffix string, eps float64, rules map[string][2][]float64, file string) {
	tab, err := fixture.Read("../../tests/fixtures/" + file + suffix)
	if err != nil {
		t.Fatal(err)
	}
	counts, totals := map[string]int{}, map[string]int{}
	cache := map[string][2][][]float64{}
	for _, row := range tab.Rows {
		get := func(s string) string { return row[tab.Col(s)] }
		num := func(s string) float64 {
			v, _, e := fixture.Float(get(s))
			if e != nil {
				t.Fatal(e)
			}
			return v
		}
		key := strings.Join(row[:min(4, len(row))], ":")
		name := get(map[string]string{"gauss": "rule", "recurrence": "family", "series": "function", "discrete": "method"}[file])
		var args []any
		var bounds []float64
		index := 0
		switch file {
		case "gauss":
			n, i := int(num("n")), int(num("i"))
			index = i
			ruleKey := strings.Join([]string{name, get("a"), get("b"), get("n")}, ":")
			rule := rules[ruleKey]
			rule[0] = append(rule[0], num("x"))
			rule[1] = append(rule[1], num("w"))
			rules[ruleKey] = rule
			key = ruleKey
			args = []any{make([]float64, n), make([]float64, n)}
			if name == "gauss_hermite" || name == "gauss_hermite_e" || name == "gauss_laguerre" || name == "gauss_gen_laguerre" || name == "gauss_gegenbauer" || name == "gauss_jacobi" {
				args = append(args, make([]float64, n))
			}
			if name == "gauss_gen_laguerre" || name == "gauss_gegenbauer" {
				args = append([]any{num("a")}, args...)
			}
			if name == "gauss_jacobi" {
				args = append([]any{num("a"), num("b")}, args...)
			}
			bounds = []float64{num("kx") * eps * num("s"), num("kw") * eps * num("w")}
		case "recurrence":
			if get("error") != "-" || num("k") > 64 {
				continue
			}
			kinds := map[string]op.FamilyKind{"legendre": op.KindLegendre, "chebyshev_t": op.KindChebyshevT, "chebyshev_u": op.KindChebyshevU, "hermite_h": op.KindHermiteH, "hermite_he": op.KindHermiteHe, "laguerre": op.KindLaguerre, "gegenbauer": op.KindGegenbauer, "jacobi": op.KindJacobi}
			f := op.Family[float64]{Kind: kinds[name], Alpha: num("a"), Beta: num("b"), Lambda: num("a")}
			name = "recurrence_table"
			index = int(num("k"))
			args = []any{f, make([]float64, 65), make([]float64, 65)}
			bounds = []float64{num("k_tol") * eps * num("scale"), num("k_tol") * eps * num("beta")}
		case "series":
			coeffs, e := fixture.Floats(get("coeffs"))
			if e != nil {
				t.Fatal(e)
			}
			args = []any{coeffs, num("x")}
			bounds = []float64{num("k") * eps * num("mag")}
			key = strings.Join(row, ":")
		case "discrete":
			rule := rules[strings.Join([]string{get("rule"), get("a"), get("b"), get("n")}, ":")]
			n := int(num("n"))
			key = strings.Join(row[:5], ":")
			index = int(num("k"))
			args = []any{rule[0], rule[1], make([]float64, n), make([]float64, n), make([]float64, 2*n)}
			bounds = []float64{num("k_tol") * eps * num("scale"), num("k_tol") * eps * num("beta")}
		}
		pair, ok := cache[key]
		if !ok {
			fs, exists := routines[name]
			if !exists {
				t.Fatal("unknown routine", name)
			}
			pair = [2][][]float64{evaluate(t, fs[2*precision], args...), evaluate(t, fs[2*precision+1], args...)}
			cache[key] = pair
		}
		offset := 0
		if file == "discrete" {
			offset = 2
		}
		for j, bound := range bounds {
			counts[name] += compare(t, pair[0][offset+j][index], pair[1][offset+j][index], bound)
			totals[name]++
		}
	}
	for name, count := range counts {
		t.Logf("%s%s: equal bits %d/%d", name, suffix, count, totals[name])
	}
}
