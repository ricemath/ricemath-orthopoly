package orthopoly

import (
	"errors"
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
	n                       int
	a, b, x                 float64
	o, d, mag, dmag, k, xrf float64
	hasXRef                 bool
	parity, errName         string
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
		_, hasXRef, _ := fixture.Float(r[table.Col("x_ref")])
		row := evalRow{
			n: n, a: get("a"), b: get("b"), x: get("x"), o: get("o"), d: get("d"),
			mag: get("mag"), dmag: get("dmag"), k: get("k"), xrf: get("x_ref"), hasXRef: hasXRef,
			parity: r[table.Col("parity")],
		}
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
	if e := new(InvalidInputError); errors.As(err, &e) {
		return e.Name
	}
	if e := new(OrderTooLargeError); errors.As(err, &e) {
		return e.Name
	}
	if e := new(LengthMismatchError); errors.As(err, &e) {
		return e.Name
	}
	if e := new(EmptySliceError); errors.As(err, &e) {
		return e.Name
	}
	return ""
}

func expectError(at string, err error, name string, failures *[]string) {
	if err == nil || errorName(err) != name {
		*failures = append(*failures, fmt.Sprintf("%s: expected an error that names %s, got %v", at, name, err))
	}
}

func checkValue(at string, y, want, scale, k, eps float64, failures *[]string) {
	if math.IsInf(want, 0) {
		if y != want {
			*failures = append(*failures, fmt.Sprintf("%s: O: expected %v, got %v", at, want, y))
		}
		return
	}
	if bound := k * eps * scale; !(math.Abs(y-want) <= bound) {
		*failures = append(*failures, fmt.Sprintf("%s: O: %v vs oracle %v (bound %v)", at, y, want, bound))
	}
}

// commonChecks runs routes O and X; parity is the value at -x (nil: no route P).
func commonChecks[T Float](row evalRow, y float64, at string, parity *T, failures *[]string) {
	eps := float64(epsilon[T]())
	checkValue(at, y, row.o, row.mag, row.k, eps, failures)
	if row.hasXRef {
		bound := row.k*eps*row.mag + math.Abs(row.xrf-row.o)
		if !(math.Abs(y-row.xrf) <= bound) {
			*failures = append(*failures, fmt.Sprintf("%s: X: %v vs scipy %v (bound %v)", at, y, row.xrf, bound))
		}
	}
	if parity != nil && !math.IsInf(row.o, 0) {
		sign := 1.0
		if row.n%2 == 1 {
			sign = -1
		}
		if v := float64(*parity); !(math.Abs(v-sign*row.o) <= 2*row.k*eps*row.mag) {
			*failures = append(*failures, fmt.Sprintf("%s: P: value at -x is %v, want %v", at, v, sign*row.o))
		}
	}
}

func parityArgs(row evalRow) (a, b, x float64, ok bool) {
	switch row.parity {
	case "sym":
		return row.a, row.b, -row.x, true
	case "swap":
		return row.b, row.a, -row.x, true
	}
	return 0, 0, 0, false
}

func finish(t *testing.T, function string, failures []string) {
	t.Helper()
	if len(failures) > 0 {
		t.Errorf("%s: %d failed rows:\n%s", function, len(failures), strings.Join(failures, "\n"))
	}
}

// replayEval replays the value form and returns the number of rows with a value.
func replayEval[T Float](t *testing.T, function string, f func(n int, a, b, x T) (T, error)) int {
	t.Helper()
	var failures []string
	count := 0
	for _, row := range readEval[T](t, function) {
		at := fmt.Sprintf("%s n=%d a=%v b=%v x=%v", function, row.n, row.a, row.b, row.x)
		y, err := f(row.n, T(row.a), T(row.b), T(row.x))
		if row.errName != "" {
			expectError(at, err, row.errName, &failures)
			continue
		}
		count++
		if err != nil {
			failures = append(failures, at+": error "+err.Error())
			continue
		}
		var pv *T
		if a, b, x, ok := parityArgs(row); ok {
			v, perr := f(row.n, T(a), T(b), T(x))
			if perr != nil {
				failures = append(failures, at+": P: parity call gives "+perr.Error())
			}
			pv = &v
		}
		commonChecks(row, float64(y), at, pv, &failures)
	}
	finish(t, function, failures)
	return count
}

