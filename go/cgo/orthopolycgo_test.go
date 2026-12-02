//go:build cgo

package orthopolycgo

import (
	"encoding/json"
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

// evaluate adapts fixture arguments to each public precision and retains slice outputs.
func evaluate(t *testing.T, f any, args ...any) []reflect.Value {
	t.Helper()
	fn := reflect.ValueOf(f)
	in := make([]reflect.Value, len(args))
	for i, arg := range args {
		v := reflect.New(fn.Type().In(i))
		data, err := json.Marshal(arg)
		if err != nil {
			t.Fatal(err)
		}
		if err = json.Unmarshal(data, v.Interface()); err != nil {
			t.Fatal(err)
		}
		in[i] = v.Elem()
	}
	out := fn.Call(in)
	if err := out[len(out)-1].Interface(); err != nil {
		t.Fatal(err)
	}
	if len(out) == 2 {
		return []reflect.Value{reflect.ValueOf([]float64{out[0].Float()})}
	}
	result := make([]reflect.Value, 0, len(in))
	for _, v := range in {
		if v.Kind() == reflect.Slice {
			result = append(result, v)
		}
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
	for _, row := range tab.Rows {
		get := func(s string) string { return row[tab.Col(s)] }
		num := func(s string) float64 {
			v, _, e := fixture.Float(get(s))
			if e != nil {
				t.Fatal(e)
			}
			return v
		}
		name, args, bounds, index := fixtureArgs(t, file, row, get, num, rules, eps)
		if name == "" {
			continue
		}

		fs := routines[name]
		pair := [2][]reflect.Value{evaluate(t, fs[2*precision], args...), evaluate(t, fs[2*precision+1], args...)}
		offset := 0
		if file == "discrete" {
			offset = 2
		}
		countValues(t, name, pair, index, offset, bounds, counts, totals)
		if file == "recurrence" && index == 0 {
			solverArgs := []any{pair[0][0].Slice(0, 7).Interface(), pair[0][1].Slice(0, 7).Interface(), make([]float64, 7), make([]float64, 7), make([]float64, 7)}
			fs = routines["gauss_from_recurrence"]
			pair = [2][]reflect.Value{evaluate(t, fs[2*precision], solverArgs...), evaluate(t, fs[2*precision+1], solverArgs...)}
			for i := range 7 {
				countValues(t, "gauss_from_recurrence", pair, i, 2, []float64{0, 0}, counts, totals)
			}
		}
	}
	for name, count := range counts {
		t.Logf("%s%s: equal bits %d/%d", name, suffix, count, totals[name])
	}
}

func countValues(t *testing.T, name string, pair [2][]reflect.Value, index, offset int, bounds []float64, counts, totals map[string]int) {
	t.Helper()
	for j, bound := range bounds {
		a, b := pair[0][offset+j].Index(index).Float(), pair[1][offset+j].Index(index).Float()
		if !(math.Abs(a-b) <= bound) {
			t.Fatalf("%s: %v != %v (bound %g)", name, a, b, bound)
		}
		if math.Float64bits(a) == math.Float64bits(b) {
			counts[name]++
		}
		totals[name]++
	}
}

func gaussArgs(name string, n int, a, b float64) []any {
	var args []any
	if name == "gauss_gen_laguerre" || name == "gauss_gegenbauer" {
		args = []any{a}
	}
	if name == "gauss_jacobi" {
		args = []any{a, b}
	}
	for len(args) < reflect.TypeOf(routines[name][0]).NumIn() {
		args = append(args, make([]float64, n))
	}
	return args
}

func fixtureArgs(t *testing.T, file string, row []string, get func(string) string, num func(string) float64, rules map[string][2][]float64, eps float64) (string, []any, []float64, int) {
	name := get(map[string]string{"gauss": "rule", "recurrence": "family", "series": "function", "discrete": "method"}[file])
	var args []any
	var bounds []float64
	index := 0
	switch file {
	case "gauss":
		n, i := int(num("n")), int(num("i"))
		index = i
		ruleKey := strings.Join(row[:4], ":")
		rule := rules[ruleKey]
		rule[0] = append(rule[0], num("x"))
		rule[1] = append(rule[1], num("w"))
		rules[ruleKey] = rule
		args = gaussArgs(name, n, num("a"), num("b"))
		bounds = []float64{num("kx") * eps * num("s"), num("kw") * eps * num("w")}
	case "recurrence":
		if get("error") != "-" || num("k") > 64 {
			return "", nil, nil, 0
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
	case "discrete":
		rule := rules[strings.Join([]string{get("rule"), get("a"), get("b"), get("n")}, ":")]
		n := int(num("n"))
		index = int(num("k"))
		args = []any{rule[0], rule[1], make([]float64, n), make([]float64, n), make([]float64, 2*n)}
		bounds = []float64{num("k_tol") * eps * num("scale"), num("k_tol") * eps * num("beta")}
	}
	return name, args, bounds, index
}
