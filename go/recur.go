package orthopoly

import "math"

// The forward three-term recurrence p_{k+1} = (A_k x + B_k) p_k - C_k p_{k-1} of DLMF 18.9.1.
// When a term is not finite, the routines stop and return an infinity. Its sign is the sign of the
// last finite term times the signs of A_j x + B_j for the steps that are left. A product that
// feeds a sum is written T(x*y) + z, so no fused multiply-add changes the bits.

func finite[T Float](v T) bool {
	f := float64(v)
	return !math.IsNaN(f) && !math.IsInf(f, 0)
}

func infinity[T Float](last T, k, n int, x T, coef func(int) (T, T, T)) T {
	negative := math.Signbit(float64(last))
	for j := k; j < n; j++ {
		a, b, _ := coef(j)
		if math.Signbit(float64(T(a*x) + b)) {
			negative = !negative
		}
	}
	if negative {
		return T(math.Inf(-1))
	}
	return T(math.Inf(1))
}

// step is g p1 - c p0 with g = A x + B.
func step[T Float](g, p1, c, p0 T) T { return T(g*p1) - T(c*p0) }

func value[T Float](n int, x T, coef func(int) (T, T, T)) T {
	p0, p1 := T(0), T(1)
	for k := range n {
		a, b, c := coef(k)
		p2 := step(T(a*x)+b, p1, c, p0)
		if !finite(p2) {
			return infinity(p1, k, n, x, coef)
		}
		p0, p1 = p1, p2
	}
	return p1
}

func valueAndDerivative[T Float](n int, x T, coef func(int) (T, T, T)) (T, T) {
	p0, p1 := T(0), T(1)
	d0, d1 := T(0), T(0)
	for k := range n {
		a, b, c := coef(k)
		g := T(a*x) + b
		p2 := step(g, p1, c, p0)
		d2 := T(T(a*p1)+T(g*d1)) - T(c*d0)
		if !finite(p2) || !finite(d2) {
			last := d1
			if d1 == 0 {
				last = p1
			}
			return value(n, x, coef), infinity(last, k, n, x, coef)
		}
		p0, p1, d0, d1 = p1, p2, d1, d2
	}
	return p1, d1
}

func checkedValue[T Float](n int, x T, coef func(int) (T, T, T)) (T, error) {
	if err := checkOrder("n", n); err != nil {
		return 0, err
	}
	if err := checkFinite("x", x); err != nil {
		return 0, err
	}
	return value(n, x, coef), nil
}

func checkedDerivative[T Float](n int, x T, coef func(int) (T, T, T)) (T, T, error) {
	if _, err := checkedValue(n, x, coef); err != nil {
		return 0, 0, err
	}
	p, d := valueAndDerivative(n, x, coef)
	return p, d, nil
}

func checkedFill[T Float](x T, out []T, coef func(int) (T, T, T)) error {
	if err := checkSlice("out", len(out), 1); err != nil {
		return err
	}
	if err := checkFinite("x", x); err != nil {
		return err
	}
	fill(x, out, coef)
	return nil
}

func fill[T Float](x T, out []T, coef func(int) (T, T, T)) {
	n := len(out)
	if n == 0 {
		return
	}
	out[0] = 1
	p0, p1 := T(0), T(1)
	for k := range n - 1 {
		a, b, c := coef(k)
		p2 := step(T(a*x)+b, p1, c, p0)
		if !finite(p2) {
			for j := k + 1; j < n; j++ {
				out[j] = infinity(p1, k, j, x, coef)
			}
			return
		}
		out[k+1] = p2
		p0, p1 = p1, p2
	}
}
