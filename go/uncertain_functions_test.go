package orthopoly

import (
	"errors"
	"math"
	"testing"
)

func TestScopedUncertainNominalBitsAndGradient(t *testing.T) {
	x := Measured{0.3, 0.01}
	r, err := ChebyshevTU(2, x)
	want, werr := ChebyshevT(2, 0.3)
	if err != nil || werr != nil || math.Float64bits(r.Value) != math.Float64bits(want) || math.Abs(r.StdDev-4*0.3*0.01) > 1e-15 {
		t.Fatalf("%v %v", r, err)
	}
	p, err := GegenbauerCPropagate(3, []float64{1.5, 0.3}, []float64{0, 0.01}, nil)
	gv, gerr := GegenbauerC(3, 1.5, 0.3)
	if err != nil || gerr != nil || math.Float64bits(p.Output.Value) != math.Float64bits(gv) || len(p.Gradient) != 2 || p.Gradient[0] == 0 || p.Output.StdDev != math.Abs(p.Gradient[1])*0.01 {
		t.Fatalf("exact input: %v %v", p, err)
	}
	pd, err := JacobiPWithDerivativePropagate(4, []float64{0.5, 0.25, 0.2}, []float64{0.01, 0.01, 0.01}, [][]float64{{1, .5, 0}, {.5, 1, 0}, {0, 0, 1}})
	v, d, jerr := JacobiPWithDerivative(4, 0.5, 0.25, 0.2)
	if err != nil || jerr != nil || pd.Value.Output.Value != v || pd.Derivative.Output.Value != d || len(pd.Derivative.Gradient) != 3 {
		t.Fatalf("%v %v", pd, err)
	}
}

func TestScopedUncertainDiagnostics(t *testing.T) {
	var re *RangeError
	if _, err := JacobiPU(2, Measured{-1, 0.1}, Exact(0), Exact(0)); err == nil {
		t.Fatal("alpha=-1 accepted")
	} else if errors.As(err, &re) {
		t.Fatal("plain error must come first")
	}
	var bs *BadStdDevError
	if _, err := HermiteHU(3, Measured{1, -1}); !errors.As(err, &bs) || bs.Input != "x" {
		t.Fatal(err)
	}
	var bc *BadCorrelationError
	if _, err := HermiteHePropagate(3, []float64{1}, []float64{.1}, [][]float64{{2}}); !errors.As(err, &bc) {
		t.Fatal(err)
	}
	r, err := GegenbauerCU(3, Measured{0.01, 0.01}, Exact(0.2))
	if err != nil || r.Warning == nil || r.Warning.Input != "lambda" {
		t.Fatalf("hole warning: %v %v", r, err)
	}
	r, err = GenLaguerreLU(3, Measured{-0.9, 0.1}, Exact(0.2))
	if err != nil || r.Warning == nil || r.Warning.Input != "alpha" {
		t.Fatalf("limit warning: %v %v", r, err)
	}
	var ue *UnavailableError
	if _, err = HermiteHU(1000, Measured{50, 0.1}); !errors.As(err, &ue) {
		t.Fatalf("overflow: %v", err)
	}
}
