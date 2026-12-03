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

// evalRow is one data row of eval.tsv or eval_f32.tsv; v holds the numeric columns (x_ref is NaN
// when missing). Rules of tests/common/eval.rs: route O |y - o| <= k eps mag (derivative: dmag; an
// infinite o needs that infinity), route X |y - x_ref| <= k eps mag + |x_ref - o|, route P parity
// within 2 k eps mag and p_0' = 0, error rows need an error that names the input of the error column.
type evalRow struct {
	n               int
	v               map[string]float64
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
		var nerr error
		row.n, nerr = strconv.Atoi(r[table.Col("n")])
		if nerr != nil {
			t.Fatal(nerr)
		}
		for _, name := range []string{"a", "b", "x", "o", "d", "mag", "dmag", "k", "x_ref"} {
			v, ok, perr := fixture.Float(r[table.Col(name)])
			if perr != nil {
				t.Fatal(perr)
			}
			if !ok && name == "x_ref" {
				v = math.NaN()
			}
			row.v[name] = v
		}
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
	if f := reflect.Indirect(reflect.ValueOf(err)).FieldByName("Name"); err != nil && f.IsValid() {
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
			if err == nil || errorName(err) != row.errName {
				fails = append(fails, fmt.Sprintf("%s: expected an error naming %s, got %v", at, row.errName, err))
			}
			continue
		}
		count++
		if err != nil {
			fails = append(fails, at+": error "+err.Error())
			continue
		}
		bound := v["k"] * float64(epsilon[T]()) * v["mag"]
		within(&fails, at, "O", float64(y), v["o"], bound)
		if !math.IsNaN(v["x_ref"]) {
			within(&fails, at, "X", float64(y), v["x_ref"], bound+math.Abs(v["x_ref"]-v["o"]))
		}
		if a, b := v["a"], v["b"]; row.parity != "-" && !math.IsInf(v["o"], 0) {
			if row.parity == "swap" {
				a, b = b, a
			}
			p, _, err := f(row.n, T(a), T(b), T(-v["x"]))
			if err != nil {
				fails = append(fails, at+": P: error "+err.Error())
				continue
			}
			within(&fails, at, "P", float64(p), v["o"]*float64(1-2*(row.n%2)), 2*bound)
		}
		if deriv {
			within(&fails, at, "D", float64(dy), v["d"], v["k"]*float64(epsilon[T]())*v["dmag"])
		}
		if deriv && row.n == 0 && dy != 0 {
			fails = append(fails, at+": P: p_0' is not 0")
		}
	}
	if len(fails) > 0 {
		t.Errorf("%s: %d failed rows:\n%s", function, len(fails), strings.Join(fails, "\n"))
	}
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

// replayEvalAll replays the fill form (out of length n+1, value out[n]), then checks slice errors.
func replayEvalAll[T Float](t *testing.T, function string, f func(a, b, x T, out []T) error) int {
	t.Helper()
	for _, out := range [][]T{nil, make([]T, MaxOrder+2)} {
		if err := f(0, 0, 0.5, out); err == nil || errorName(err) != "out" {
			t.Errorf("%s: slice of length %d: got %v", function, len(out), err)
		}
	}
	return replayCore(t, function, false, func(n int, a, b, x T) (T, T, error) {
		if err := checkOrder("n", n); err != nil {
			return 0, 0, err
		}
		out := make([]T, n+1)
		err := f(a, b, x, out)
		return out[n], 0, err
	})
}
