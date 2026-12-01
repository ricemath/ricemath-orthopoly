package orthopoly

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"testing"

	"github.com/ricemath/ricemath-orthopoly-rust/go/internal/fixture"
)

func recurrenceReplay[T Float](t *testing.T) {
	file := "../tests/fixtures/recurrence.tsv"
	if is32[T]() {
		file = "../tests/fixtures/recurrence_f32.tsv"
	}
	table, e := fixture.Read(file)
	equal(t, e, error(nil))
	equal(t, len(table.Rows), 1533)
	checked := 0
	var fails []string
	for i, r := range table.Rows {
		get := func(s string) string { return r[table.Col(s)] }
		ref := func(s string) float64 { return recurrenceNumber(t, get(s)) }
		num := func(s string) T { return T(ref(s)) }
		kinds := map[string]FamilyKind{"legendre": KindLegendre, "chebyshev_t": KindChebyshevT, "chebyshev_u": KindChebyshevU, "hermite_h": KindHermiteH, "hermite_he": KindHermiteHe, "laguerre": KindLaguerre, "gegenbauer": KindGegenbauer, "jacobi": KindJacobi}
		kind, ok := kinds[get("family")]
		equal(t, ok, true)
		f := Family[T]{Kind: kind, Alpha: num("a"), Beta: num("b"), Lambda: num("a")}
		k, err := strconv.Atoi(get("k"))
		equal(t, err, error(nil))
		a, b, err := RecurrenceCoefficients(f, k)
		if get("error") != "-" {
			if err == nil || errorName(err) != get("error") {
				t.Fatalf("row %d: %v", i, err)
			}
			if get("error") != "k" {
				al, be := []T{7, 7, 7}, []T{9, 9, 9}
				equal(t, errorName(RecurrenceTable(f, al, be)), get("error"))
				equal(t, al, []T{7, 7, 7})
				equal(t, be, []T{9, 9, 9})
			}
			continue
		}
		equal(t, err, error(nil))
		check := recurrenceCheck[T](t, file, i, ref, f.IsSymmetric(), &fails)
		check(a, b, "coefficient")
		if k <= 64 {
			al, be := make([]T, 65), make([]T, 65)
			equal(t, RecurrenceTable(f, al, be), error(nil))
			check(al[k], be[k], "table")
			checked++
		}
	}
	equal(t, checked, 1430)
	equal(t, fails, []string(nil))
}

func TestRecurrenceReplays(t *testing.T) { recurrenceReplay[float64](t); recurrenceReplay[float32](t) }

func recurrenceValidation[T Float](t *testing.T) {
	invalid := Laguerre(T(-1))
	_, _, e := RecurrenceCoefficients(invalid, MaxOrder+1)
	equal(t, errors.Is(e, ErrOrderTooLarge) && errorName(e) == "k", true)
	_, _, e = RecurrenceCoefficients(invalid, -1)
	equal(t, errors.Is(e, ErrInvalidInput) && errorName(e) == "k", true)
	e = RecurrenceTable(invalid, nil, []T{0})
	equal(t, errors.Is(e, ErrEmptySlice) && errorName(e) == "alpha", true)
	a, b := []T{7, 7, 7}, []T{9, 9, 9}
	e = RecurrenceTable(invalid, a, b[:2])
	equal(t, errors.Is(e, ErrLengthMismatch) && errorName(e) == "beta", true)
	equal(t, a, []T{7, 7, 7})
	equal(t, b, []T{9, 9, 9})
	e = RecurrenceTable(invalid, a, b)
	equal(t, errors.Is(e, ErrInvalidInput) && errorName(e) == "alpha", true)
	equal(t, a, []T{7, 7, 7})
	equal(t, b, []T{9, 9, 9})
	large := make([]T, MaxOrder+2)
	large[0] = 7
	large[len(large)-1] = 9
	e = RecurrenceTable(invalid, large, b)
	equal(t, errors.Is(e, ErrOrderTooLarge) && errorName(e) == "alpha", true)
	equal(t, large[0]+large[len(large)-1], T(16))
	for _, f := range []Family[T]{Jacobi(T(math.NaN()), T(-1)), Gegenbauer(T(0))} {
		e = RecurrenceTable(f, a, b)
		equal(t, errors.Is(e, ErrInvalidInput), true)
		equal(t, a, []T{7, 7, 7})
		equal(t, b, []T{9, 9, 9})
	}
}

func TestRecurrenceValidationPreservesOutput(t *testing.T) {
	recurrenceValidation[float64](t)
	recurrenceValidation[float32](t)
}

func recurrenceCheck[T Float](t *testing.T, file string, i int, ref func(string) float64, symmetric bool, fails *[]string) func(T, T, string) {
	return func(a, b T, route string) {
		at := fmt.Sprintf("%s row %d %s", file, i, route)
		tol := ref("k_tol") * float64(epsilon[T]())
		within(fails, at, "O alpha", float64(a), ref("alpha"), tol*ref("scale"))
		within(fails, at, "O beta", float64(b), ref("beta"), tol*ref("beta"))
		if b <= 0 || math.IsNaN(float64(b)) || symmetric && a != 0 {
			t.Fatalf("%s: alpha=%v beta=%v", at, a, b)
		}
	}
}

func recurrenceNumber(t *testing.T, field string) float64 {
	v, _, err := fixture.Float(field)
	equal(t, err, error(nil))
	return v
}
