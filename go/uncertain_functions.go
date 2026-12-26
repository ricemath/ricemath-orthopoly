package orthopoly

import (
	"errors"
	"fmt"
	"math"
)

// ValueDerivative is the uncertain result of a with-derivative function: the polynomial value and
// the slope with respect to x. An unavailable field has NaN and Err set.
type ValueDerivative struct{ Value, Derivative Uncertain }

// PropagatedPair is the Propagate result of a with-derivative function.
type PropagatedPair struct{ Value, Derivative Propagated }

// overflowReason is the reason of an output whose value, slope or deviation is not finite.
const overflowReason = "the recurrence overflowed, so the derivative is not finite"

// jet is a value with its gradient and Hessian in n (at most 3) variables.
type jet struct {
	n int
	v float64
	g [3]float64
	h [3][3]float64
}

func cst(n int, v float64) *jet { return &jet{n: n, v: v} }

func (a *jet) inv() *jet {
	r := 1.0 / a.v
	o := cst(a.n, r)
	for i := 0; i < a.n; i++ {
		o.g[i] = float64(float64(-a.g[i]*r) * r)
		for j := 0; j < a.n; j++ {
			o.h[i][j] = float64(float64(-a.h[i][j]*r)*r) + float64(float64(float64(float64(2.0*a.g[i])*a.g[j])*r)*r)*r
		}
	}
	return o
}

func (a *jet) add(b *jet) *jet {
	r := *a
	a = &r
	a.v += b.v
	for i := 0; i < a.n; i++ {
		a.g[i] += b.g[i]
		for j := 0; j < a.n; j++ {
			a.h[i][j] += b.h[i][j]
		}
	}
	return a
}

func (a *jet) sub(b *jet) *jet {
	r := *a
	a = &r
	a.v -= b.v
	for i := 0; i < a.n; i++ {
		a.g[i] -= b.g[i]
		for j := 0; j < a.n; j++ {
			a.h[i][j] -= b.h[i][j]
		}
	}
	return a
}

func (a *jet) mul(b *jet) *jet {
	r := cst(a.n, float64(a.v*b.v))
	for i := 0; i < a.n; i++ {
		r.g[i] = float64(a.g[i]*b.v) + float64(a.v*b.g[i])
		for j := 0; j < a.n; j++ {
			r.h[i][j] = float64(a.h[i][j]*b.v) + float64(a.g[i]*b.g[j]) + float64(a.g[j]*b.g[i]) + float64(a.v*b.h[i][j])
		}
	}
	return r
}

func (a *jet) div(b *jet) *jet { return a.mul(b.inv()) }

// jetCoef returns A_k, B_k and C_k of the recurrence in jets; vars are the input jets, x last.
type jetCoef func(k int, vars []*jet) (a, b, c *jet)

// poly runs p(k+1) = (A_k x + B_k) p(k) - C_k p(k-1) in jets; the last variable is x.
func poly(n int, v []float64, coef jetCoef) *jet {
	nv := len(v)
	vars := make([]*jet, nv)
	for i := range vars {
		vars[i] = cst(nv, v[i])
		vars[i].g[i] = 1
	}
	p0, p1 := cst(nv, 0), cst(nv, 1)
	for k := 0; k < n; k++ {
		a, b, c := coef(k, vars)
		p2 := a.mul(vars[nv-1]).add(b).mul(p1).sub(c.mul(p0))
		if !isFinite(p2.v) {
			return cst(nv, math.NaN())
		}
		p0, p1 = p1, p2
	}
	return p1
}

func kf(k int) float64 { return float64(k) }

// The constants below use N=1; the arithmetic of a constant needs no more.
func coefLegendre(k int, _ []*jet) (first, second, third *jet) {
	k1 := kf(k + 1)
	return cst(1, float64(2*k+1)/k1), cst(1, 0), cst(1, kf(k)/k1)
}

func coefChebT(k int, _ []*jet) (first, second, third *jet) {
	a := 2.0
	if k == 0 {
		a = 1
	}
	return cst(1, a), cst(1, 0), cst(1, 1)
}

