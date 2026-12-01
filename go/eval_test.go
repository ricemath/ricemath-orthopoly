package orthopoly

import (
	"fmt"
	"math"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-orthopoly-rust/go/internal/fixture"
)

// evalRow is one data row of eval.tsv or eval_f32.tsv. Replay rules (as in tests/common/eval.rs):
// route O |y - o| <= k eps mag (and the derivative with dmag; an infinite o needs that infinity),
// route X |y - x_ref| <= k eps mag + |x_ref - o|, route P parity within 2 k eps mag and p_0' = 0,
// error rows need an error that names the input of the error column. A missing parameter is 0.
type evalRow struct {
	n                              int
	a, b, x, o, d, mag, dmag, k, r float64
	hasR                           bool
	parity, errName                string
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
		get := func(name string) float64 {
			v, _, perr := fixture.Float(r[table.Col(name)])
			if perr != nil {
				t.Fatal(perr)
			}
			return v
		}
		n, perr := strconv.Atoi(r[table.Col("n")])
		if perr != nil {
			t.Fatal(perr)
		}
		_, hasR, _ := fixture.Float(r[table.Col("x_ref")])
		row := evalRow{n: n, a: get("a"), b: get("b"), x: get("x"), o: get("o"), d: get("d"), mag: get("mag"),
			dmag: get("dmag"), k: get("k"), r: get("x_ref"), hasR: hasR, parity: r[table.Col("parity")]}
		if name := r[table.Col("error")]; name != "-" {
			row.errName = name
		}
		rows = append(rows, row)
	}
	if len(rows) == 0 {
		t.Fatalf("no rows for %s", function)
	}
	return rows
}

func errorName(err error) string {
	switch e := err.(type) {
	case *InvalidInputError:
		return e.Name
	case *OrderTooLargeError:
		return e.Name
	case *LengthMismatchError:
		return e.Name
	case *EmptySliceError:
		return e.Name
	}
	return ""
}

func expectError(at string, err error, name string, fails *[]string) {
	if err == nil || errorName(err) != name {
		*fails = append(*fails, fmt.Sprintf("%s: expected an error naming %s, got %v", at, name, err))
	}
}

func bad(fails *[]string, at, route string, y, want, bound float64) {
	*fails = append(*fails, fmt.Sprintf("%s: %s: %v vs %v (bound %v)", at, route, y, want, bound))
}

func checkValue(at string, y, want, scale, k, eps float64, fails *[]string) {
	if math.IsInf(want, 0) {
		if y != want {
			bad(fails, at, "O", y, want, 0)
		}
	} else if bound := k * eps * scale; !(math.Abs(y-want) <= bound) {
		bad(fails, at, "O", y, want, bound)
	}
}

// commonChecks runs routes O, X and P; parity is the value at -x (nil: no route P).
func commonChecks[T Float](row evalRow, y float64, at string, parity *T, fails *[]string) {
	eps := float64(epsilon[T]())
	checkValue(at, y, row.o, row.mag, row.k, eps, fails)
	if bound := row.k*eps*row.mag + math.Abs(row.r-row.o); row.hasR && !(math.Abs(y-row.r) <= bound) {
		bad(fails, at, "X", y, row.r, bound)
	}
	if parity != nil && !math.IsInf(row.o, 0) {
		want := row.o * float64(1-2*(row.n%2))
		if bound := 2 * row.k * eps * row.mag; !(math.Abs(float64(*parity)-want) <= bound) {
			bad(fails, at, "P", float64(*parity), want, bound)
		}
	}
}

// replayCore replays the rows of one function; deriv also checks the derivative.
func replayCore[T Float](t *testing.T, function string, deriv bool, f func(n int, a, b, x T) (T, T, error)) int {
	t.Helper()
	var fails []string
	count := 0
	for _, row := range readEval[T](t, function) {
		at := fmt.Sprintf("%s n=%d a=%v b=%v x=%v", function, row.n, row.a, row.b, row.x)
		y, dy, err := f(row.n, T(row.a), T(row.b), T(row.x))
		if row.errName != "" {
			expectError(at, err, row.errName, &fails)
			continue
		}
		count++
		if err != nil {
			fails = append(fails, at+": error "+err.Error())
			continue
		}
		var pv *T
		switch row.parity {
		case "sym":
			v, _, _ := f(row.n, T(row.a), T(row.b), T(-row.x))
			pv = &v
		case "swap":
			v, _, _ := f(row.n, T(row.b), T(row.a), T(-row.x))
			pv = &v
		}
		commonChecks(row, float64(y), at, pv, &fails)
		if deriv && row.n == 0 && dy != 0 {
			fails = append(fails, at+": P: p_0' is not 0")
		}
		if deriv {
			checkValue(at+" derivative", float64(dy), row.d, row.dmag, row.k, float64(epsilon[T]()), &fails)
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

// replayEvalAll replays the fill form: for each (a, b, x) it fills out up to the largest order of
// the rows there and checks out[n] against each row; then it checks the slice and input errors.
func replayEvalAll[T Float](t *testing.T, function string, f func(a, b, x T, out []T) error) int {
	t.Helper()
	rows := readEval[T](t, function)
	var fails []string
	type key struct{ a, b, x float64 }
	nmax := map[key]int{}
	for _, row := range rows {
		if kk := (key{row.a, row.b, row.x}); row.errName == "" {
			nmax[kk] = max(nmax[kk], row.n)
		}
	}
	count := 0
	for kk, m := range nmax {
		at := fmt.Sprintf("%s (fill) a=%v b=%v x=%v", function, kk.a, kk.b, kk.x)
		out := make([]T, m+1)
		if err := f(T(kk.a), T(kk.b), T(kk.x), out); err != nil {
			fails = append(fails, at+": error "+err.Error())
			continue
		}
		for _, row := range rows {
			if row.errName == "" && (key{row.a, row.b, row.x}) == kk {
				count++
				commonChecks[T](row, float64(out[row.n]), fmt.Sprintf("%s n=%d", at, row.n), nil, &fails)
			}
		}
	}
	expectError(function, f(0, 0, 0.5, nil), "out", &fails)
	expectError(function, f(0, 0, 0.5, make([]T, MaxOrder+2)), "out", &fails)
	for _, row := range rows {
		if row.errName != "" && row.errName != "n" {
			expectError(function, f(T(row.a), T(row.b), T(row.x), make([]T, 4)), row.errName, &fails)
		}
	}
	if len(fails) > 0 {
		t.Errorf("%s: %d failed rows:\n%s", function, len(fails), strings.Join(fails, "\n"))
	}
	return count
}
