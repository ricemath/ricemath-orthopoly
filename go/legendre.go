package orthopoly

func coefP[T Float](k int) (T, T, T) {
	k1 := T(k + 1)
	return T(2*k+1) / k1, 0, T(k) / k1
}

// LegendreP returns the Legendre polynomial P_n(x); every finite x is accepted.
func LegendreP[T Float](n int, x T) (T, error) {
	if err := checkOrder("n", n); err != nil {
		return 0, err
	}
	if err := checkFinite("x", x); err != nil {
		return 0, err
	}
	return value(n, x, coefP[T]), nil
}

// LegendrePWithDerivative returns P_n(x) and P_n'(x), both by the recurrence.
func LegendrePWithDerivative[T Float](n int, x T) (T, T, error) {
	if err := checkOrder("n", n); err != nil {
		return 0, 0, err
	}
	if err := checkFinite("x", x); err != nil {
		return 0, 0, err
	}
	p, d := valueAndDerivative(n, x, coefP[T])
	return p, d, nil
}

// LegendrePAll writes P_k(x) into out[k]; out is not changed on an error.
func LegendrePAll[T Float](x T, out []T) error {
	if err := checkSlice("out", len(out), 1); err != nil {
		return err
	}
	if err := checkFinite("x", x); err != nil {
		return err
	}
	fill(x, out, coefP[T])
	return nil
}
