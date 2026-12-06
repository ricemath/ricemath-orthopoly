package orthopoly

func coefH[T Float](k int) (a, b, c T)  { return 2, 0, T(2 * k) }
func coefHe[T Float](k int) (a, b, c T) { return 1, 0, T(k) }

// HermiteH returns the physicists' H_n(x), accepting every finite x.
func HermiteH[T Float](n int, x T) (T, error) { return checkedValue(n, x, coefH[T]) }

// HermiteHWithDerivative returns H_n(x) and its first derivative.
func HermiteHWithDerivative[T Float](n int, x T) (val, deriv T, err error) {
	return checkedDerivative(n, x, coefH[T])
}

// HermiteHAll fills H_k(x); an error leaves out unchanged.
func HermiteHAll[T Float](x T, out []T) error { return checkedFill(x, out, coefH[T]) }

// HermiteHe returns the probabilists' He_n(x), accepting every finite x.
func HermiteHe[T Float](n int, x T) (T, error) { return checkedValue(n, x, coefHe[T]) }

// HermiteHeWithDerivative returns He_n(x) and its first derivative.
func HermiteHeWithDerivative[T Float](n int, x T) (val, deriv T, err error) {
	return checkedDerivative(n, x, coefHe[T])
}

// HermiteHeAll fills He_k(x); an error leaves out unchanged.
func HermiteHeAll[T Float](x T, out []T) error { return checkedFill(x, out, coefHe[T]) }