func coefChebU(_ int, _ []*jet) (first, second, third *jet) { return cst(1, 2), cst(1, 0), cst(1, 1) }

func coefHermiteH(k int, _ []*jet) (first, second, third *jet) {
	return cst(1, 2), cst(1, 0), cst(1, float64(2*kf(k)))
}

func coefHermiteHe(k int, _ []*jet) (first, second, third *jet) {
	return cst(1, 1), cst(1, 0), cst(1, kf(k))
}

func coefLaguerre(k int, _ []*jet) (first, second, third *jet) {
	k1 := kf(k + 1)
	return cst(1, -1.0/k1), cst(1, float64(2*k+1)/k1), cst(1, kf(k)/k1)
}

func coefGenLaguerre(k int, v []*jet) (first, second, third *jet) {
	k1 := cst(2, kf(k+1))
	return cst(2, -1).div(k1), cst(2, float64(2*k+1)).add(v[0]).div(k1), cst(2, kf(k)).add(v[0]).div(k1)
}

func coefGegenbauer(k int, v []*jet) (first, second, third *jet) {
	j, next, two := cst(2, kf(k)), cst(2, kf(k+1)), cst(2, 2)
	return two.mul(j.add(v[0])).div(next), cst(2, 0), j.add(two.mul(v[0])).sub(cst(2, 1)).div(next)
}

func coefJacobi(k int, v []*jet) (first, second, third *jet) {
	two, one := cst(3, 2), cst(3, 1)
	alpha, beta := v[0], v[1]
	sum := alpha.add(beta)
	if k == 0 {
		return sum.add(two).div(two), alpha.sub(beta).div(two), cst(3, 0)
	}
	j := cst(3, kf(k))
	s := two.mul(j).add(sum)
	den := two.mul(cst(3, kf(k+1))).mul(j.add(sum).add(one))
	return s.add(one).mul(s.add(two)).div(den),
		s.add(one).mul(alpha.mul(alpha).sub(beta.mul(beta))).div(den.mul(s)),
		two.mul(j.add(alpha)).mul(j.add(beta)).mul(s.add(two)).div(den.mul(s))
}

// ufn describes one function: input names, lower limits (NaN: none), holes at 0 and the recurrence.
type ufn struct {
	names []string
	lower []float64
	hole  []bool
	coef  jetCoef
}

var (
	ufnX      = ufn{[]string{"x"}, []float64{math.NaN()}, []bool{false}, nil}
	ufnGeg    = ufn{[]string{"lambda", "x"}, []float64{-0.5, math.NaN()}, []bool{true, false}, nil}
	ufnAlpha  = ufn{[]string{"alpha", "x"}, []float64{-1, math.NaN()}, []bool{false, false}, nil}
	ufnJacobi = ufn{[]string{"alpha", "beta", "x"}, []float64{-1, -1, math.NaN()}, []bool{false, false, false}, nil}
)

func withCoef(f *ufn, c jetCoef) *ufn { g := *f; g.coef = c; return &g }

// outputs propagates the plain results through the shared Propagate code; grads[i] belongs to plain[i].
// A hole at 0 is a seam with step 0 and the same gradient on both sides: it only warns.
func (f *ufn) outputs(in []Measured, corr [][]float64, plain []float64, grads [][]float64) ([]Propagated, error) {
	dom := Domain{Names: f.names, Lower: f.lower}
	outs := make([]Output, len(plain))
	for i := range plain {
		g := append([]float64(nil), grads[i]...)
		o := Output{Value: plain[i], Gradient: g}
		for k, h := range f.hole {
			if h {
				o.Seams = &Seams{List: []Seam{{Input: k, At: 0}}, Gradient: func([]bool) []float64 { return g }}
			}
		}
		outs[i] = o
	}
	res, err := Propagate(in, corr, dom, outs...)
	var ue *UnavailableError
	if errors.As(err, &ue) {
		return nil, &UnavailableError{Reason: overflowReason}
	}
	for i := range res {
		if res[i].Output.Err != nil {
			res[i] = unavailable(overflowReason)
		}
	}
	return res, err
}

