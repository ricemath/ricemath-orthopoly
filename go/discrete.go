package orthopoly

// checkDiscrete validates the arguments of Stieltjes and Lanczos in the order of the Rust
// functions, before any slice is written.
func checkDiscrete[T Float](nodes, weights, alpha, beta, work []T) error {
	if err := checkSlice("nodes", len(nodes), 0); err != nil {
		return err
	}
	if err := checkLen("weights", len(weights), len(nodes)); err != nil {
		return err
	}
	if err := checkLen("beta", len(beta), len(alpha)); err != nil {
		return err
	}
	if len(alpha) == 0 || len(alpha) > len(nodes) {
		return &LengthMismatchError{"alpha", len(nodes), len(alpha)}
	}
	if err := checkLen("work", len(work), 2*len(nodes)); err != nil {
		return err
	}
	for _, w := range weights {
		if err := checkAbove("weights", w, 0, "must be finite and positive"); err != nil {
			return err
		}
	}
	for _, x := range nodes {
		if err := checkFinite("nodes", x); err != nil {
			return err
		}
	}
	return nil
}

// Stieltjes computes monic recurrence coefficients of a finite discrete measure by the
// discrete Stieltjes procedure in orthonormal form; beta[0] is the total mass. The length of
// alpha is the number of coefficients, 1..len(nodes); beta has the same length and work has
// 2*len(nodes) entries. Input errors precede all writes; a NoConvergence error may leave
// partial output. Nothing is allocated.
func Stieltjes[T Float](nodes, weights, alpha, beta, work []T) error {
	if err := checkDiscrete(nodes, weights, alpha, beta, work); err != nil {
		return err
	}
	n := len(nodes)
	var mass T
	for _, w := range weights {
		mass += w
	}
	previous, current := work[:n], work[n:]
	clear(previous)
	for i := range current {
		current[i] = 1 / sqrt(mass)
	}
	beta[0] = mass
	var coupling T
	for k := range alpha {
		var mean T
		for i := range nodes {
			mean += T(weights[i] * nodes[i] * current[i] * current[i])
		}
		alpha[k] = mean
		if k+1 == len(alpha) {
			break
		}
		var norm T
		for i := range nodes {
			residual := T((nodes[i]-mean)*current[i]) - T(coupling*previous[i])
			previous[i] = residual
			norm += T(weights[i] * residual * residual)
		}
		if checkAbove("norm", norm, 0, "positive") != nil {
			return &NoConvergenceError{"discrete Stieltjes residual has no positive finite norm"}
		}
		beta[k+1], coupling = norm, sqrt(norm)
		for i := range nodes {
			previous[i], current[i] = current[i], previous[i]/coupling
		}
	}
	return nil
}

// Lanczos computes monic coefficients by Lanczos reconstruction: each node is inserted into
// the Jacobi matrix, and Givens rotations chase the bulge down the matrix. The slices follow
// the rules of Stieltjes; input errors precede all writes. Nothing is allocated.
func Lanczos[T Float](nodes, weights, alpha, beta, work []T) error {
	if err := checkDiscrete(nodes, weights, alpha, beta, work); err != nil {
		return err
	}
	diagonal, off := work[:len(nodes)], work[len(nodes):]
	diagonal[0] = nodes[0]
	clear(off)
	mass := weights[0]
	for m := 1; m < len(nodes); m++ {
		copy(diagonal[1:m+1], diagonal[:m])
		copy(off[1:m+1], off[:m])
		diagonal[0], off[0] = nodes[m], 0
		root := hypotT(sqrt(weights[m]), sqrt(mass))
		c, s := sqrt(weights[m])/root, sqrt(mass)/root
		mass += weights[m]
		for j := 0; j < m; j++ {
			rotate(diagonal, off, j, c, s)
			if j+1 < m {
				c, s = chase(off, j, c, s)
			}
		}
	}
	copy(alpha, diagonal)
	beta[0] = mass
	for k := 1; k < len(beta); k++ {
		beta[k] = T(off[k-1] * off[k-1])
	}
	return nil
}

// rotate applies the rotation (c, s) to the 2 by 2 block at j; no product is fused with a sum.
func rotate[T Float](diagonal, off []T, j int, c, s T) {
	a, b, t := diagonal[j], diagonal[j+1], off[j]
	cc, ss, cs := c*c, s*s, c*s
	diagonal[j] = T(cc*a) + T(2*cs*t) + T(ss*b)
	diagonal[j+1] = T(ss*a) - T(2*cs*t) + T(cc*b)
	off[j] = T(cs*(b-a)) + T((cc-ss)*t)
}

// chase moves the bulge of off[j+1] and returns the next rotation.
func chase[T Float](off []T, j int, c, s T) (nextC, nextS T) {
	bulge := s * off[j+1]
	off[j+1] = c * off[j+1]
	radius := hypotT(off[j], bulge)
	if radius == 0 {
		off[j] = radius
		return 1, 0
	}
	c, s = off[j]/radius, bulge/radius
	off[j] = radius
	return c, s
}
