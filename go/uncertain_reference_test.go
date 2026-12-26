package orthopoly

import (
	"bytes"
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

const refFile = "testdata/uncertain_reference.tsv"

// TestUncertainReferenceCopyIsIdentical keeps the standalone copy equal to the repository table.
func TestUncertainReferenceCopyIsIdentical(t *testing.T) {
	orig, err := os.ReadFile("../tests/data/uncertain_reference.tsv")
	if err != nil {
		t.Skip("standalone module: no repository table")
	}
	cp, err := os.ReadFile(refFile)
	if err != nil {
		t.Fatal(err)
	}
	if !bytes.Equal(orig, cp) {
		t.Fatal("go/testdata/uncertain_reference.tsv differs from tests/data/uncertain_reference.tsv")
	}
}

func refClose(got, want float64) bool {
	return math.Abs(got-want) <= 1e-9*math.Max(math.Abs(want), 1)
}

func parseFloats(t *testing.T, s string) []float64 {
	parts := strings.Split(s, ",")
	out := make([]float64, 0, len(parts))
	for _, f := range parts {
		v, err := strconv.ParseFloat(f, 64)
		if err != nil {
			t.Fatal(err)
		}
		out = append(out, v)
	}
	return out
}

type refCall func(n int, v, s []float64, corr [][]float64) (PropagatedPair, error)

type refSingle func(n int, v, s []float64, corr [][]float64) (Propagated, error)

// plainPair returns the plain value and derivative for the row.
func plainPair(name string, n int, v []float64) (value, deriv float64, err error) {
	switch name {
	case "chebyshev_t":
		return ChebyshevTWithDerivative(n, v[0])
	case "chebyshev_u":
		return ChebyshevUWithDerivative(n, v[0])
	case "hermite_h":
		return HermiteHWithDerivative(n, v[0])
	case "hermite_he":
		return HermiteHeWithDerivative(n, v[0])
	case "laguerre_l":
		return LaguerreLWithDerivative(n, v[0])
	case "legendre_p":
		return LegendrePWithDerivative(n, v[0])
	case "gegenbauer_c":
		return GegenbauerCWithDerivative(n, v[0], v[1])
	case "gen_laguerre_l":
		return GenLaguerreLWithDerivative(n, v[0], v[1])
	}
	return JacobiPWithDerivative(n, v[0], v[1], v[2])
}

var refCalls = map[string]refCall{
	"chebyshev_t":    ChebyshevTWithDerivativePropagate,
	"chebyshev_u":    ChebyshevUWithDerivativePropagate,
	"hermite_h":      HermiteHWithDerivativePropagate,
	"hermite_he":     HermiteHeWithDerivativePropagate,
	"laguerre_l":     LaguerreLWithDerivativePropagate,
	"legendre_p":     LegendrePWithDerivativePropagate,
	"gegenbauer_c":   GegenbauerCWithDerivativePropagate,
	"gen_laguerre_l": GenLaguerreLWithDerivativePropagate,
	"jacobi_p":       JacobiPWithDerivativePropagate,
}

var refSingles = map[string]refSingle{
	"chebyshev_t":    ChebyshevTPropagate,
	"hermite_h":      HermiteHPropagate,
	"hermite_he":     HermiteHePropagate,
	"laguerre_l":     LaguerreLPropagate,
	"legendre_p":     LegendrePPropagate,
	"gegenbauer_c":   GegenbauerCPropagate,
	"gen_laguerre_l": GenLaguerreLPropagate,
	"jacobi_p":       JacobiPPropagate,
}

// checkSingle compares the single-output form with the paired form.
func checkSingle(t *testing.T, line string, f []string, n int, in, sd []float64, got Propagated) {
	s, ok := refSingles[f[0]]
	if f[1] != "value" || !ok {
		return
	}
	one, err := s(n, in, sd, nil)
	if err != nil {
		t.Fatalf("%s: single: %v", line, err)
	}
	for i := range one.Gradient {
		if one.Gradient[i] != got.Gradient[i] {
			t.Errorf("%s: single form partial %d", line, i)
		}
	}
}

// checkRow replays one reference row.
func checkRow(t *testing.T, line string) {
	f := strings.Split(line, "\t")
	n, err := strconv.Atoi(f[2])
	if err != nil {
		t.Fatal(err)
	}
	in, want := parseFloats(t, f[3]), parseFloats(t, f[4])
	sd := make([]float64, len(in))
	for i := range sd {
		sd[i] = 0.1
	}
	call, ok := refCalls[f[0]]
	if !ok {
		t.Fatalf("unknown function %s", f[0])
	}
	r, err := call(n, in, sd, nil)
	if err != nil {
		t.Fatalf("%s: %v", line, err)
	}
	pv, pd, err := plainPair(f[0], n, in)
	if err != nil {
		t.Fatalf("%s: plain: %v", line, err)
	}
	got, plain := r.Value, pv
	if f[1] == "deriv" {
		got, plain = r.Derivative, pd
	}
	if math.Float64bits(got.Output.Value) != math.Float64bits(plain) {
		t.Errorf("%s: value %v, plain %v", line, got.Output.Value, plain)
	}
	if len(got.Gradient) != len(want) {
		t.Fatalf("%s: gradient length %d", line, len(got.Gradient))
	}
	var sum float64
	for i, g := range got.Gradient {
		if !refClose(g, want[i]) {
			t.Errorf("%s: partial %d: got %v, want %v", line, i, g, want[i])
		}
		sum += (want[i] * 0.1) * (want[i] * 0.1)
	}
	if !refClose(got.Output.StdDev, math.Sqrt(sum)) {
		t.Errorf("%s: std_dev %v, want %v", line, got.Output.StdDev, math.Sqrt(sum))
	}
	checkSingle(t, line, f, n, in, sd, got)
}

func TestUncertainReferenceReplay(t *testing.T) {
	data, err := os.ReadFile(refFile)
	if err != nil {
		t.Fatal(err)
	}
	rows := 0
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" || strings.HasPrefix(line, "#") || strings.HasPrefix(line, "recurrence_") {
			continue
		}
		checkRow(t, line)
		rows++
	}
	if rows < 500 {
		t.Fatalf("rows = %d", rows)
	}
}

