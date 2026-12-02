package orthopoly

// GaussHermite integrates exp(-x²) on the real line.
func GaussHermite[T Float](nodes, weights, work []T) error {
	return classicalRule(HermitePhysicists[T](), nodes, weights, work)
}

// GaussHermiteE integrates exp(-x²/2) on the real line.
func GaussHermiteE[T Float](nodes, weights, work []T) error {
	return classicalRule(HermiteProbabilists[T](), nodes, weights, work)
}

// GaussLaguerre integrates exp(-x) on [0, infinity).
func GaussLaguerre[T Float](nodes, weights, work []T) error {
	return GaussGenLaguerre(0, nodes, weights, work)
}

// GaussGenLaguerre integrates x^alpha exp(-x), for finite alpha > -1.
func GaussGenLaguerre[T Float](alpha T, nodes, weights, work []T) error {
	return classicalRule(Laguerre(alpha), nodes, weights, work)
}

// GaussGegenbauer integrates (1-x²)^(lambda-1/2) on [-1,1], for finite
// lambda > -1/2, lambda != 0.
func GaussGegenbauer[T Float](lambda T, nodes, weights, work []T) error {
	return classicalRule(Gegenbauer(lambda), nodes, weights, work)
}

// GaussJacobi integrates (1-x)^alpha (1+x)^beta on [-1,1], with finite
// alpha, beta > -1. All classical rules require three equal slices of length
// 1..MaxOrder, return sorted nodes, and allocate nothing. Slice and parameter
// errors preserve outputs; computation errors may leave partial output.
func GaussJacobi[T Float](alpha, beta T, nodes, weights, work []T) error {
	return classicalRule(Jacobi(alpha, beta), nodes, weights, work)
}

func classicalLengths[T Float](nodes, weights, work []T) error {
	if err := checkSlice("nodes", len(nodes), 0); err != nil {
		return err
	}
	if err := checkLen("weights", len(weights), len(nodes)); err != nil {
		return err
	}
	return checkLen("work", len(work), len(nodes))
}

func classicalRule[T Float](family Family[T], nodes, weights, work []T) error {
	if err := classicalLengths(nodes, weights, work); err != nil {
		return err
	}
	if err := RecurrenceTable(family, nodes, weights); err != nil {
		return err
	}
	for _, a := range nodes {
		if err := checkFinite("alpha", a); err != nil {
			return err
		}
	}
	for _, b := range weights {
		if err := checkAbove("beta", b, 0, "must be finite and positive"); err != nil {
			return err
		}
	}
	mass := weights[0]
	for k := 1; k < len(nodes); k++ {
		work[k-1] = sqrt(weights[k])
	}
	return gaussInPlace(nodes, weights, work, mass, func(k int) (T, T) { return recurrenceCoefficients(family, k) })
}
