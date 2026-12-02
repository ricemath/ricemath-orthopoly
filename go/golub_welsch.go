package orthopoly

// GaussFromRecurrence computes sorted Gauss nodes and weights from finite monic
// coefficients, with beta[0] the mass and every beta positive. All five slices
// must have the same length in 1..MaxOrder. Input errors precede output writes;
// computation errors may leave partial output. The solver allocates nothing.
func GaussFromRecurrence[T Float](alpha, beta, nodes, weights, work []T) error {
	if err := classicalLengths(nodes, weights, work); err != nil {
		return err
	}
	if err := checkLen("alpha", len(alpha), len(nodes)); err != nil {
		return err
	}
	if err := checkLen("beta", len(beta), len(nodes)); err != nil {
		return err
	}
	for _, a := range alpha {
		if err := checkFinite("alpha", a); err != nil {
			return err
		}
	}
	for _, b := range beta {
		if err := checkAbove("beta", b, 0, "must be finite and positive"); err != nil {
			return err
		}
	}
	copy(nodes, alpha)
	for k := 1; k < len(nodes); k++ {
		work[k-1] = sqrt(beta[k])
	}
	return gaussInPlace(nodes, weights, work, beta[0], func(k int) (T, T) { return alpha[k], beta[k] })
}

func gaussInPlace[T Float](x, w, work []T, mass T, coeff func(int) (T, T)) error {
	clear(w)
	w[0], work[len(x)-1] = 1, 0
	if err := implicitQL(x, w, work); err != nil {
		return err
	}
	for i, z := range w {
		w[i] = mass * z * z
	}
	for k := 1; k < len(work); k++ {
		_, b := coeff(k)
		work[k] = sqrt(b)
	}
	for i := range x {
		for j := 0; j < 2; j++ {
			p, dp, _ := christoffel(coeff, work, x[i])
			step := p / dp
			if checkFinite("step", step) != nil {
				return &NoConvergenceError{"Newton refinement overflow"}
			}
			x[i] -= step
		}
		_, _, sum := christoffel(coeff, work, x[i])
		w[i] = mass / sum
		if checkFinite("node", x[i]) != nil || checkAbove("weight", w[i], 0, "positive") != nil {
			return &NoConvergenceError{"Christoffel weight overflow or underflow"}
		}
	}
	for i := 1; i < len(x); i++ {
		node, weight, j := x[i], w[i], i
		for j > 0 && x[j-1] > node {
			x[j], w[j] = x[j-1], w[j-1]
			j--
		}
		x[j], w[j] = node, weight
	}
	return nil
}

func implicitQL[T Float](x, w, e []T) error {
	sweeps := 0
	for l := range x {
		for {
			m := l
			for m+1 < len(x) {
				if fabs(e[m]) <= epsilon[T]()*fmax(fabs(x[m]), fabs(x[m+1])) {
					break
				}
				m++
			}
			if m == l {
				break
			}
			if sweeps == 30*len(x) {
				return &NoConvergenceError{"implicit QL sweep limit"}
			}
			sweeps++
			qlSweep(x, w, e, l, m)
			if checkFinite("node", x[l]) != nil || checkFinite("off-diagonal", e[l]) != nil {
				return &NoConvergenceError{"implicit QL overflow"}
			}
		}
	}
	return nil
}

func qlSweep[T Float](x, w, e []T, l, m int) {
	delta := (x[l+1] - x[l]) * 0.5
	radius := hypotT(delta, e[l])
	shift := e[l] * (e[l] / (delta + copysign(radius, delta)))
	g := (x[m] - x[l]) + shift
	s, c, p := T(1), T(1), T(0)
	for i := m - 1; i >= l; i-- {
		f, b := s*e[i], c*e[i]
		radius = hypotT(f, g)
		e[i+1] = radius
		if radius == 0 {
			c, s = 1, 0
		} else {
			s, c = f/radius, g/radius
		}
		g = x[i+1] - p
		r := T((x[i]-g)*s) + T(2*c*b)
		p = s * r
		x[i+1] = g + p
		g = T(c*r) - b
		z := w[i+1]
		w[i+1] = T(s*w[i]) + T(c*z)
		w[i] = T(c*w[i]) - T(s*z)
	}
	x[l] -= p
	e[l], e[m] = g, 0
}

// Orthonormal recurrence for the measure divided by its mass; the last
// polynomial needs no denominator because its Newton quotient is unchanged.
func christoffel[T Float](coeff func(int) (T, T), roots []T, x T) (p, dp, sum T) {
	prev, q, dprev, dq := T(0), T(1), T(0), T(0)
	sum = 1
	for k := range roots {
		a, _ := coeff(k)
		b := T(0)
		if k > 0 {
			b = roots[k]
		}
		p = T((x-a)*q) - T(b*prev)
		dp = q + T((x-a)*dq) - T(b*dprev)
		if k+1 == len(roots) {
			return
		}
		prev, dprev = q, dq
		q, dq = p/roots[k+1], dp/roots[k+1]
		sum += T(q * q)
	}
	return
}
