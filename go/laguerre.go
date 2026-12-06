package orthopoly

import "cmp"

func coefL[T Float](alpha T) coefFunc[T] {
	return func(k int) (T, T, T) { k1 := T(k + 1); return -1 / k1, (T(2*k+1) + alpha) / k1, (T(k) + alpha) / k1 }
}

func familyValue[T Float](n int, x T, f Family[T], c coefFunc[T]) (T, error) {
	if e := cmp.Or(checkOrder("n", n), f.Check(), checkFinite("x", x)); e != nil {
		return 0, e
	}
	return value(n, x, c), nil
}

func familyDerivative[T Float](n int, x T, f Family[T], c coefFunc[T]) (val, deriv T, err error) {
	if e := cmp.Or(checkOrder("n", n), f.Check(), checkFinite("x", x)); e != nil {
		return 0, 0, e
	}
	p, d := valueAndDerivative(n, x, c)
	return p, d, nil
}

func familyFill[T Float](x T, out []T, f Family[T], c coefFunc[T]) error {
	if e := cmp.Or(checkSlice("out", len(out), 1), f.Check(), checkFinite("x", x)); e != nil {
		return e
	}
	fill(x, out, c)
	return nil
}

// LaguerreL returns L_n(x), accepting every finite x.
func LaguerreL[T Float](n int, x T) (T, error) { return checkedValue(n, x, coefL(T(0))) }

// LaguerreLWithDerivative returns L_n(x) and its derivative.
func LaguerreLWithDerivative[T Float](n int, x T) (val, deriv T, err error) {
	return checkedDerivative(n, x, coefL(T(0)))
}

// LaguerreLAll fills L_k(x); an error leaves out unchanged.
func LaguerreLAll[T Float](x T, out []T) error { return checkedFill(x, out, coefL(T(0))) }

// GenLaguerreL returns L_n^(alpha)(x), requiring finite alpha > -1.
func GenLaguerreL[T Float](n int, alpha, x T) (T, error) {
	return familyValue(n, x, Laguerre(alpha), coefL(alpha))
}

// GenLaguerreLWithDerivative returns L_n^(alpha)(x) and its derivative.
func GenLaguerreLWithDerivative[T Float](n int, alpha, x T) (val, deriv T, err error) {
	return familyDerivative(n, x, Laguerre(alpha), coefL(alpha))
}

// GenLaguerreLAll fills L_k^(alpha)(x); an error leaves out unchanged.
func GenLaguerreLAll[T Float](alpha, x T, out []T) error {
	return familyFill(x, out, Laguerre(alpha), coefL(alpha))
}
