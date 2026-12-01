package orthopoly

func checkSeries[T Float](coeffs []T, x T) error {
	if e := checkSlice("coeffs", len(coeffs), 1); e != nil {
		return e
	}
	for _, c := range coeffs {
		if e := checkFinite("coeffs", c); e != nil {
			return e
		}
	}
	return checkFinite("x", x)
}

// ChebyshevSeries evaluates sum coeffs[k] T_k(x) by Clenshaw summation.
// Every finite x is accepted; fixture accuracy applies on [-1,1].
func ChebyshevSeries[T Float](coeffs []T, x T) (T, error) {
	if e := checkSeries(coeffs, x); e != nil {
		return 0, e
	}
	b1, b2 := T(0), T(0)
	for k := len(coeffs) - 1; k >= 1; k-- {
		b := coeffs[k] + T(2*T(x*b1)) - b2
		b2, b1 = b1, b
	}
	return coeffs[0] + T(x*b1) - b2, nil
}

// LegendreSeries evaluates sum coeffs[k] P_k(x) by Clenshaw summation.
// Every finite x is accepted; fixture accuracy applies on [-1,1].
func LegendreSeries[T Float](coeffs []T, x T) (T, error) {
	if e := checkSeries(coeffs, x); e != nil {
		return 0, e
	}
	b1, b2 := T(0), T(0)
	for k := len(coeffs) - 1; k >= 0; k-- {
		k1 := T(k + 1)
		a, c := T(2*k+1)/k1, k1/T(k+2)
		b := coeffs[k] + T(a*T(x*b1)) - T(c*b2)
		b2, b1 = b1, b
	}
	return b1, nil
}
