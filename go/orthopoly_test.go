package orthopoly

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-orthopoly-rust/go/internal/fixture"
)

func TestModule(t *testing.T) {
	data, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(data), "\nversion = \""+Version+"\"\n") {
		t.Fatal("version differs from Rust")
	}
	data, err = os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(data) != "module github.com/ricemath/ricemath-orthopoly-rust/go\n\ngo 1.24\n" {
		t.Fatal("unexpected module definition")
	}
	if _, err = os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum: %v", err)
	}
}

func TestErrors(t *testing.T) {
	sentinels := []error{ErrInvalidInput, ErrOrderTooLarge, ErrLengthMismatch, ErrEmptySlice, ErrNoConvergence}
	cases := []struct {
		err    error
		text   string
		target any
	}{
		{&InvalidInputError{"x", "must be finite"}, "invalid input x: must be finite", new(*InvalidInputError)},
		{&OrderTooLargeError{"n", 2000000, 1048576}, "n = 2000000 is above the limit 1048576", new(*OrderTooLargeError)},
		{&LengthMismatchError{"weights", 4, 3}, "slice weights has length 3, it must have length 4", new(*LengthMismatchError)},
		{&EmptySliceError{"out"}, "slice out is empty", new(*EmptySliceError)},
		{&NoConvergenceError{"iteration"}, "no convergence: iteration", new(*NoConvergenceError)},
	}
	for i, tc := range cases {
		if tc.err.Error() != tc.text {
			t.Fatal(tc.err)
		}
		wrapped := fmt.Errorf("wrapped: %w", tc.err)
		for j, sentinel := range sentinels {
			if errors.Is(wrapped, sentinel) != (i == j) {
				t.Fatalf("sentinel %d for %v", j, tc.err)
			}
		}
		if !errors.As(wrapped, tc.target) || !reflect.DeepEqual(reflect.ValueOf(tc.target).Elem().Interface(), tc.err) {
			t.Fatalf("As lost fields: %v", wrapped)
		}
	}
}

func TestChecks(t *testing.T) {
	cases := []struct{ err, want error }{
		{checkNonNegative("n", 0), nil},
		{checkNonNegative("n", -1), &InvalidInputError{"n", "must be non-negative"}},
		{checkOrder("n", MaxOrder), nil},
		{checkOrder("n", -1), &InvalidInputError{"n", "must be non-negative"}},
		{checkOrder("n", MaxOrder+1), &OrderTooLargeError{"n", MaxOrder + 1, MaxOrder}},
		{checkFinite("x", float32(0.5)), nil},
		{checkFinite("x", math.NaN()), &InvalidInputError{"x", "must be finite"}},
		{checkFinite("x", math.Inf(-1)), &InvalidInputError{"x", "must be finite"}},
		{checkAbove("alpha", -0.5, -1, "domain"), nil},
		{checkAbove("alpha", -1.0, -1, "domain"), &InvalidInputError{"alpha", "domain"}},
		{checkAbove("alpha", float32(math.Inf(1)), -1, "domain"), &InvalidInputError{"alpha", "domain"}},
		{checkAbove("alpha", math.NaN(), -1, "domain"), &InvalidInputError{"alpha", "domain"}},
		{checkSlice("out", 0, 1), &EmptySliceError{"out"}},
		{checkSlice("out", MaxOrder+1, 1), nil},
		{checkSlice("out", 1, 2), nil},
		{checkSlice("nodes", MaxOrder+1, 0), &OrderTooLargeError{"nodes", MaxOrder + 1, MaxOrder}},
		{checkLen("weights", 3, 3), nil},
		{checkLen("weights", 3, 4), &LengthMismatchError{"weights", 4, 3}},
	}
	for _, tc := range cases {
		if !reflect.DeepEqual(tc.err, tc.want) {
			t.Fatalf("got %v, want %v", tc.err, tc.want)
		}
	}
}

func TestFixtureCounts(t *testing.T) {
	for i, name := range []string{"eval", "gauss", "moments", "recurrence", "series", "discrete"} {
		for j, suffix := range []string{"", "_f32"} {
			table, err := fixture.Read("../tests/fixtures/" + name + suffix + ".tsv")
			if err != nil {
				t.Fatal(err)
			}
			if len(table.Rows) != [2][6]int{{4012, 3321, 1115, 1533, 280, 2600}, {3976, 1517, 895, 1533, 280, 2600}}[j][i] {
				t.Fatalf("%s%s: %d rows", name, suffix, len(table.Rows))
			}
			if table.Col(table.Columns[0]) != 0 || table.Col("absent") != -1 {
				t.Fatal("column lookup")
			}
		}
	}
}

func TestFixtureParsing(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	for _, tc := range []struct {
		data string
		bad  bool
	}{{"# header\na\tb\n1\t2\n", false}, {"a\tb\n1\n", true}, {"# no columns\n", true}} {
		if err := os.WriteFile(path, []byte(tc.data), 0o600); err != nil {
			t.Fatal(err)
		}
		table, err := fixture.Read(path)
		if (err != nil) != tc.bad {
			t.Fatalf("Read: %v", err)
		}
		if !tc.bad && !reflect.DeepEqual(table.Rows, [][]string{{"1", "2"}}) {
			t.Fatal(table.Rows)
		}
	}
	if _, err := fixture.Read(filepath.Join(t.TempDir(), "absent")); err == nil {
		t.Fatal("missing file accepted")
	}
	for _, tc := range []struct {
		field   string
		value   float64
		ok, bad bool
	}{{"-", 0, false, false}, {"inf", math.Inf(1), true, false}, {"-inf", math.Inf(-1), true, false}, {"1.25", 1.25, true, false}, {"bad", 0, false, true}} {
		v, ok, err := fixture.Float(tc.field)
		if (err != nil) != tc.bad || ok != tc.ok || v != tc.value {
			t.Fatalf("Float(%q): %v %v %v", tc.field, v, ok, err)
		}
	}
	if v, err := fixture.Floats("1,2,inf"); err != nil || !reflect.DeepEqual(v, []float64{1, 2, math.Inf(1)}) {
		t.Fatalf("Floats: %v %v", v, err)
	}
	for _, field := range []string{"bad", "1,-", ""} {
		if _, err := fixture.Floats(field); err == nil {
			t.Fatalf("Floats accepted %q", field)
		}
	}
}
