package orthopoly

import "math"

// GaussLobattoLegendre fills the endpoint-inclusive rule, exact through degree 2n-3.
// Interior nodes are zeros of P'_(n-1); errors leave both slices unchanged.
func GaussLobattoLegendre[T Float](nodes, weights []T) error {
	return endpointRule(nodes, weights, true)
}

// GaussRadauLegendre fills the left endpoint rule, exact through degree 2n-2.
// Interior nodes are zeros of (P_(n-1)+P_n)/(1+x); errors leave outputs unchanged.
func GaussRadauLegendre[T Float](nodes, weights []T) error {
	return endpointRule(nodes, weights, false)
}

func endpointRule[T Float](nodes, weights []T, lobatto bool) error {
	if err := checkRule(nodes, weights); err != nil {
		return err
	}
	n := len(nodes)
	if lobatto && n == 1 {
		return &InvalidInputError{"nodes", "Lobatto needs at least two nodes"}
	}
	scale, end := T(n)*T(n), n
	if lobatto {
		scale, end = T(n)*T(n-1), (n+1)/2
	}
	for pass := 0; pass < 2; pass++ {
		for i := 1; i < end; i++ {
			x := -cos(T(T(math.Pi)*T(T(i)+T(0.25))) / T(n))
			if lobatto {
				x = -cos(T(T(math.Pi)*T(i)) / T(n-1))
				if 2*i == n-1 {
					x = 0
				}
			}
			x, err := endpointRoot(n, x, scale, lobatto)
			if err != nil {
				return err
			}
			p, err := LegendreP(n-1, x)
			if err != nil {
				return err
			}
			w := T(1-x) / (scale * p * p)
			if lobatto {
				w = T(2) / (scale * p * p)
			}
			if pass == 1 {
				nodes[i], weights[i] = x, w
				if lobatto {
					nodes[n-1-i], weights[n-1-i] = -x, w
				}
			}
		}
	}
	nodes[0], weights[0] = -1, T(2)/scale
	if lobatto {
		nodes[n-1], weights[n-1] = 1, weights[0]
	}
	return nil
}

func endpointRoot[T Float](n int, x, scale T, lobatto bool) (T, error) {
	for j := 0; j < 64; j++ {
		p, dp, err := LegendrePWithDerivative(n-1, x)
		if err != nil {
			return 0, err
		}
		var step T
		if lobatto {
			ddp := T(T(T(2*x)*dp)-T(scale*p)) / T(1-T(x*x))
			step = dp / ddp
		} else {
			pn, dpn, err := LegendrePWithDerivative(n, x)
			if err != nil {
				return 0, err
			}
			sum := T(p + pn)
			step = sum / T(T(dp+dpn)-sum/T(1+x))
		}
		next := x - step
		if checkFinite("node", next) != nil || fabs(next) >= 1 {
			break
		}
		x = next
		if fabs(step) <= T(4*epsilon[T]()) {
			return x, nil
		}
	}
	return 0, &NoConvergenceError{"endpoint node Newton iteration exceeded 64 steps"}
}
