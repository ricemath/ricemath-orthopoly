package orthopoly

import (
	"fmt"
	"math"
)

// Measured is a number with a standard deviation in the unit of the value.
type Measured struct{ Value, StdDev float64 }

// NewMeasured makes a Measured and rejects a negative, infinite or NaN standard deviation.
func NewMeasured(value, stdDev float64) (Measured, error) {
	if badStdDev(stdDev) {
		return Measured{}, &BadStdDevError{}
	}
	return Measured{Value: value, StdDev: stdDev}, nil
}

// Exact makes a Measured with standard deviation 0.
func Exact(value float64) Measured { return Measured{Value: value} }

func badStdDev(u float64) bool { return math.IsNaN(u) || math.IsInf(u, 0) || u < 0 }

// WarningKind is the kind of a Warning.
type WarningKind string

// NearLimit marks an input whose two-standard-deviation interval leaves its range or reaches a seam.
const NearLimit WarningKind = "near_limit"

// Warning names the input that caused it.
type Warning struct {
	Kind  WarningKind
	Input string
}

// String returns "near_limit: <input>".
func (w Warning) String() string { return string(w.Kind) + ": " + w.Input }

// Uncertain is a value with its propagated standard deviation, an optional warning and an optional error.
// An unavailable output has NaN value and standard deviation, and Err set.
type Uncertain struct {
	Value, StdDev float64
	Warning       *Warning
	Err           error
}

// String shows "value +/- std_dev" and the warning when there is one.
func (r Uncertain) String() string {
	if r.Err != nil {
		return "unavailable: " + r.Err.Error()
	}
	s := fmt.Sprintf("%g +/- %g", r.Value, r.StdDev)
	if r.Warning != nil {
		s += " (warning: " + r.Warning.String() + ")"
	}
	return s
}

// BadStdDevError reports a negative, infinite or NaN standard deviation; Input may be empty.
type BadStdDevError struct{ Input string }

func (e *BadStdDevError) Error() string {
	if e.Input == "" {
		return "std_dev is negative, infinite or NaN"
	}
	return "std_dev of input `" + e.Input + "` is negative, infinite or NaN"
}

// BadCorrelationError reports a correlation matrix that is not a valid one.
type BadCorrelationError struct{ Reason string }

func (e *BadCorrelationError) Error() string { return "correlation matrix " + e.Reason }

// UnavailableError reports an output that has no valid standard deviation.
type UnavailableError struct{ Reason string }

func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

// RangeError is the plain-call error for a nominal input outside its range.
type RangeError struct{ Input string }

func (e *RangeError) Error() string { return "input `" + e.Input + "` is outside its range" }

// Domain gives, for each input, a name, an optional open lower limit and the seams.
type Domain struct {
	Names []string
	// Lower has one entry per input; NaN means no limit. A nil slice means no limits.
	Lower []float64
}

// Seam is a place in input Input where the branch of the function changes.
type Seam struct {
	Input int
	At    float64
}

// Seams describes the branches of one output.
// Gradient returns the complete gradient of the branch chosen by side: side[k] is true when
// seam k is taken on its upper side. Step is the runtime output step across the seams.
type Seams struct {
	List     []Seam
	Step     float64
	Gradient func(side []bool) []float64
}

// Output is one output of a function: its plain value, its complete gradient and its seams (or nil).
type Output struct {
	Value    float64
	Gradient []float64
	Seams    *Seams
}

// Propagated is one output with its complete gradient.
type Propagated struct {
	Output   Uncertain
	Gradient []float64
}

// seamTol is the largest step, as a fraction of the side standard deviation, that is still a corner.
const seamTol = 0.01

// Propagate computes the outputs for inputs in. A nil corr is the identity matrix.
// An unavailable output has NaN and Err; the call returns an error when no output is available.
func Propagate(in []Measured, corr [][]float64, dom Domain, outs ...Output) ([]Propagated, error) {
	n := len(in)
	name := func(i int) string {
		if i < len(dom.Names) {
			return dom.Names[i]
		}
		return fmt.Sprintf("x%d", i)
	}
	u := make([]float64, n)
	for i, m := range in {
		if badStdDev(m.StdDev) {
			return nil, &BadStdDevError{Input: name(i)}
		}
		u[i] = m.StdDev
	}
	if corr != nil {
		if err := checkCorr(corr, n); err != nil {
			return nil, err
		}
	}
	var warn *Warning
	for i, m := range in {
		if i < len(dom.Lower) && !math.IsNaN(dom.Lower[i]) {
			if !(m.Value > dom.Lower[i]) {
				return nil, &RangeError{Input: name(i)}
			}
			if u[i] > 0 && m.Value-2*u[i] <= dom.Lower[i] && warn == nil {
				warn = &Warning{NearLimit, name(i)}
			}
		}
	}
	res := make([]Propagated, len(outs))
	ok := false
	for k, o := range outs {
		res[k] = propagateOne(in, u, corr, o, warn, name)
		ok = ok || res[k].Output.Err == nil
	}
	if !ok {
		if len(outs) == 0 {
			return nil, &UnavailableError{Reason: "no output"}
		}
		return nil, res[0].Output.Err
	}
	return res, nil
}

