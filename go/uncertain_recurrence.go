package orthopoly

import (
	"errors"
	"math"
)

var errExpectedTwo = errors.New("orthopoly: expected 2 values and 2 standard deviations")

// CoefficientsU is the uncertain form of the monic recurrence pair: alpha_k and beta_k.
type CoefficientsU struct{ Alpha, Beta Uncertain }

// PropagatedCoefficients is the Propagate result of RecurrenceCoefficients: both coefficients with
// their gradients over the two family parameters (a, b).
type PropagatedCoefficients struct{ Alpha, Beta Propagated }

// digamma is the digamma function for x > 0: recurrence up to 15, then the asymptotic series.
func digamma(x float64) float64 {
	r := 0.0
	for x < 15 {
		r -= 1 / x
		x++
	}
	f := 1 / (x * x)
	series := f * (1.0/12 - f*(1.0/120-f*(1.0/252-f*(1.0/240-f*(1.0/132-f*(691.0/32760-f/12))))))
	return r + math.Log(x) - 0.5/x - series
}

func lg(x float64) float64 { v, _ := math.Lgamma(x); return v }

// jet2 is a two-variable jet with value v and first derivatives g0, g1.
func jet2(v, g0, g1 float64) *jet {
	j := cst(2, v)
	j.g[0], j.g[1] = g0, g1
	return j
}

// recurrenceJets returns the jets of (alpha_k, beta_k) in the two family parameters a and b. The
// removable Jacobi alpha = beta seam stays the smooth rational expression.
func recurrenceJets(kind FamilyKind, k int, a, b *jet) (alphaJet, betaJet *jet) {
	switch kind {
	case KindLaguerre, KindGegenbauer:
		return recurrenceJetsOneParam(kind, k, a)
	case KindJacobi:
		return recurrenceJetsJacobi(k, a, b)
	case KindLegendre, KindChebyshevT, KindChebyshevU, KindHermiteH, KindHermiteHe:
		return cst(2, 0), cst(2, fixedBeta(kind, k))
	}
	return cst(2, 0), cst(2, 0)
}

// fixedBeta is beta_k of a family without a parameter.
func fixedBeta(kind FamilyKind, k int) float64 {
	n := float64(k)
	switch kind {
	case KindChebyshevT:
		switch k {
		case 0:
			return math.Pi
		case 1:
			return 0.5
		}
		return 0.25
	case KindChebyshevU:
		if k == 0 {
			return math.Pi / 2
		}
		return 0.25
	case KindHermiteH:
		if k == 0 {
			return math.Sqrt(math.Pi)
		}
		return n * 0.5
	case KindHermiteHe:
		if k == 0 {
			return math.Sqrt(2 * math.Pi)
		}
		return n
	case KindLegendre, KindLaguerre, KindGegenbauer, KindJacobi:
		if k == 0 {
			return 2
		}
		return n * n / (4*n*n - 1)
	}
	return 0
}

// recurrenceJetsOneParam is the Laguerre and Gegenbauer case (one parameter, a).
func recurrenceJetsOneParam(kind FamilyKind, k int, a *jet) (alphaJet, betaJet *jet) {
	c := func(v float64) *jet { return cst(2, v) }
	n := float64(k)
	if kind == KindLaguerre {
		alpha := a.add(c(2*n + 1))
		if k == 0 {
			w := math.Exp(lg(a.v + 1))
			return alpha, jet2(w, w*digamma(a.v+1), 0)
		}
		return alpha, c(n).mul(c(n).add(a))
	}
	switch k {
	case 0:
		w := math.Exp(0.5*math.Log(math.Pi) + lg(a.v+0.5) - lg(a.v+1))
		return c(0), jet2(w, w*(digamma(a.v+0.5)-digamma(a.v+1)), 0)
	case 1:
		return c(0), c(1).div(c(2).mul(a.add(c(1))))
	}
	num := c(n).mul(c(n).add(c(2).mul(a)).sub(c(1)))
	return c(0), num.div(c(4).mul(c(n).add(a)).mul(c(n).add(a).sub(c(1))))
}

