package orthopoly

func coefT[T Float](k int) (T, T, T) {
	if k == 0 {
		return 1, 0, 1
	}
	return 2, 0, 1
}

func coefU[T Float](int) (T, T, T) { return 2, 0, 1 }

// ChebyshevT returns the Chebyshev polynomial T_n(x); every finite x is accepted.
func ChebyshevT[T Float](n int, x T) (T, error) {
	if err := checkOrder("n", n); err != nil {
		return 0, err
	}
	if err := checkFinite("x", x); err != nil {
		return 0, err
	}
	return value(n, x, coefT[T]), nil
}

// ChebyshevTWithDerivative returns T_n(x) and T_n'(x), both by the recurrence.
func ChebyshevTWithDerivative[T Float](n int, x T) (T, T, error) {
	if err := checkOrder("n", n); err != nil {
		return 0, 0, err
	}
	if err := checkFinite("x", x); err != nil {
		return 0, 0, err
	}
	p, d := valueAndDerivative(n, x, coefT[T])
	return p, d, nil
}

// ChebyshevTAll writes T_k(x) into out[k]; out is not changed on an error.
func ChebyshevTAll[T Float](x T, out []T) error {
	if err := checkSlice("out", len(out), 1); err != nil {
		return err
	}
	if err := checkFinite("x", x); err != nil {
		return err
	}
	fill(x, out, coefT[T])
	return nil
}

// ChebyshevU returns the Chebyshev polynomial U_n(x); every finite x is accepted.
func ChebyshevU[T Float](n int, x T) (T, error) {
	if err := checkOrder("n", n); err != nil {
		return 0, err
	}
	if err := checkFinite("x", x); err != nil {
		return 0, err
	}
	return value(n, x, coefU[T]), nil
}

// ChebyshevUWithDerivative returns U_n(x) and U_n'(x), both by the recurrence.
func ChebyshevUWithDerivative[T Float](n int, x T) (T, T, error) {
	if err := checkOrder("n", n); err != nil {
		return 0, 0, err
	}
	if err := checkFinite("x", x); err != nil {
		return 0, 0, err
	}
	p, d := valueAndDerivative(n, x, coefU[T])
	return p, d, nil
}

// ChebyshevUAll writes U_k(x) into out[k]; out is not changed on an error.
func ChebyshevUAll[T Float](x T, out []T) error {
	if err := checkSlice("out", len(out), 1); err != nil {
		return err
	}
	if err := checkFinite("x", x); err != nil {
		return err
	}
	fill(x, out, coefU[T])
	return nil
}
