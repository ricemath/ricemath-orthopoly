package orthopoly

func coefC[T Float](lambda T) coefFunc[T] {
	return func(k int) (T, T, T) {
		j, next := T(k), T(k+1)
		return 2 * (j + lambda) / next, 0, (j + T(2*lambda) - 1) / next
	}
}

func coefJ[T Float](alpha, beta T) coefFunc[T] {
	return func(k int) (T, T, T) {
		sum := alpha + beta
		if k == 0 {
			return (sum + 2) / 2, (alpha - beta) / 2, 0
		}
		j := T(k)
		s := T(2*j) + sum
		den := T(2) * T(k+1) * (j + sum + 1)
		return (s + 1) * (s + 2) / den, (s + 1) * (T(alpha*alpha) - T(beta*beta)) / (den * s), 2 * (j + alpha) * (j + beta) * (s + 2) / (den * s)
	}
}

// GegenbauerC returns C_n^(lambda)(x), for finite lambda > -1/2 and != 0.
func GegenbauerC[T Float](n int, lambda, x T) (T, error) {
	return familyValue(n, x, Gegenbauer(lambda), coefC(lambda))
}

// GegenbauerCWithDerivative returns C_n^(lambda)(x) and its derivative.
func GegenbauerCWithDerivative[T Float](n int, lambda, x T) (T, T, error) {
	return familyDerivative(n, x, Gegenbauer(lambda), coefC(lambda))
}

// GegenbauerCAll fills C_k^(lambda)(x); an error leaves out unchanged.
func GegenbauerCAll[T Float](lambda, x T, out []T) error {
	return familyFill(x, out, Gegenbauer(lambda), coefC(lambda))
}

// JacobiP returns P_n^(alpha,beta)(x), for finite alpha, beta > -1.
func JacobiP[T Float](n int, alpha, beta, x T) (T, error) {
	return familyValue(n, x, Jacobi(alpha, beta), coefJ(alpha, beta))
}

// JacobiPWithDerivative returns P_n^(alpha,beta)(x) and its derivative.
func JacobiPWithDerivative[T Float](n int, alpha, beta, x T) (T, T, error) {
	return familyDerivative(n, x, Jacobi(alpha, beta), coefJ(alpha, beta))
}

// JacobiPAll fills P_k^(alpha,beta)(x); an error leaves out unchanged.
func JacobiPAll[T Float](alpha, beta, x T, out []T) error {
	return familyFill(x, out, Jacobi(alpha, beta), coefJ(alpha, beta))
}
