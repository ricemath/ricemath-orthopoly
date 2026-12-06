package orthopoly

func coefT[T Float](k int) (a, b, c T) {
	a, b, c = coefU[T](k)
	if k == 0 {
		a = 1
	}
	return a, b, c
}

func coefU[T Float](int) (a, b, c T) { return 2, 0, 1 }

// ChebyshevT returns T_n(x); every finite x is accepted.
func ChebyshevT[T Float](n int, x T) (T, error) { return checkedValue(n, x, coefT[T]) }

// ChebyshevTWithDerivative returns T_n(x) and T_n'(x), both by the recurrence.
func ChebyshevTWithDerivative[T Float](n int, x T) (val, deriv T, err error) {
	return checkedDerivative(n, x, coefT[T])
}

// ChebyshevTAll writes T_k(x) into out[k]; out is not changed on an error.
func ChebyshevTAll[T Float](x T, out []T) error { return checkedFill(x, out, coefT[T]) }

// ChebyshevU returns U_n(x); every finite x is accepted.
func ChebyshevU[T Float](n int, x T) (T, error) { return checkedValue(n, x, coefU[T]) }

// ChebyshevUWithDerivative returns U_n(x) and U_n'(x), both by the recurrence.
func ChebyshevUWithDerivative[T Float](n int, x T) (val, deriv T, err error) {
	return checkedDerivative(n, x, coefU[T])
}

// ChebyshevUAll writes U_k(x) into out[k]; out is not changed on an error.
func ChebyshevUAll[T Float](x T, out []T) error { return checkedFill(x, out, coefU[T]) }
