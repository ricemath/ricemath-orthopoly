//go:build cgo

package orthopolycgo

import (
	"encoding/json"
	"errors"
	"math"
	"reflect"
	"slices"
	"strings"
	"testing"

	op "github.com/ricemath/ricemath-orthopoly-rust/go"
	"github.com/ricemath/ricemath-orthopoly-rust/go/internal/fixture"
)

// Given each reachable rule error, when cgo and pure Go raise it in both types,
// then the typed payloads are equal and a later call is unaffected (SVERIF D5).
func TestBindingErrorContracts(t *testing.T) {
	errorParity(t, GaussLegendre, op.GaussLegendre[float64])
	errorParity(t, GaussLegendreF32, op.GaussLegendre[float32])
	stalls(t, GaussFromRecurrence, math.MaxFloat64)
	stalls(t, GaussFromRecurrenceF32, math.MaxFloat32)
}

// Finite extreme coefficients overflow the QL iteration: no convergence.
func stalls[T op.Float](t *testing.T, solve func(a, b, x, w, s []T) error, huge T) {
	t.Helper()
	out := func() []T { return make([]T, 2) }
	err := solve([]T{-huge, huge}, []T{1, 1}, out(), out(), out())
	var stalled *op.NoConvergenceError
	require(t, errors.As(err, &stalled) && stalled.Reason != "", err)
}

func errorParity[T op.Float](t *testing.T, bound, pure func([]T, []T) error) {
	t.Helper()
	large := make([]T, op.MaxOrder+2)
	for _, tc := range [][2][]T{{nil, nil}, {{7, 7}, {8}}, {large, large}} {
		got, want := bound(tc[0], tc[1]), pure(tc[0], tc[1])
		require(t, want != nil && reflect.DeepEqual(got, want), got, want)
	}
	require(t, bound(make([]T, 2), make([]T, 2)) == nil, "later call failed")
}

// Given invalid Jacobi input, when called, then typed errors preserve every slice.
func TestErrors(t *testing.T) {
	x, w, s := []float64{7, 7, 7}, []float64{8, 8, 8}, []float64{9, 9, 9}
	err := GaussJacobi(-1, 0, x, w, s)
	var invalid *op.InvalidInputError
	require(t, errors.Is(err, op.ErrInvalidInput) && errors.As(err, &invalid) && invalid.Name == "alpha", err)
	require(t, reflect.DeepEqual(x, []float64{7, 7, 7}) && reflect.DeepEqual(w, []float64{8, 8, 8}) && reflect.DeepEqual(s, []float64{9, 9, 9}), "outputs changed")
	var empty *op.EmptySliceError
	err = GaussLegendre(nil, nil)
	require(t, errors.Is(err, op.ErrEmptySlice) && errors.As(err, &empty) && empty.Name == "nodes", err)
	var got, want *op.LengthMismatchError
	err = GaussLegendre(x, w[:2])
	pure := op.GaussLegendre(x, w[:2])
	require(t, errors.Is(err, op.ErrLengthMismatch) && errors.As(err, &got) && errors.As(pure, &want) && *got == *want, err, pure)
}

func BenchmarkGaussJacobiGo(b *testing.B)    { benchmarkJacobi(b, op.GaussJacobi[float64]) }
func BenchmarkGaussJacobiCgo(b *testing.B)   { benchmarkJacobi(b, GaussJacobi) }
func BenchmarkGaussLegendreGo(b *testing.B)  { benchmarkLegendre(b, op.GaussLegendre[float64]) }
func BenchmarkGaussLegendreCgo(b *testing.B) { benchmarkLegendre(b, GaussLegendre) }
func benchmarkJacobi(b *testing.B, f func(float64, float64, []float64, []float64, []float64) error) {
	x, w, s := make([]float64, 64), make([]float64, 64), make([]float64, 64)
	for b.Loop() {
		require(b, f(0.25, 0.5, x, w, s) == nil, "benchmark failed")
	}
}

