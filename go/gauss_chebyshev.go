package orthopoly

import "math"

// GaussChebyshevT fills the rule for weight 1/sqrt(1-x*x) on [-1,1].
// Nodes are cos(pi*(i+1/2)/n), with weights pi/n; errors leave outputs unchanged.
func GaussChebyshevT[T Float](nodes, weights []T) error {
	return chebyshevRule(nodes, weights, false)
}

// GaussChebyshevU fills the rule for weight sqrt(1-x*x) on [-1,1].
// Nodes are cos(pi*(i+1)/(n+1)), with weights pi*sin(angle)^2/(n+1).
// Errors leave both output slices unchanged.
func GaussChebyshevU[T Float](nodes, weights []T) error {
	return chebyshevRule(nodes, weights, true)
}

func chebyshevRule[T Float](nodes, weights []T, second bool) error {
	if err := checkRule(nodes, weights); err != nil {
		return err
	}
	n, denom, offset := len(nodes), T(len(nodes)), T(0.5)
	if second {
		denom, offset = T(n+1), 1
	}
	for i := 0; i < (n+1)/2; i++ {
		theta := T(T(math.Pi)*T(T(i)+offset)) / denom
		x, w := T(0), T(math.Pi)/denom
		if i != n-1-i {
			x = cos(theta)
		}
		if second {
			s := sin(theta)
			w = T(w*s) * s
		}
		nodes[i], nodes[n-1-i], weights[i], weights[n-1-i] = -x, x, w, w
	}
	return nil
}