func unavailable(reason string) Propagated {
	nan := math.NaN()
	return Propagated{Output: Uncertain{Value: nan, StdDev: nan, Err: &UnavailableError{Reason: reason}}}
}

func propagateOne(in []Measured, u []float64, corr [][]float64, o Output, warn *Warning, name func(int) string) Propagated {
	if len(o.Gradient) != len(in) || !isFinite(o.Value) || !allFinite(o.Gradient) {
		return unavailable("the value or the gradient is not finite")
	}
	g := o.Gradient
	sd := combine(g, u, corr)
	if s := o.Seams; s != nil {
		if near := nearSeams(s, in, u); len(near) > 0 {
			best, bestU, reason := worstSide(s, near, in, u, corr, g)
			if reason != "" {
				return unavailable(reason)
			}
			f := 1.0
			if bestU > 0 { // an exact side has no spread to scale
				f = (bestU + s.Step) / bestU
			}
			g = make([]float64, len(best))
			for i, v := range best {
				g[i] = v * f
			}
			sd = bestU + s.Step
			if warn == nil {
				warn = &Warning{NearLimit, name(s.List[near[0]].Input)}
			}
		}
	}
	if !isFinite(sd) {
		return unavailable("the standard deviation is not finite")
	}
	return Propagated{
		Output:   Uncertain{Value: o.Value, StdDev: sd, Warning: warn},
		Gradient: append([]float64(nil), g...),
	}
}

// nearSeams lists the seams within two standard deviations of their input.
func nearSeams(s *Seams, in []Measured, u []float64) []int {
	var near []int
	for k, sm := range s.List {
		if sm.Input >= 0 && sm.Input < len(in) && u[sm.Input] > 0 && math.Abs(in[sm.Input].Value-sm.At) <= 2*u[sm.Input] {
			near = append(near, k)
		}
	}
	return near
}

// worstSide compares all side combinations and returns the gradient with the largest spread.
func worstSide(s *Seams, near []int, in []Measured, u []float64, corr [][]float64, g []float64) (grad []float64, spread float64, reason string) {
	if s.Gradient == nil || s.Step < 0 || !isFinite(s.Step) {
		return nil, 0, "the seam data are not valid"
	}
	best, bestU := g, -1.0
	for mask := 0; mask < 1<<len(near); mask++ {
		side := make([]bool, len(s.List))
		for b, k := range near {
			side[k] = mask>>b&1 == 1
		}
		cg := s.Gradient(side)
		if len(cg) != len(in) || !allFinite(cg) {
			return nil, 0, "the side gradient is not finite"
		}
		if cu := combine(cg, u, corr); cu > bestU {
			best, bestU = cg, cu
		}
	}
	if s.Step > seamTol*bestU {
		return nil, 0, "the output jumps across a seam"
	}
	return best, bestU, ""
}

func isFinite(x float64) bool { return !math.IsNaN(x) && !math.IsInf(x, 0) }

func allFinite(a []float64) bool {
	for _, x := range a {
		if !isFinite(x) {
			return false
		}
	}
	return true
}

// combine returns sqrt of the sum of g[i] g[j] u[i] u[j] r[i][j] over all i and j.
func combine(g, u []float64, r [][]float64) float64 {
	v := 0.0
	for i := range g {
		for j := range g {
			if u[i] == 0 || u[j] == 0 {
				continue
			}
			rij := 0.0
			switch {
			case r != nil:
				rij = r[i][j]
			case i == j:
				rij = 1
			}
			v += float64(g[i] * g[j] * u[i] * u[j] * rij)
		}
	}
	if v > 0 {
		return math.Sqrt(v)
	}
	return 0
}

// checkCorr checks that r is n by n, symmetric, has unit diagonal and is positive semidefinite.
func checkCorr(r [][]float64, n int) error {
	const tol = 1e-10
	bad := func(reason string) error { return &BadCorrelationError{Reason: reason} }
	if len(r) != n {
		return bad("has the wrong size")
	}
	for i := range r {
		if len(r[i]) != n {
			return bad("has the wrong size")
		}
		if !(math.Abs(r[i][i]-1) <= tol) {
			return bad("has a diagonal other than 1")
		}
		for j := 0; j < i; j++ {
			if !(math.Abs(r[i][j]-r[j][i]) <= tol) {
				return bad("is not symmetric")
			}
		}
	}
	a := make([][]float64, n)
	for i := range r {
		a[i] = append([]float64(nil), r[i]...)
	}
	for i := 0; i < n; i++ {
		d := a[i][i]
		if d < -tol {
			return bad("is not positive semidefinite")
		}
		if d <= tol {
			for j := i + 1; j < n; j++ {
				if math.Abs(a[i][j]) > tol {
					return bad("is not positive semidefinite")
				}
			}
			continue
		}
		for p := i + 1; p < n; p++ {
			for q := i + 1; q < n; q++ {
				a[p][q] -= float64(a[p][i] * a[i][q] / d)
			}
		}
	}
	return nil
}