func benchmarkLegendre(b *testing.B, f func([]float64, []float64) error) {
	x, w := make([]float64, 128), make([]float64, 128)
	for b.Loop() {
		require(b, f(x, w) == nil, "benchmark failed")
	}
}

var routines = map[string][4]any{
	"gauss_legendre": {op.GaussLegendre[float64], GaussLegendre, op.GaussLegendre[float32], GaussLegendreF32}, "gauss_chebyshev_t": {op.GaussChebyshevT[float64], GaussChebyshevT, op.GaussChebyshevT[float32], GaussChebyshevTF32},
	"gauss_chebyshev_u": {op.GaussChebyshevU[float64], GaussChebyshevU, op.GaussChebyshevU[float32], GaussChebyshevUF32}, "gauss_lobatto_legendre": {op.GaussLobattoLegendre[float64], GaussLobattoLegendre, op.GaussLobattoLegendre[float32], GaussLobattoLegendreF32},
	"gauss_radau_legendre": {op.GaussRadauLegendre[float64], GaussRadauLegendre, op.GaussRadauLegendre[float32], GaussRadauLegendreF32}, "gauss_hermite": {op.GaussHermite[float64], GaussHermite, op.GaussHermite[float32], GaussHermiteF32},
	"gauss_hermite_e": {op.GaussHermiteE[float64], GaussHermiteE, op.GaussHermiteE[float32], GaussHermiteEF32}, "gauss_laguerre": {op.GaussLaguerre[float64], GaussLaguerre, op.GaussLaguerre[float32], GaussLaguerreF32},
	"gauss_gen_laguerre": {op.GaussGenLaguerre[float64], GaussGenLaguerre, op.GaussGenLaguerre[float32], GaussGenLaguerreF32}, "gauss_gegenbauer": {op.GaussGegenbauer[float64], GaussGegenbauer, op.GaussGegenbauer[float32], GaussGegenbauerF32},
	"gauss_jacobi": {op.GaussJacobi[float64], GaussJacobi, op.GaussJacobi[float32], GaussJacobiF32}, "gauss_from_recurrence": {op.GaussFromRecurrence[float64], GaussFromRecurrence, op.GaussFromRecurrence[float32], GaussFromRecurrenceF32},
	"recurrence_table": {op.RecurrenceTable[float64], RecurrenceTable, op.RecurrenceTable[float32], RecurrenceTableF32}, "chebyshev_series": {op.ChebyshevSeries[float64], ChebyshevSeries, op.ChebyshevSeries[float32], ChebyshevSeriesF32},
	"legendre_series": {op.LegendreSeries[float64], LegendreSeries, op.LegendreSeries[float32], LegendreSeriesF32}, "stieltjes": {op.Stieltjes[float64], Stieltjes, op.Stieltjes[float32], StieltjesF32},
	"lanczos": {op.Lanczos[float64], Lanczos, op.Lanczos[float32], LanczosF32},
}

// evaluate adapts fixture arguments to each public precision and retains slice outputs.
func evaluate(t *testing.T, f any, args ...any) []reflect.Value {
	t.Helper()
	fn, in := reflect.ValueOf(f), make([]reflect.Value, len(args))
	for i, arg := range args {
		v := reflect.New(fn.Type().In(i))
		data, err := json.Marshal(arg)
		require(t, err == nil, err)
		require(t, json.Unmarshal(data, v.Interface()) == nil, "argument conversion failed")
		in[i] = v.Elem()
	}
	out := fn.Call(in)
	require(t, out[len(out)-1].IsNil(), out[len(out)-1].Interface())
	if len(out) == 2 {
		return []reflect.Value{reflect.ValueOf([]float64{out[0].Float()})}
	}
	return slices.DeleteFunc(in, func(v reflect.Value) bool { return v.Kind() != reflect.Slice })
}

// Given every fixture row, when both public APIs run, then their values agree within row bounds.
func TestAgreement(t *testing.T) {
	for precision, suffix := range []string{".tsv", "_f32.tsv"} {
		eps := []float64{math.Ldexp(1, -52), math.Ldexp(1, -23)}[precision]
		rules := map[string][2][]float64{}
		for _, file := range []string{"gauss", "recurrence", "series", "discrete"} {
			agreementFile(t, precision, suffix, eps, rules, file)
		}
	}
}

