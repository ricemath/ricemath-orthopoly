package orthopoly

import "math"

func checkRule[T Float](nodes, weights []T) error {
	if err := checkSlice("nodes", len(nodes), 0); err != nil {
		return err
	}
	return checkLen("weights", len(weights), len(nodes))
}

// GaussLegendre fills rising zeros of P_n and weights 2/((1-x*x)*P_n'(x)^2).
// Newton starts at cos(pi*(i+3/4)/(n+1/2)); errors leave both slices unchanged.
func GaussLegendre[T Float](nodes, weights []T) error {
	if err := checkRule(nodes, weights); err != nil {
		return err
	}
	n := len(nodes)
	// A first pass verifies convergence before any caller output is changed.
	for pass := 0; pass < 2; pass++ {
		for i := 0; i < (n+1)/2; i++ {
			x, converged := T(0), i == n-1-i
			if !converged {
				x = cos(T(T(math.Pi)*(T(i)+T(0.75))) / (T(n) + T(0.5)))
				for j := 0; j < 100; j++ {
					p, dp, err := LegendrePWithDerivative(n, x)
					if err != nil {
						return err
					}
					step := p / dp
					x -= step
					if fabs(step) <= T(2*epsilon[T]())*fabs(x) {
						converged = true
						break
					}
				}
			}
			if !converged {
				return &NoConvergenceError{"Gauss-Legendre Newton iteration exceeded 100 steps"}
			}
			_, dp, err := LegendrePWithDerivative(n, x)
			if err != nil {
				return err
			}
			w := T(2) / (T(1-T(x*x)) * dp * dp)
			if pass == 1 {
				nodes[i], nodes[n-1-i], weights[i], weights[n-1-i] = -x, x, w, w
			}
		}
	}
	return nil
}
