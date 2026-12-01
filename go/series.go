package orthopoly

func clenshaw[T Float](coeffs []T, x T, coef coefFunc[T]) (T, error) {
	if e := checkSlice("coeffs", len(coeffs), 1); e != nil {
		return 0, e
	}
	for _, c := range coeffs {
		if e := checkFinite("coeffs", c); e != nil {
			return 0, e
		}
	}
	if e := checkFinite("x", x); e != nil {
		return 0, e
	}
	b1, b2 := T(0), T(0)
	for k := len(coeffs) - 1; k >= 0; k-- {
		a, _, _ := coef(k)
		_, _, c := coef(k + 1)
		b := coeffs[k] + T(a*T(x*b1)) - T(c*b2)
		b2, b1 = b1, b
	}
	return b1, nil
}

// ChebyshevSeries evaluates sum coeffs[k] T_k(x) by Clenshaw summation.
// Every finite x is accepted; fixture accuracy applies on [-1,1].
func ChebyshevSeries[T Float](coeffs []T, x T) (T, error) { return clenshaw(coeffs, x, coefT[T]) }

// LegendreSeries evaluates sum coeffs[k] P_k(x) by Clenshaw summation.
// Every finite x is accepted; fixture accuracy applies on [-1,1].
func LegendreSeries[T Float](coeffs []T, x T) (T, error) { return clenshaw(coeffs, x, coefP[T]) }
