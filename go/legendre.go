package orthopoly

func coefP[T Float](k int) (T, T, T) {
	k1 := T(k + 1)
	return T(2*k+1) / k1, 0, T(k) / k1
}

// LegendreP returns P_n(x); every finite x is accepted.
func LegendreP[T Float](n int, x T) (T, error) { return checkedValue(n, x, coefP[T]) }

// LegendrePWithDerivative returns P_n(x) and P_n'(x), both by the recurrence.
func LegendrePWithDerivative[T Float](n int, x T) (T, T, error) {
	return checkedDerivative(n, x, coefP[T])
}

// LegendrePAll writes P_k(x) into out[k]; out is not changed on an error.
func LegendrePAll[T Float](x T, out []T) error { return checkedFill(x, out, coefP[T]) }