func (f *ufn) measured(values, stdDevs []float64) ([]Measured, error) {
	if len(values) != len(f.names) || len(stdDevs) != len(f.names) {
		return nil, fmt.Errorf("orthopoly: expected %d values and %d standard deviations", len(f.names), len(f.names))
	}
	in := make([]Measured, len(values))
	for i := range in {
		in[i] = Measured{Value: values[i], StdDev: stdDevs[i]}
	}
	return in, nil
}

func values(in []Measured) []float64 {
	v := make([]float64, len(in))
	for i, m := range in {
		v[i] = m.Value
	}
	return v
}

// single runs the plain call first (its error wins, as in Rust), then the jets and the propagation.
func (f *ufn) single(n int, plain func(v []float64) (float64, error), in []Measured, corr [][]float64) (Propagated, error) {
	v := values(in)
	val, err := plain(v)
	if err != nil {
		return Propagated{}, err
	}
	jt := poly(n, v, f.coef)
	r, err := f.outputs(in, corr, []float64{val}, [][]float64{jt.g[:len(v)]})
	if err != nil {
		return Propagated{}, err
	}
	return r[0], nil
}

func (f *ufn) pair(n int, plain func(v []float64) (float64, float64, error), in []Measured, corr [][]float64) (PropagatedPair, error) {
	v := values(in)
	pv, pd, err := plain(v)
	if err != nil {
		return PropagatedPair{}, err
	}
	nv := len(v)
	jt := poly(n, v, f.coef)
	r, err := f.outputs(in, corr, []float64{pv, pd}, [][]float64{jt.g[:nv], jt.h[nv-1][:nv]})
	if err != nil {
		return PropagatedPair{}, err
	}
	return PropagatedPair{Value: r[0], Derivative: r[1]}, nil
}

func (f *ufn) u(n int, plain func(v []float64) (float64, error), in ...Measured) (Uncertain, error) {
	r, err := f.single(n, plain, in, nil)
	return r.Output, err
}

func (f *ufn) up(n int, plain func(v []float64) (float64, float64, error), in ...Measured) (ValueDerivative, error) {
	r, err := f.pair(n, plain, in, nil)
	return ValueDerivative{r.Value.Output, r.Derivative.Output}, err
}

func (f *ufn) prop(n int, plain func(v []float64) (float64, error), vals, sd []float64, corr [][]float64) (Propagated, error) {
	in, err := f.measured(vals, sd)
	if err != nil {
		return Propagated{}, err
	}
	return f.single(n, plain, in, corr)
}

func (f *ufn) propPair(n int, plain func(v []float64) (float64, float64, error), vals, sd []float64, corr [][]float64) (PropagatedPair, error) {
	in, err := f.measured(vals, sd)
	if err != nil {
		return PropagatedPair{}, err
	}
	return f.pair(n, plain, in, corr)
}

// Adapters from a plain function of 1, 2 or 3 real inputs to the slice form.
func p1(n int, fn func(int, float64) (float64, error)) func([]float64) (float64, error) {
	return func(v []float64) (float64, error) { return fn(n, v[0]) }
}

func p1d(n int, fn func(int, float64) (float64, float64, error)) func([]float64) (float64, float64, error) {
	return func(v []float64) (float64, float64, error) { return fn(n, v[0]) }
}

func p2(n int, fn func(int, float64, float64) (float64, error)) func([]float64) (float64, error) {
	return func(v []float64) (float64, error) { return fn(n, v[0], v[1]) }
}

func p2d(n int, fn func(int, float64, float64) (float64, float64, error)) func([]float64) (float64, float64, error) {
	return func(v []float64) (float64, float64, error) { return fn(n, v[0], v[1]) }
}

func p3(n int, fn func(int, float64, float64, float64) (float64, error)) func([]float64) (float64, error) {
	return func(v []float64) (float64, error) { return fn(n, v[0], v[1], v[2]) }
}

func p3d(n int, fn func(int, float64, float64, float64) (float64, float64, error)) func([]float64) (float64, float64, error) {
	return func(v []float64) (float64, float64, error) { return fn(n, v[0], v[1], v[2]) }
}
