package orthopoly

// Uncertain forms of the in-scope plain functions: one table, one rule for each.

// ChebyshevTU is the uncertain form of ChebyshevT: one Measured for each real input, in the plain order.
// The value has the bits of the plain result at float64; the deviation uses the exact gradient.
func ChebyshevTU(n int, x Measured) (Uncertain, error) {
	return withCoef(&ufnX, coefChebT).u(n, p1(n, ChebyshevT[float64]), x)
}

// ChebyshevTPropagate is the slice form of ChebyshevTU: values and standard deviations in input order and an
// optional correlation matrix (nil is the identity). It also returns the full gradient.
func ChebyshevTPropagate(n int, values, stdDevs []float64, corr [][]float64) (Propagated, error) {
	return withCoef(&ufnX, coefChebT).prop(n, p1(n, ChebyshevT[float64]), values, stdDevs, corr)
}

// ChebyshevTWithDerivativeU is the uncertain form of ChebyshevTWithDerivative: one Measured for each real input, in the plain order.
// The value has the bits of the plain result at float64; the deviation uses the exact gradient.
func ChebyshevTWithDerivativeU(n int, x Measured) (ValueDerivative, error) {
	return withCoef(&ufnX, coefChebT).up(n, p1d(n, ChebyshevTWithDerivative[float64]), x)
}

// ChebyshevTWithDerivativePropagate is the slice form of ChebyshevTWithDerivativeU: values and standard deviations in input order and an
// optional correlation matrix (nil is the identity). It also returns the full gradient.
func ChebyshevTWithDerivativePropagate(n int, values, stdDevs []float64, corr [][]float64) (PropagatedPair, error) {
	return withCoef(&ufnX, coefChebT).propPair(n, p1d(n, ChebyshevTWithDerivative[float64]), values, stdDevs, corr)
}

// ChebyshevUU is the uncertain form of ChebyshevU: one Measured for each real input, in the plain order.
// The value has the bits of the plain result at float64; the deviation uses the exact gradient.
func ChebyshevUU(n int, x Measured) (Uncertain, error) {
	return withCoef(&ufnX, coefChebU).u(n, p1(n, ChebyshevU[float64]), x)
}

// ChebyshevUPropagate is the slice form of ChebyshevUU: values and standard deviations in input order and an
// optional correlation matrix (nil is the identity). It also returns the full gradient.
func ChebyshevUPropagate(n int, values, stdDevs []float64, corr [][]float64) (Propagated, error) {
	return withCoef(&ufnX, coefChebU).prop(n, p1(n, ChebyshevU[float64]), values, stdDevs, corr)
}

// ChebyshevUWithDerivativeU is the uncertain form of ChebyshevUWithDerivative: one Measured for each real input, in the plain order.
// The value has the bits of the plain result at float64; the deviation uses the exact gradient.
func ChebyshevUWithDerivativeU(n int, x Measured) (ValueDerivative, error) {
	return withCoef(&ufnX, coefChebU).up(n, p1d(n, ChebyshevUWithDerivative[float64]), x)
}

// ChebyshevUWithDerivativePropagate is the slice form of ChebyshevUWithDerivativeU: values and standard deviations in input order and an
// optional correlation matrix (nil is the identity). It also returns the full gradient.
func ChebyshevUWithDerivativePropagate(n int, values, stdDevs []float64, corr [][]float64) (PropagatedPair, error) {
	return withCoef(&ufnX, coefChebU).propPair(n, p1d(n, ChebyshevUWithDerivative[float64]), values, stdDevs, corr)
}

// GegenbauerCU is the uncertain form of GegenbauerC: one Measured for each real input, in the plain order.
// The value has the bits of the plain result at float64; the deviation uses the exact gradient.
func GegenbauerCU(n int, lambda, x Measured) (Uncertain, error) {
	return withCoef(&ufnGeg, coefGegenbauer).u(n, p2(n, GegenbauerC[float64]), lambda, x)
}

