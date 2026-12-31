package orthopoly

import (
	"errors"
	"fmt"
	"io/fs"
	"math"
	"reflect"
	"regexp"
	"slices"
	"strconv"
	"strings"
	"testing"

	"ricemath.com/orthopoly/internal/fixture"
)

type discreteMethod[T Float] func(nodes, weights, alpha, beta, work []T) error

func discreteMethods[T Float]() map[string]discreteMethod[T] {
	return map[string]discreteMethod[T]{"stieltjes": Stieltjes[T], "lanczos": Lanczos[T]}
}

// oracleRules reads the oracle Gauss rules of gauss.tsv, keyed by rule, a, b and n, rounded to T.
func oracleRules[T Float](t *testing.T) map[string][2][]T {
	t.Helper()
	table, err := fixture.Read("testdata/fixtures/gauss.tsv")
	if err != nil {
		t.Fatal(err)
	}
	rules := map[string][2][]T{}
	for _, r := range table.Rows {
		get := func(s string) string { return r[table.Col(s)] }
		key := strings.Join([]string{get("rule"), get("a"), get("b"), get("n")}, ":")
		p := rules[key]
		rules[key] = [2][]T{append(p[0], T(ruleNumber(t, get("x")))), append(p[1], T(ruleNumber(t, get("w"))))}
	}
	return rules
}

// discreteReplay returns the number of rows of one method; it fails on a coefficient out of tolerance.
func discreteReplay[T Float](t *testing.T, method string, f discreteMethod[T]) int {
	t.Helper()
	table, rules, eps := ruleTable[T](t, "discrete"), oracleRules[T](t), float64(epsilon[T]())
	var fails []string
	var alpha, beta []T
	count := 0
	for _, r := range table.Rows {
		get := func(s string) string { return r[table.Col(s)] }
		if get("method") != method {
			continue
		}
		count++
		n, errN := strconv.Atoi(get("n"))
		k, errK := strconv.Atoi(get("k"))
		if errN != nil || errK != nil {
			t.Fatal(errors.Join(errN, errK))
		}
		at := fmt.Sprintf("%s %s a=%s b=%s n=%d k=%d", method, get("rule"), get("a"), get("b"), n, k)
		if k == 0 {
			rule, ok := rules[strings.Join([]string{get("rule"), get("a"), get("b"), get("n")}, ":")]
			if !ok {
				t.Fatal(at, ": no oracle rule")
			}
			alpha, beta = slices.Repeat([]T{T(math.NaN())}, n), slices.Repeat([]T{T(math.NaN())}, n)
			if err := f(rule[0], rule[1], alpha, beta, make([]T, 2*n)); err != nil {
				fails = append(fails, at+": "+err.Error())
			}
		}
		num := func(s string) float64 { return ruleNumber(t, get(s)) }
		tol := num("k_tol") * eps
		within(&fails, at, "O alpha", float64(alpha[k]), num("alpha"), tol*num("scale"))
		within(&fails, at, "O beta", float64(beta[k]), num("beta"), tol*num("beta"))
	}
	if len(fails) > 0 {
		t.Errorf("%s: %d failures:\n%s", method, len(fails), strings.Join(fails[:min(len(fails), 20)], "\n"))
	}
	return count
}

// Given the 2600 rows of each discrete file, when the replay runs for both methods, then every
// coefficient is within its tolerance.
func TestDiscreteReplay(t *testing.T) {
	for name, f := range discreteMethods[float64]() {
		equal(t, discreteReplay(t, name, f), 1300)
	}
	for name, f := range discreteMethods[float32]() {
		equal(t, discreteReplay(t, name, f), 1300)
	}
}

// Given simultaneous faults, when a method runs, then the first error of the specified order
// is returned, and a bad weight or node writes no slice.
func TestDiscreteEdgeCases(t *testing.T) {
	discreteEdges[float64](t)
	discreteEdges[float32](t)
}

