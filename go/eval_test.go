package orthopoly

import (
	"fmt"
	"math"
	"reflect"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-orthopoly-rust/go/internal/fixture"
)

// evalRow is one data row of eval.tsv or eval_f32.tsv. Replay rules (as in tests/common/eval.rs):
// route O |y - o| <= k eps mag (derivative: dmag; an infinite o needs that infinity), route X
// |y - x_ref| <= k eps mag + |x_ref - o|, route P parity within 2 k eps mag and p_0' = 0, error
// rows need an error that names the input of the error column. A missing parameter is 0.
type evalRow struct {
	n               int
	v               map[string]float64
	hasR            bool
	parity, errName string
}

func readEval[T Float](t *testing.T, function string) []evalRow {
	t.Helper()
	file := "../tests/fixtures/eval.tsv"
	if is32[T]() {
		file = "../tests/fixtures/eval_f32.tsv"
	}
	table, err := fixture.Read(file)
	if err != nil {
		t.Fatal(err)
	}
	var rows []evalRow
	for _, r := range table.Rows {
		if r[table.Col("function")] != function {
			continue
		}
		row := evalRow{v: map[string]float64{}, parity: r[table.Col("parity")], errName: r[table.Col("error")]}
		row.n, _ = strconv.Atoi(r[table.Col("n")])
		for _, name := range []string{"a", "b", "x", "o", "d", "mag", "dmag", "k", "x_ref"} {
			var perr error
			if row.v[name], _, perr = fixture.Float(r[table.Col(name)]); perr != nil {
				t.Fatal(perr)
			}
		}
		_, row.hasR, _ = fixture.Float(r[table.Col("x_ref")])
		if row.errName == "-" {
			row.errName = ""
		}
		rows = append(rows, row)
	}
	if len(rows) == 0 {
		t.Fatalf("no rows for %s", function)
	}
	return rows
}

// errorName is the Name field of an error value, or "".
func errorName(err error) string {
	if f := reflect.Indirect(reflect.ValueOf(err)).FieldByName("Name"); f.IsValid() {
		return f.String()
	}
	return ""
}

// within appends a failure unless |y - want| <= bound (or y is the wanted infinity).
func within(fails *[]string, at, route string, y, want, bound float64) {
	if y != want && !(math.Abs(y-want) <= bound && !math.IsInf(want, 0)) {
		*fails = append(*fails, fmt.Sprintf("%s: %s: %v vs %v (bound %v)", at, route, y, want, bound))
	}
}

func expectError(fails *[]string, at string, err error, name string) {
	if err == nil || errorName(err) != name {
		*fails = append(*fails, fmt.Sprintf("%s: expected an error naming %s, got %v", at, name, err))
	}
}

// commonChecks runs routes O, X and P; parity is the value at -x (nil: no route P).
func commonChecks[T Float](row evalRow, y float64, at string, parity *T, fails *[]string) {
	v, bound := row.v, row.v["k"]*float64(epsilon[T]())*row.v["mag"]
	within(fails, at, "O", y, v["o"], bound)
	if row.hasR {
		within(fails, at, "X", y, v["x_ref"], bound+math.Abs(v["x_ref"]-v["o"]))
	}
	if parity != nil && !math.IsInf(v["o"], 0) {
		within(fails, at, "P", float64(*parity), v["o"]*float64(1-2*(row.n%2)), 2*bound)
	}
}

func report(t *testing.T, function string, fails []string) {
	t.Helper()
	if len(fails) > 0 {
		t.Errorf("%s: %d failed rows:\n%s", function, len(fails), strings.Join(fails, "\n"))
	}
}

// replayCore replays the rows of one function; deriv also checks the derivative.
func replayCore[T Float](t *testing.T, function string, deriv bool, f func(n int, a, b, x T) (T, T, error)) int {
	t.Helper()
	var fails []string
	count := 0
	for _, row := range readEval[T](t, function) {
		v := row.v
		at := fmt.Sprintf("%s n=%d a=%v b=%v x=%v", function, row.n, v["a"], v["b"], v["x"])
		y, dy, err := f(row.n, T(v["a"]), T(v["b"]), T(v["x"]))
		if row.errName != "" {
			expectError(&fails, at, err, row.errName)
			continue
		}
		count++
		if err != nil {
			fails = append(fails, at+": error "+err.Error())
			continue
		}
		var pv *T
		if row.parity == "sym" || row.parity == "swap" {
			a, b := T(v["a"]), T(v["b"])
			if row.parity == "swap" {
				a, b = b, a
			}
			p, _, _ := f(row.n, a, b, T(-v["x"]))
			pv = &p
		}
		commonChecks(row, float64(y), at, pv, &fails)
		if deriv {
			within(&fails, at, "D", float64(dy), v["d"], v["k"]*float64(epsilon[T]())*v["dmag"])
		}
		if deriv && row.n == 0 && dy != 0 {
			fails = append(fails, at+": P: p_0' is not 0")
		}
	}
	report(t, function, fails)
	return count
}

func replayEval[T Float](t *testing.T, function string, f func(n int, a, b, x T) (T, error)) int {
	t.Helper()
	return replayCore(t, function, false, func(n int, a, b, x T) (T, T, error) { y, err := f(n, a, b, x); return y, 0, err })
}

func replayEvalWithDerivative[T Float](t *testing.T, function string, f func(n int, a, b, x T) (T, T, error)) int {
	t.Helper()
	return replayCore(t, function, true, f)
}

// replayEvalAll fills out up to the largest order of the rows of each (a, b, x), checks out[n]
// against each row, then checks the slice and input errors.
func replayEvalAll[T Float](t *testing.T, function string, f func(a, b, x T, out []T) error) int {
	t.Helper()
	rows := readEval[T](t, function)
	var fails []string
	nmax := map[[3]float64]int{}
	key := func(r evalRow) [3]float64 { return [3]float64{r.v["a"], r.v["b"], r.v["x"]} }
	for _, row := range rows {
		if row.errName == "" {
			nmax[key(row)] = max(nmax[key(row)], row.n)
		}
	}
	count := 0
	for kk, m := range nmax {
		at, out := fmt.Sprintf("%s (fill) a,b,x=%v", function, kk), make([]T, m+1)
		if err := f(T(kk[0]), T(kk[1]), T(kk[2]), out); err != nil {
			fails = append(fails, at+": error "+err.Error())
			continue
		}
		for _, row := range rows {
			if row.errName == "" && key(row) == kk {
				count++
				commonChecks[T](row, float64(out[row.n]), fmt.Sprintf("%s n=%d", at, row.n), nil, &fails)
			}
		}
	}
	expectError(&fails, function, f(0, 0, 0.5, nil), "out")
	expectError(&fails, function, f(0, 0, 0.5, make([]T, MaxOrder+2)), "out")
	for _, row := range rows {
		if row.errName != "" && row.errName != "n" {
			expectError(&fails, function, f(T(row.v["a"]), T(row.v["b"]), T(row.v["x"]), make([]T, 4)), row.errName)
		}
	}
	report(t, function, fails)
	return count
}