// GegenbauerCPropagate is the slice form of GegenbauerCU: values and standard deviations in input order and an
// optional correlation matrix (nil is the identity). It also returns the full gradient.
func GegenbauerCPropagate(n int, values, stdDevs []float64, corr [][]float64) (Propagated, error) {
	return withCoef(&ufnGeg, coefGegenbauer).prop(n, p2(n, GegenbauerC[float64]), values, stdDevs, corr)
}

// GegenbauerCWithDerivativeU is the uncertain form of GegenbauerCWithDerivative: one Measured for each real input, in the plain order.
// The value has the bits of the plain result at float64; the deviation uses the exact gradient.
func GegenbauerCWithDerivativeU(n int, lambda, x Measured) (ValueDerivative, error) {
	return withCoef(&ufnGeg, coefGegenbauer).up(n, p2d(n, GegenbauerCWithDerivative[float64]), lambda, x)
}

// GegenbauerCWithDerivativePropagate is the slice form of GegenbauerCWithDerivativeU: values and standard deviations in input order and an
// optional correlation matrix (nil is the identity). It also returns the full gradient.
func GegenbauerCWithDerivativePropagate(n int, values, stdDevs []float64, corr [][]float64) (PropagatedPair, error) {
	return withCoef(&ufnGeg, coefGegenbauer).propPair(n, p2d(n, GegenbauerCWithDerivative[float64]), values, stdDevs, corr)
}

// HermiteHU is the uncertain form of HermiteH: one Measured for each real input, in the plain order.
// The value has the bits of the plain result at float64; the deviation uses the exact gradient.
func HermiteHU(n int, x Measured) (Uncertain, error) {
	return withCoef(&ufnX, coefHermiteH).u(n, p1(n, HermiteH[float64]), x)
}

// HermiteHPropagate is the slice form of HermiteHU: values and standard deviations in input order and an
// optional correlation matrix (nil is the identity). It also returns the full gradient.
func HermiteHPropagate(n int, values, stdDevs []float64, corr [][]float64) (Propagated, error) {
	return withCoef(&ufnX, coefHermiteH).prop(n, p1(n, HermiteH[float64]), values, stdDevs, corr)
}

// HermiteHWithDerivativeU is the uncertain form of HermiteHWithDerivative: one Measured for each real input, in the plain order.
// The value has the bits of the plain result at float64; the deviation uses the exact gradient.
func HermiteHWithDerivativeU(n int, x Measured) (ValueDerivative, error) {
	return withCoef(&ufnX, coefHermiteH).up(n, p1d(n, HermiteHWithDerivative[float64]), x)
}

// HermiteHWithDerivativePropagate is the slice form of HermiteHWithDerivativeU: values and standard deviations in input order and an
// optional correlation matrix (nil is the identity). It also returns the full gradient.
func HermiteHWithDerivativePropagate(n int, values, stdDevs []float64, corr [][]float64) (PropagatedPair, error) {
	return withCoef(&ufnX, coefHermiteH).propPair(n, p1d(n, HermiteHWithDerivative[float64]), values, stdDevs, corr)
}

// HermiteHeU is the uncertain form of HermiteHe: one Measured for each real input, in the plain order.
// The value has the bits of the plain result at float64; the deviation uses the exact gradient.
func HermiteHeU(n int, x Measured) (Uncertain, error) {
	return withCoef(&ufnX, coefHermiteHe).u(n, p1(n, HermiteHe[float64]), x)
}

// HermiteHePropagate is the slice form of HermiteHeU: values and standard deviations in input order and an
// optional correlation matrix (nil is the identity). It also returns the full gradient.
func HermiteHePropagate(n int, values, stdDevs []float64, corr [][]float64) (Propagated, error) {
	return withCoef(&ufnX, coefHermiteHe).prop(n, p1(n, HermiteHe[float64]), values, stdDevs, corr)
}