// recurrenceJetsJacobi is the Jacobi case.
func recurrenceJetsJacobi(k int, a, b *jet) (alphaJet, betaJet *jet) {
	c := func(v float64) *jet { return cst(2, v) }
	n := float64(k)
	s := a.add(b)
	t := c(2 * n).add(s)
	if k == 0 {
		w := math.Exp((s.v+1)*math.Ln2 + lg(a.v+1) + lg(b.v+1) - lg(s.v+2))
		ds := digamma(s.v + 2)
		return b.sub(a).div(s.add(c(2))),
			jet2(w, w*(math.Ln2+digamma(a.v+1)-ds), w*(math.Ln2+digamma(b.v+1)-ds))
	}
	alpha := b.sub(a).mul(s).div(t.mul(t.add(c(2))))
	if k == 1 {
		two := c(2).add(s)
		return alpha, c(4).mul(c(1).add(a)).mul(c(1).add(b)).div(two.mul(two).mul(c(3).add(s)))
	}
	return alpha, c(4).mul(c(n)).mul(c(n).add(a)).mul(c(n).add(b)).mul(c(n).add(s)).
		div(t.mul(t).mul(t.add(c(1))).mul(t.sub(c(1))))
}

// RecurrenceCoefficientsPropagate is the slice form of RecurrenceCoefficientsU: values and standard
// deviations of the two family parameters (a, b) and an optional correlation matrix (nil is the
// identity). A parameter that the family does not use is exact. The Jacobi alpha = beta seam keeps its
// nonzero slope. It also returns the gradient of each coefficient over (a, b).
func RecurrenceCoefficientsPropagate(kind FamilyKind, k int, values, stdDevs []float64, corr [][]float64) (PropagatedCoefficients, error) {
	if len(values) != 2 || len(stdDevs) != 2 {
		return PropagatedCoefficients{}, errExpectedTwo
	}
	fam := Family[float64]{Kind: kind}
	f := ufn{[]string{"alpha", "beta"}, []float64{math.NaN(), math.NaN()}, []bool{false, false}, nil}
	used := [2]bool{}
	switch kind {
	case KindLegendre, KindChebyshevT, KindChebyshevU, KindHermiteH, KindHermiteHe:
		// no parameter
	case KindLaguerre:
		fam.Alpha, f.lower[0], used[0] = values[0], -1, true
	case KindGegenbauer:
		fam.Lambda, f.names[0], f.lower[0], f.hole[0], used[0] = values[0], "lambda", -0.5, true, true
	case KindJacobi:
		fam.Alpha, fam.Beta = values[0], values[1]
		f.lower[0], f.lower[1], used[0], used[1] = -1, -1, true, true
	}
	pa, pb, err := RecurrenceCoefficients(fam, k)
	if err != nil {
		return PropagatedCoefficients{}, err
	}
	in := make([]Measured, 2)
	for i := range in {
		if used[i] {
			in[i] = Measured{Value: values[i], StdDev: stdDevs[i]}
		}
	}
	ja, jb := recurrenceJets(kind, k, jet2(in[0].Value, 1, 0), jet2(in[1].Value, 0, 1))
	ga, gb := []float64{ja.g[0], ja.g[1]}, []float64{jb.g[0], jb.g[1]}
	for i := range used {
		if !used[i] {
			ga[i], gb[i] = 0, 0
		}
	}
	res, err := f.outputs(in, corr, []float64{pa, pb}, [][]float64{ga, gb})
	if err != nil {
		return PropagatedCoefficients{}, err
	}
	return PropagatedCoefficients{Alpha: res[0], Beta: res[1]}, nil
}

// RecurrenceCoefficientsU is the uncertain form of RecurrenceCoefficients: the family parameters a and
// b are Measured (a parameter that the family does not use is ignored). Each coefficient has the
// bits of the plain result at float64; the deviation uses the exact gradient and independent inputs.
func RecurrenceCoefficientsU(kind FamilyKind, k int, a, b Measured) (CoefficientsU, error) {
	r, err := RecurrenceCoefficientsPropagate(kind, k, []float64{a.Value, b.Value}, []float64{a.StdDev, b.StdDev}, nil)
	return CoefficientsU{Alpha: r.Alpha.Output, Beta: r.Beta.Output}, err
}