func discreteEdges[T Float](t *testing.T) {
	for name, method := range discreteMethods[T]() {
		sentinel := T(7)
		a, b, work := []T{sentinel, sentinel}, []T{sentinel, sentinel}, slices.Repeat([]T{sentinel}, 4)
		x, w, nan, inf := []T{-1, 1}, []T{1, 1}, T(math.NaN()), T(math.Inf(1))
		cases := []struct {
			nodes, weights, alpha, beta, work []T
			want                              error
			field                             string
		}{
			{nil, nil, a, b, nil, ErrEmptySlice, "nodes"},
			{x, nil, a, nil, nil, ErrLengthMismatch, "weights"},
			{x, w, a, nil, nil, ErrLengthMismatch, "beta"},
			{x, w, nil, nil, nil, ErrLengthMismatch, "alpha"},
			{x, w, a, b, nil, ErrLengthMismatch, "work"},
			{[]T{inf, inf}, []T{0, 1}, a, b, work, ErrInvalidInput, "weights"},
			{[]T{inf, inf}, []T{-1, 1}, a, b, work, ErrInvalidInput, "weights"},
			{[]T{inf, inf}, []T{inf, 1}, a, b, work, ErrInvalidInput, "weights"},
			{[]T{inf, inf}, []T{nan, 1}, a, b, work, ErrInvalidInput, "weights"},
			{[]T{inf, 1}, w, a, b, work, ErrInvalidInput, "nodes"},
			{[]T{nan, 1}, w, a, b, work, ErrInvalidInput, "nodes"},
		}
		for i := range cases {
			c := &cases[i]
			err := method(c.nodes, c.weights, c.alpha, c.beta, c.work)
			if !errors.Is(err, c.want) || errorName(err) != c.field {
				t.Fatalf("%s case %d: got %v, want %v naming %s", name, i, err, c.want, c.field)
			}
		}
		equal(t, [][]T{a, b, work}, [][]T{{7, 7}, {7, 7}, {7, 7, 7, 7}})

		equal(t, method([]T{0.5}, []T{1}, a[:1], b[:1], work[:2]), error(nil))
		equal(t, []T{a[0], b[0]}, []T{0.5, 1})

		x, w = []T{1, -1}, []T{1, 3}
		equal(t, method(x, w, a, b, work), error(nil))
		tol := 32 * epsilon[T]()
		for i, want := range []T{-0.5, 0.5, 0.75} {
			got := []T{a[0], a[1], b[1]}[i]
			if fabs(got-want) > tol {
				t.Fatalf("%s: coefficient %d is %v, want %v", name, i, got, want)
			}
		}
		equal(t, b[0], T(4))
		ap, bp := []T{0}, []T{0}
		equal(t, method(x, w, ap, bp, work), error(nil))
		equal(t, []T{ap[0], bp[0]}, []T{a[0], b[0]})
	}
}

// Given a measure with one support point, when Stieltjes needs two coefficients, then it reports
// no convergence.
func TestStieltjesBreakdown(t *testing.T) {
	err := Stieltjes([]float64{0, 0}, []float64{1, 1}, make([]float64, 2), make([]float64, 2), make([]float64, 4))
	equal(t, errors.Is(err, ErrNoConvergence), true)
}

// generatedRustForms reads only generator-owned declarations; their ports follow the plain function.
func generatedRustForms(t *testing.T) map[string]bool {
	t.Helper()
	source := repoDir(t, "src")
	entries, err := fs.ReadDir(source, "generated")
	if errors.Is(err, fs.ErrNotExist) {
		return nil
	}
	if err != nil {
		t.Fatal(err)
	}
	names := make(map[string]bool)
	declaration := regexp.MustCompile(`(?m)^pub fn (\w+)\(`)
	for _, entry := range entries {
		if entry.IsDir() || !strings.HasSuffix(entry.Name(), ".rs") {
			continue
		}
		text, err := fs.ReadFile(source, "generated/"+entry.Name())
		if err != nil {
			t.Fatal(err)
		}
		for _, match := range declaration.FindAllStringSubmatch(string(text), -1) {
			names[match[1]] = true
		}
	}
	return names
}

var rustExport = regexp.MustCompile(`(?m)^pub use [a-z_]+::(\{[^}]*\}|\w+);`)