// HermiteHeWithDerivativeU is the uncertain form of HermiteHeWithDerivative: one Measured for each real input, in the plain order.
// The value has the bits of the plain result at float64; the deviation uses the exact gradient.
func HermiteHeWithDerivativeU(n int, x Measured) (ValueDerivative, error) {
	return withCoef(&ufnX, coefHermiteHe).up(n, p1d(n, HermiteHeWithDerivative[float64]), x)
}

// HermiteHeWithDerivativePropagate is the slice form of HermiteHeWithDerivativeU: values and standard deviations in input order and an
// optional correlation matrix (nil is the identity). It also returns the full gradient.
func HermiteHeWithDerivativePropagate(n int, values, stdDevs []float64, corr [][]float64) (PropagatedPair, error) {
	return withCoef(&ufnX, coefHermiteHe).propPair(n, p1d(n, HermiteHeWithDerivative[float64]), values, stdDevs, corr)
}

// JacobiPU is the uncertain form of JacobiP: one Measured for each real input, in the plain order.
// The value has the bits of the plain result at float64; the deviation uses the exact gradient.
func JacobiPU(n int, alpha, beta, x Measured) (Uncertain, error) {
	return withCoef(&ufnJacobi, coefJacobi).u(n, p3(n, JacobiP[float64]), alpha, beta, x)
}

// JacobiPPropagate is the slice form of JacobiPU: values and standard deviations in input order and an
// optional correlation matrix (nil is the identity). It also returns the full gradient.
func JacobiPPropagate(n int, values, stdDevs []float64, corr [][]float64) (Propagated, error) {
	return withCoef(&ufnJacobi, coefJacobi).prop(n, p3(n, JacobiP[float64]), values, stdDevs, corr)
}

// JacobiPWithDerivativeU is the uncertain form of JacobiPWithDerivative: one Measured for each real input, in the plain order.
// The value has the bits of the plain result at float64; the deviation uses the exact gradient.
func JacobiPWithDerivativeU(n int, alpha, beta, x Measured) (ValueDerivative, error) {
	return withCoef(&ufnJacobi, coefJacobi).up(n, p3d(n, JacobiPWithDerivative[float64]), alpha, beta, x)
}

// JacobiPWithDerivativePropagate is the slice form of JacobiPWithDerivativeU: values and standard deviations in input order and an
// optional correlation matrix (nil is the identity). It also returns the full gradient.
func JacobiPWithDerivativePropagate(n int, values, stdDevs []float64, corr [][]float64) (PropagatedPair, error) {
	return withCoef(&ufnJacobi, coefJacobi).propPair(n, p3d(n, JacobiPWithDerivative[float64]), values, stdDevs, corr)
}

// LaguerreLU is the uncertain form of LaguerreL: one Measured for each real input, in the plain order.
// The value has the bits of the plain result at float64; the deviation uses the exact gradient.
func LaguerreLU(n int, x Measured) (Uncertain, error) {
	return withCoef(&ufnX, coefLaguerre).u(n, p1(n, LaguerreL[float64]), x)
}

// LaguerreLPropagate is the slice form of LaguerreLU: values and standard deviations in input order and an
// optional correlation matrix (nil is the identity). It also returns the full gradient.
func LaguerreLPropagate(n int, values, stdDevs []float64, corr [][]float64) (Propagated, error) {
	return withCoef(&ufnX, coefLaguerre).prop(n, p1(n, LaguerreL[float64]), values, stdDevs, corr)
}

// LaguerreLWithDerivativeU is the uncertain form of LaguerreLWithDerivative: one Measured for each real input, in the plain order.
// The value has the bits of the plain result at float64; the deviation uses the exact gradient.
func LaguerreLWithDerivativeU(n int, x Measured) (ValueDerivative, error) {
	return withCoef(&ufnX, coefLaguerre).up(n, p1d(n, LaguerreLWithDerivative[float64]), x)
}