// Given each recurrence row of the reference, when the family parameters are measured, then the value
// bits equal the plain call and each gradient agrees (relative 1e-9).
func TestUncertainReferenceReplayRecurrence(t *testing.T) {
	data, err := os.ReadFile(refFile)
	if err != nil {
		t.Fatal(err)
	}
	kinds := map[string]FamilyKind{"laguerre": KindLaguerre, "gegenbauer": KindGegenbauer, "jacobi": KindJacobi}
	rows := 0
	for _, line := range strings.Split(string(data), "\n") {
		if !strings.HasPrefix(line, "recurrence_") {
			continue
		}
		f := strings.Split(line, "\t")
		k, kerr := strconv.Atoi(f[2])
		if kerr != nil {
			t.Fatal(kerr)
		}
		vals := []float64{0, 0}
		for i, v := range strings.Split(f[3], ",") {
			var perr error
			if vals[i], perr = strconv.ParseFloat(v, 64); perr != nil {
				t.Fatal(perr)
			}
		}
		var want []float64
		for _, v := range strings.Split(f[4], ",") {
			w, werr := strconv.ParseFloat(v, 64)
			if werr != nil {
				t.Fatal(werr)
			}
			want = append(want, w)
		}
		kind := kinds[strings.Split(f[0], "_")[1]]
		r, err := RecurrenceCoefficientsPropagate(kind, k, vals, []float64{0.1, 0.1}, nil)
		if err != nil {
			t.Fatalf("%s: %v", line, err)
		}
		got := r.Beta
		if strings.HasSuffix(f[0], "_alpha") {
			got = r.Alpha
		}
		if f[1] == "value" {
			if !refClose(got.Output.Value, want[0]) {
				t.Errorf("%s: value %v", line, got.Output.Value)
			}
		} else {
			for i, w := range want {
				if !refClose(got.Gradient[i], w) {
					t.Errorf("%s: partial %d: got %v", line, i, got.Gradient[i])
				}
			}
		}
		rows++
	}
	if rows != 198 {
		t.Fatalf("rows = %d", rows)
	}
}

// Given measured parameters, when RecurrenceCoefficientsU runs, then the nominals have the plain bits.
func TestRecurrenceCoefficientsUBits(t *testing.T) {
	pa, pb, perr := RecurrenceCoefficients(Laguerre(0.5), 3)
	if perr != nil {
		t.Fatal(perr)
	}
	r, err := RecurrenceCoefficientsU(KindLaguerre, 3, Measured{0.5, 0.01}, Measured{})
	if err != nil || math.Float64bits(r.Alpha.Value) != math.Float64bits(pa) || math.Float64bits(r.Beta.Value) != math.Float64bits(pb) {
		t.Fatalf("got %v %v", r, err)
	}
	if r.Alpha.StdDev != 0.01 {
		t.Errorf("alpha std_dev %v", r.Alpha.StdDev)
	}
}

// Given invalid input, when called, then the plain error comes back as for the other uncertain functions.
func TestRecurrenceCoefficientsUInvalid(t *testing.T) {
	_, err := RecurrenceCoefficientsU(KindJacobi, 2, Measured{-2, 0.1}, Measured{0.5, 0})
	var ie *InvalidInputError
	if !errors.As(err, &ie) || ie.Name != "alpha" {
		t.Errorf("jacobi: %v", err)
	}
	_, err = RecurrenceCoefficientsPropagate(KindGegenbauer, 2, []float64{0, 0}, []float64{0, 0}, nil)
	if !errors.As(err, &ie) || ie.Name != "lambda" {
		t.Errorf("gegenbauer: %v", err)
	}
	if _, err = RecurrenceCoefficientsU(KindLaguerre, 2, Measured{0.5, -1}, Measured{}); err == nil {
		t.Error("bad std_dev accepted")
	}
}