// Given src/lib.rs, when the test runs, then each function of the pub use lines has its Go function.
func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	src, err := fs.ReadFile(repoDir(t, "src"), "lib.rs")
	if err != nil {
		t.Fatal(err)
	}
	generated := generatedRustForms(t)
	var rust []string
	for _, m := range rustExport.FindAllStringSubmatch(string(src), -1) {
		// The uncertain forms get their Go ports in the Go row.
		if strings.HasPrefix(m[0], "pub use uncertain::") {
			continue
		}
		for _, name := range strings.FieldsFunc(m[1], func(r rune) bool { return strings.ContainsRune("{}, \n", r) }) {
			if !generated[name] && !slices.Contains([]string{"Error", "MAX_ORDER", "Family", "Float", "ExactNumber", "Fraction"}, name) {
				rust = append(rust, name)
			}
		}
	}
	ports := goPorts()
	keys := make([]string, 0, len(ports))
	for name, f := range ports {
		keys = append(keys, name)
		if reflect.TypeOf(f).Kind() != reflect.Func {
			t.Errorf("%s is not a function", name)
		}
	}
	slices.Sort(rust)
	slices.Sort(keys)
	if !slices.Equal(rust, keys) || len(rust) != 45 {
		t.Fatalf("Rust functions %v differ from Go ports %v", rust, keys)
	}
}

func goPorts() map[string]any {
	return map[string]any{
		"chebyshev_t": ChebyshevT[float64], "chebyshev_t_all": ChebyshevTAll[float64],
		"chebyshev_t_with_derivative": ChebyshevTWithDerivative[float64], "chebyshev_u": ChebyshevU[float64],
		"chebyshev_u_all": ChebyshevUAll[float64], "chebyshev_u_with_derivative": ChebyshevUWithDerivative[float64],
		"legendre_p": LegendreP[float64], "legendre_p_all": LegendrePAll[float64],
		"legendre_p_with_derivative": LegendrePWithDerivative[float64],
		"lanczos":                    Lanczos[float64], "stieltjes": Stieltjes[float64],
		"gauss_chebyshev_t": GaussChebyshevT[float64], "gauss_chebyshev_u": GaussChebyshevU[float64],
		"gauss_gegenbauer": GaussGegenbauer[float64], "gauss_gen_laguerre": GaussGenLaguerre[float64],
		"gauss_hermite": GaussHermite[float64], "gauss_hermite_e": GaussHermiteE[float64],
		"gauss_jacobi": GaussJacobi[float64], "gauss_laguerre": GaussLaguerre[float64],
		"gauss_legendre": GaussLegendre[float64], "gauss_lobatto_legendre": GaussLobattoLegendre[float64],
		"gauss_radau_legendre": GaussRadauLegendre[float64], "gegenbauer_c": GegenbauerC[float64],
		"gegenbauer_c_all": GegenbauerCAll[float64], "gegenbauer_c_with_derivative": GegenbauerCWithDerivative[float64],
		"gauss_from_recurrence": GaussFromRecurrence[float64], "hermite_h": HermiteH[float64],
		"hermite_h_all": HermiteHAll[float64], "hermite_h_with_derivative": HermiteHWithDerivative[float64],
		"hermite_he": HermiteHe[float64], "hermite_he_all": HermiteHeAll[float64],
		"hermite_he_with_derivative": HermiteHeWithDerivative[float64], "jacobi_p": JacobiP[float64],
		"jacobi_p_all": JacobiPAll[float64], "jacobi_p_with_derivative": JacobiPWithDerivative[float64],
		"gen_laguerre_l": GenLaguerreL[float64], "gen_laguerre_l_all": GenLaguerreLAll[float64],
		"gen_laguerre_l_with_derivative": GenLaguerreLWithDerivative[float64], "laguerre_l": LaguerreL[float64],
		"laguerre_l_all": LaguerreLAll[float64], "laguerre_l_with_derivative": LaguerreLWithDerivative[float64],
		"recurrence_coefficients": RecurrenceCoefficients[float64], "recurrence_table": RecurrenceTable[float64],
		"chebyshev_series": ChebyshevSeries[float64], "legendre_series": LegendreSeries[float64],
	}
}