func agreementFile(t *testing.T, precision int, suffix string, eps float64, rules map[string][2][]float64, file string) {
	tab, err := fixture.Read("../../tests/fixtures/" + file + suffix)
	require(t, err == nil, err)
	counts, totals := map[string]int{}, map[string]int{}
	for _, row := range tab.Rows {
		get := func(s string) string { return row[tab.Col(s)] }
		num := func(s string) float64 {
			v, _, e := fixture.Float(get(s))
			require(t, e == nil, e)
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
		require(t, math.Abs(a-b) <= bound, name, a, b, "bound", bound)
		if math.Float64bits(a) == math.Float64bits(b) {
			counts[name]++
		}
		totals[name]++
	}
}

func fixtureArgs(t *testing.T, file string, row []string, get func(string) string, num func(string) float64, rules map[string][2][]float64, eps float64) (string, []any, []float64, int) {
	name, index := row[0], 0
	var args []any
	var bounds []float64
	switch file {
	case "gauss":
		key := strings.Join(row[:4], ":")
		rule := rules[key]
		rule[0], rule[1] = append(rule[0], num("x")), append(rule[1], num("w"))
		rules[key] = rule
		args = make([]any, reflect.TypeOf(routines[name][0]).NumIn())
		for i := range args {
			args[i] = make([]float64, int(num("n")))
		}
		switch name {
		case "gauss_gen_laguerre", "gauss_gegenbauer":
			args[0] = num("a")
		case "gauss_jacobi":
			args[0], args[1] = num("a"), num("b")
		}
		index, bounds = int(num("i")), []float64{num("kx") * eps * num("s"), num("kw") * eps * num("w")}
	case "recurrence":
		if get("error") != "-" || num("k") > 64 {
			return "", nil, nil, 0
		}
		kinds := map[string]op.FamilyKind{"legendre": op.KindLegendre, "chebyshev_t": op.KindChebyshevT, "chebyshev_u": op.KindChebyshevU, "hermite_h": op.KindHermiteH, "hermite_he": op.KindHermiteHe, "laguerre": op.KindLaguerre, "gegenbauer": op.KindGegenbauer, "jacobi": op.KindJacobi}
		args = []any{op.Family[float64]{Kind: kinds[name], Alpha: num("a"), Beta: num("b"), Lambda: num("a")}, make([]float64, 65), make([]float64, 65)}
		name = "recurrence_table"
	case "series":
		coeffs, e := fixture.Floats(get("coeffs"))
		require(t, e == nil, e)
		args, bounds = []any{coeffs, num("x")}, []float64{num("k") * eps * num("mag")}
	case "discrete":
		rule := rules[strings.Join(row[1:5], ":")]
		n := int(num("n"))
		args = []any{rule[0], rule[1], make([]float64, n), make([]float64, n), make([]float64, 2*n)}
	}
	if file == "recurrence" || file == "discrete" {
		index, bounds = int(num("k")), []float64{num("k_tol") * eps * num("scale"), num("k_tol") * eps * num("beta")}
	}
	return name, args, bounds, index
}

func require(t testing.TB, ok bool, values ...any) {
	t.Helper()
	if !ok {
		t.Fatal(values...)
	}
}

// Given an out-of-range family kind, when the cgo table is called, then C status 9
// (unknown_family) is returned as a plain error that names it (SVERIF D5).
func TestUnknownFamilyStatus(t *testing.T) {
	bad := op.Family[float64]{Kind: op.FamilyKind(99)}
	err := RecurrenceTable(bad, make([]float64, 2), make([]float64, 2))
	require(t, err != nil && err.Error() == "orthopolycgo: C status 9 (unknown_family)", err)
	require(t, RecurrenceTable(op.Legendre[float64](), make([]float64, 2), make([]float64, 2)) == nil, "later call failed")
}
