package orthopoly

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func TestPropagateCorrelatedAndExact(t *testing.T) {
	in := []Measured{{1, 0.1}, {2, 0.2}}
	g := []float64{3, -1}
	r, err := Propagate(in, nil, Domain{}, Output{1, g, nil})
	if err != nil {
		t.Fatal(err)
	}
	want := math.Sqrt(9*0.01 + 0.04)
	if math.Abs(r[0].Output.StdDev-want) > 1e-15 {
		t.Fatalf("identity: %v want %v", r[0].Output.StdDev, want)
	}
	corr := [][]float64{{1, 0.5}, {0.5, 1}}
	r, err = Propagate(in, corr, Domain{}, Output{1, g, nil})
	if err != nil {
		t.Fatal(err)
	}
	want = math.Sqrt(9*0.01 + 0.04 + 2*3*-1*0.1*0.2*0.5)
	if math.Abs(r[0].Output.StdDev-want) > 1e-15 {
		t.Fatalf("corr: %v want %v", r[0].Output.StdDev, want)
	}
	r, err = Propagate([]Measured{Exact(1), Exact(2)}, nil, Domain{}, Output{1, g, nil})
	if err != nil || r[0].Output.StdDev != 0 || r[0].Gradient[0] != 3 {
		t.Fatalf("exact: %v %v", r, err)
	}
	if _, err = Propagate(in, [][]float64{{1, 2}, {2, 1}}, Domain{}, Output{1, g, nil}); err == nil {
		t.Fatal("corr not PSD accepted")
	}
}

func TestMeasuredInvalidStdDev(t *testing.T) {
	for _, u := range []float64{-1, math.Inf(1), math.NaN()} {
		_, err := NewMeasured(1, u)
		var b *BadStdDevError
		if !errors.As(err, &b) || !strings.Contains(err.Error(), "std_dev") {
			t.Fatalf("%v: %v", u, err)
		}
		_, err = Propagate([]Measured{{1, u}}, nil, Domain{Names: []string{"x"}}, Output{1, []float64{1}, nil})
		if !errors.As(err, &b) || b.Input != "x" {
			t.Fatalf("%v: %v", u, err)
		}
	}
}

func TestInputRangeBoundaries(t *testing.T) {
	dom := Domain{Names: []string{"alpha"}, Lower: []float64{-1}}
	r, err := Propagate([]Measured{{-0.9, 0.1}}, nil, dom, Output{1, []float64{1}, nil})
	if err != nil || r[0].Output.Warning == nil || r[0].Output.Warning.Kind != NearLimit || r[0].Output.Warning.Input != "alpha" {
		t.Fatalf("%v %v", r, err)
	}
	if !strings.Contains(r[0].Output.String(), "near_limit: alpha") {
		t.Fatal(r[0].Output.String())
	}
	var re *RangeError
	if _, err = Propagate([]Measured{{-1, 0.1}}, nil, dom, Output{1, []float64{1}, nil}); !errors.As(err, &re) {
		t.Fatalf("%v", err)
	}
}

func seamOut(step float64) Output {
	seams := &Seams{
		List: []Seam{{0, 0}, {1, 0}},
		Step: step,
		Gradient: func(s []bool) []float64 {
			g := []float64{1, 1}
			if s[0] {
				g[0] = 2
			}
			if s[1] {
				g[1] = 4
			}
			return g
		},
	}
	return Output{0, []float64{1, 1}, seams}
}

func TestSeamCornersAndExactSeams(t *testing.T) {
	in := []Measured{{0.1, 0.1}, {-0.1, 0.1}}
	r, err := Propagate(in, nil, Domain{Names: []string{"a", "b"}}, seamOut(0.001))
	if err != nil {
		t.Fatal(err)
	}
	u := math.Sqrt(4*0.01 + 16*0.01)
	o := r[0].Output
	if o.Warning == nil || o.Warning.Kind != NearLimit || math.Abs(o.StdDev-(u+0.001)) > 1e-15 {
		t.Fatalf("%v", o)
	}
	if math.Abs(r[0].Gradient[1]-4*(u+0.001)/u) > 1e-12 {
		t.Fatalf("%v", r[0].Gradient)
	}
	r, err = Propagate([]Measured{Exact(0), Exact(0)}, nil, Domain{}, seamOut(0.001))
	if err != nil || r[0].Output.StdDev != 0 || math.IsNaN(r[0].Gradient[0]) {
		t.Fatalf("%v %v", r, err)
	}
}

func TestSeamJumpAvailability(t *testing.T) {
	in := []Measured{{0.1, 0.1}, {5, 0.1}}
	good := Output{2, []float64{1, 1}, nil}
	r, err := Propagate(in, nil, Domain{}, seamOut(1), good)
	if err != nil {
		t.Fatal(err)
	}
	var ue *UnavailableError
	if !math.IsNaN(r[0].Output.Value) || !errors.As(r[0].Output.Err, &ue) || r[1].Output.Err != nil {
		t.Fatalf("%v", r)
	}
	if _, err = Propagate(in, nil, Domain{}, seamOut(1)); !errors.As(err, &ue) {
		t.Fatalf("%v", err)
	}
}