// replayEvalWithDerivative replays the derivative form and returns the number of rows with a value.
func replayEvalWithDerivative[T Float](t *testing.T, function string, f func(n int, a, b, x T) (T, T, error)) int {
	t.Helper()
	var failures []string
	count := 0
	for _, row := range readEval[T](t, function) {
		at := fmt.Sprintf("%s (derivative form) n=%d a=%v b=%v x=%v", function, row.n, row.a, row.b, row.x)
		y, dy, err := f(row.n, T(row.a), T(row.b), T(row.x))
		if row.errName != "" {
			expectError(at, err, row.errName, &failures)
			continue
		}
		count++
		if err != nil {
			failures = append(failures, at+": error "+err.Error())
			continue
		}
		var pv *T
		if a, b, x, ok := parityArgs(row); ok {
			v, _, _ := f(row.n, T(a), T(b), T(x))
			pv = &v
		}
		commonChecks(row, float64(y), at, pv, &failures)
		if row.n == 0 && dy != 0 {
			failures = append(failures, fmt.Sprintf("%s: P: p_0' = %v, not 0", at, dy))
		}
		checkValue(at+" derivative", float64(dy), row.d, row.dmag, row.k, float64(epsilon[T]()), &failures)
	}
	finish(t, function, failures)
	return count
}

// replayEvalAll replays the fill form: for each (a, b, x) it fills out with the largest order of
// the rows there, checks out[n] against each row, and checks the error rows and the slice errors.
func replayEvalAll[T Float](t *testing.T, function string, f func(a, b, x T, out []T) error) int {
	t.Helper()
	rows := readEval[T](t, function)
	var failures []string
	type key struct{ a, b, x float64 }
	nmax := map[key]int{}
	var order []key
	for _, row := range rows {
		if row.errName != "" {
			continue
		}
		kk := key{row.a, row.b, row.x}
		if m, seen := nmax[kk]; !seen {
			order = append(order, kk)
			nmax[kk] = row.n
		} else if row.n > m {
			nmax[kk] = row.n
		}
	}
	count := 0
	for _, kk := range order {
		at := fmt.Sprintf("%s (fill form) a=%v b=%v x=%v", function, kk.a, kk.b, kk.x)
		out := make([]T, nmax[kk]+1)
		for i := range out {
			out[i] = T(math.NaN())
		}
		if err := f(T(kk.a), T(kk.b), T(kk.x), out); err != nil {
			failures = append(failures, at+": error "+err.Error())
			continue
		}
		for _, row := range rows {
			if row.errName == "" && (key{row.a, row.b, row.x}) == kk {
				count++
				commonChecks[T](row, float64(out[row.n]), fmt.Sprintf("%s n=%d", at, row.n), nil, &failures)
			}
		}
	}
	good := rows[0]
	for _, row := range rows {
		if row.errName == "" {
			good = row
			break
		}
	}
	at := function + " (fill form)"
	expectError(at, f(T(good.a), T(good.b), 0.5, nil), "out", &failures)
	expectError(at, f(T(good.a), T(good.b), 0.5, make([]T, MaxOrder+2)), "out", &failures)
	for _, row := range rows {
		if row.errName == "" || row.errName == "n" {
			continue
		}
		out := make([]T, 4)
		err := f(T(row.a), T(row.b), T(row.x), out)
		expectError(fmt.Sprintf("%s a=%v b=%v x=%v", at, row.a, row.b, row.x), err, row.errName, &failures)
	}
	finish(t, function, failures)
	return count
}