// LaguerreLWithDerivativePropagate is the slice form of LaguerreLWithDerivativeU: values and standard deviations in input order and an
// optional correlation matrix (nil is the identity). It also returns the full gradient.
func LaguerreLWithDerivativePropagate(n int, values, stdDevs []float64, corr [][]float64) (PropagatedPair, error) {
	return withCoef(&ufnX, coefLaguerre).propPair(n, p1d(n, LaguerreLWithDerivative[float64]), values, stdDevs, corr)
}

// GenLaguerreLU is the uncertain form of GenLaguerreL: one Measured for each real input, in the plain order.
// The value has the bits of the plain result at float64; the deviation uses the exact gradient.
func GenLaguerreLU(n int, alpha, x Measured) (Uncertain, error) {
	return withCoef(&ufnAlpha, coefGenLaguerre).u(n, p2(n, GenLaguerreL[float64]), alpha, x)
}

// GenLaguerreLPropagate is the slice form of GenLaguerreLU: values and standard deviations in input order and an
// optional correlation matrix (nil is the identity). It also returns the full gradient.
func GenLaguerreLPropagate(n int, values, stdDevs []float64, corr [][]float64) (Propagated, error) {
	return withCoef(&ufnAlpha, coefGenLaguerre).prop(n, p2(n, GenLaguerreL[float64]), values, stdDevs, corr)
}

// GenLaguerreLWithDerivativeU is the uncertain form of GenLaguerreLWithDerivative: one Measured for each real input, in the plain order.
// The value has the bits of the plain result at float64; the deviation uses the exact gradient.
func GenLaguerreLWithDerivativeU(n int, alpha, x Measured) (ValueDerivative, error) {
	return withCoef(&ufnAlpha, coefGenLaguerre).up(n, p2d(n, GenLaguerreLWithDerivative[float64]), alpha, x)
}

// GenLaguerreLWithDerivativePropagate is the slice form of GenLaguerreLWithDerivativeU: values and standard deviations in input order and an
// optional correlation matrix (nil is the identity). It also returns the full gradient.
func GenLaguerreLWithDerivativePropagate(n int, values, stdDevs []float64, corr [][]float64) (PropagatedPair, error) {
	return withCoef(&ufnAlpha, coefGenLaguerre).propPair(n, p2d(n, GenLaguerreLWithDerivative[float64]), values, stdDevs, corr)
}

// LegendrePU is the uncertain form of LegendreP: one Measured for each real input, in the plain order.
// The value has the bits of the plain result at float64; the deviation uses the exact gradient.
func LegendrePU(n int, x Measured) (Uncertain, error) {
	return withCoef(&ufnX, coefLegendre).u(n, p1(n, LegendreP[float64]), x)
}

// LegendrePPropagate is the slice form of LegendrePU: values and standard deviations in input order and an
// optional correlation matrix (nil is the identity). It also returns the full gradient.
func LegendrePPropagate(n int, values, stdDevs []float64, corr [][]float64) (Propagated, error) {
	return withCoef(&ufnX, coefLegendre).prop(n, p1(n, LegendreP[float64]), values, stdDevs, corr)
}

// LegendrePWithDerivativeU is the uncertain form of LegendrePWithDerivative: one Measured for each real input, in the plain order.
// The value has the bits of the plain result at float64; the deviation uses the exact gradient.
func LegendrePWithDerivativeU(n int, x Measured) (ValueDerivative, error) {
	return withCoef(&ufnX, coefLegendre).up(n, p1d(n, LegendrePWithDerivative[float64]), x)
}

// LegendrePWithDerivativePropagate is the slice form of LegendrePWithDerivativeU: values and standard deviations in input order and an
// optional correlation matrix (nil is the identity). It also returns the full gradient.
func LegendrePWithDerivativePropagate(n int, values, stdDevs []float64, corr [][]float64) (PropagatedPair, error) {
	return withCoef(&ufnX, coefLegendre).propPair(n, p1d(n, LegendrePWithDerivative[float64]), values, stdDevs, corr)
}
