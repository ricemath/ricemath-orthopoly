package orthopoly

import (
	"bytes"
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
	var out []float64
	for _, f := range strings.Split(s, ",") {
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
func plainPair(name string, n int, v []float64) (float64, float64, error) {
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

func TestUncertainReferenceReplay(t *testing.T) {
	calls := map[string]refCall{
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
	singles := map[string]refSingle{
		"chebyshev_t":    ChebyshevTPropagate,
		"hermite_h":      HermiteHPropagate,
		"hermite_he":     HermiteHePropagate,
		"laguerre_l":     LaguerreLPropagate,
		"legendre_p":     LegendrePPropagate,
		"gegenbauer_c":   GegenbauerCPropagate,
		"gen_laguerre_l": GenLaguerreLPropagate,
		"jacobi_p":       JacobiPPropagate,
	}
	data, err := os.ReadFile(refFile)
	if err != nil {
		t.Fatal(err)
	}
	rows := 0
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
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
		call, ok := calls[f[0]]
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
		if f[1] == "value" {
			if s, ok := singles[f[0]]; ok {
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
		}
		rows++
	}
	if rows < 500 {
		t.Fatalf("rows = %d", rows)
	}
}
