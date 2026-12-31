package orthopoly

import "math"

// Normalisation selects the scale of a Zernike term: unit peak value or unit mean square.
type Normalisation int

// Normalisation values.
const (
	NormUnit Normalisation = iota
	NormOrthonormal
)

// IndexOrder selects the single-index order of Zernike terms: OSA/ANSI (from 0) or Noll (from 1).
type IndexOrder int

// IndexOrder values. The coefficient slices of a wavefront start at index 0 in both orders.
const (
	OrderOsa IndexOrder = iota
	OrderNoll
)

func zBad(name, reason string) error { return &InvalidInputError{name, reason} }

func iabs(m int) int {
	if m < 0 {
		return -m
	}
	return m
}

func zCheckNM(n, m int) (int, error) {
	if err := checkOrder("n", n); err != nil {
		return 0, err
	}
	a := iabs(m)
	if a > n {
		return 0, zBad("m", "|m| must be at most n")
	}
	if (n-a)%2 != 0 {
		return 0, zBad("m", "n - |m| must be even")
	}
	return a, nil
}

func zNormFactor[T Float](n, a int, norm Normalisation) T {
	if norm == NormUnit {
		return 1
	}
	k := T(2)
	if a == 0 {
		k = 1
	}
	return sqrt(T(k * T(n+1)))
}

func zPowu[T Float](base T, e int) T {
	b, r := base, T(1)
	for ; e > 0; e >>= 1 {
		if e&1 == 1 {
			r = T(r * b)
		}
		b = T(b * b)
	}
	return r
}

func zSignPow[T Float](k int) T {
	if k%2 == 0 {
		return 1
	}
	return -1
}

func zRadialPair[T Float](n, a int, rho T) (val, deriv T, err error) {
	k := (n - a) / 2
	x := 1 - T(T(2*rho)*rho)
	p, dp, err := JacobiPWithDerivative(k, T(a), 0, x)
	if err != nil {
		return 0, 0, err
	}
	sg := zSignPow[T](k)
	lead := T(0)
	if a != 0 {
		lead = T(T(T(a)*zPowu(rho, a-1)) * p)
	}
	d := T(sg * (lead - T(4*zPowu(rho, a+1))*dp))
	return T(T(sg*zPowu(rho, a)) * p), d, nil
}

func zCheckRho[T Float](rho T) error {
	if err := checkFinite("rho", rho); err != nil {
		return err
	}
	if rho < 0 || rho > 1 {
		return zBad("rho", "must be in [0, 1]")
	}
	return nil
}

func zCheckDisc[T Float](x, y T) error {
	if err := checkFinite("x", x); err != nil {
		return err
	}
	if err := checkFinite("y", y); err != nil {
		return err
	}
	if hypotT(x, y) > 1 {
		return zBad("x", "the point (x, y) must be in the unit disc")
	}
	return nil
}

// ZernikeRadial returns the radial polynomial R_n^m(rho); m and -m give the same value.
func ZernikeRadial[T Float](n, m int, rho T) (T, error) {
	a, err := zCheckNM(n, m)
	if err != nil {
		return 0, err
	}
	if err = zCheckRho(rho); err != nil {
		return 0, err
	}
	k := (n - a) / 2
	p, err := JacobiP(k, T(a), 0, 1-T(T(2*rho)*rho))
	if err != nil {
		return 0, err
	}
	return T(T(zSignPow[T](k)*zPowu(rho, a)) * p), nil
}

// ZernikeRadialWithDerivative returns R_n^m(rho) and its derivative in rho.
func ZernikeRadialWithDerivative[T Float](n, m int, rho T) (val, deriv T, err error) {
	a, err := zCheckNM(n, m)
	if err != nil {
		return 0, 0, err
	}
	if err = zCheckRho(rho); err != nil {
		return 0, 0, err
	}
	return zRadialPair(n, a, rho)
}

// Zernike returns the term of degree n and order m at (rho, theta): cos for m > 0, sin for m < 0.
func Zernike[T Float](n, m int, rho, theta T, norm Normalisation) (T, error) {
	a, err := zCheckNM(n, m)
	if err != nil {
		return 0, err
	}
	if err = zCheckRho(rho); err != nil {
		return 0, err
	}
	if err = checkFinite("theta", theta); err != nil {
		return 0, err
	}
	rad, err := ZernikeRadial(n, m, rho)
	if err != nil {
		return 0, err
	}
	r := T(rad * zNormFactor[T](n, a, norm))
	if m == 0 {
		return r, nil
	}
	arg := T(T(a) * theta)
	if m > 0 {
		return T(r * cos(arg)), nil
	}
	return T(r * sin(arg)), nil
}

// ZernikeWithGradient returns the term at the point (x, y) of the unit disc and its x, y derivatives.
func ZernikeWithGradient[T Float](n, m int, x, y T, norm Normalisation) (z, zx, zy T, err error) {
	a, err := zCheckNM(n, m)
	if err != nil {
		return 0, 0, 0, err
	}
	if err = zCheckDisc(x, y); err != nil {
		return 0, 0, 0, err
	}
	z, zx, zy = zTermXY(n, m, a, x, y, norm)
	return z, zx, zy, nil
}

func zTermXY[T Float](n, m, a int, x, y T, norm Normalisation) (z, zx, zy T) {
	k := (n - a) / 2
	s := T(x*x) + T(y*y)
	u := 1 - T(2*s)
	p, dp, _ := JacobiPWithDerivative(k, T(a), 0, u)
	sg := zSignPow[T](k)
	bigS := T(sg * p)
	ds := T(T(-2*sg) * dp)
	cr, ci := T(1), T(0)
	for range a - 1 {
		cr, ci = T(T(cr*x)-T(ci*y)), T(T(cr*y)+T(ci*x))
	}
	dr, di := T(1), T(0)
	if a != 0 {
		dr, di = T(T(cr*x)-T(ci*y)), T(T(cr*y)+T(ci*x))
	}
	fa := T(a)
	c, cx, cy := T(1), T(0), T(0)
	switch {
	case a == 0:
	case m > 0:
		c, cx, cy = dr, T(fa*cr), T(-fa*ci)
	default:
		c, cx, cy = di, T(fa*ci), T(fa*cr)
	}
	nf := zNormFactor[T](n, a, norm)
	z = T(T(nf*bigS) * c)
	zx = T(nf * (T(T(T(ds*2)*x)*c) + T(bigS*cx)))
	zy = T(nf * (T(T(T(ds*2)*y)*c) + T(bigS*cy)))
	return z, zx, zy
}

func zBlockOf(j int) int {
	r := int((math.Sqrt(8*float64(j)+1) - 1) / 2)
	for r*(r+1)/2 > j {
		r--
	}
	for (r+1)*(r+2)/2 <= j {
		r++
	}
	return r
}

func zLimitN(n int) (int, error) {
	if err := checkOrder("j", n); err != nil {
		return 0, err
	}
	return n, nil
}

// ZernikeOsaToNm converts an OSA/ANSI index j (from 0) to the degree n and the order m.
func ZernikeOsaToNm(j int) (n, m int, err error) {
	if j < 0 {
		return 0, 0, zBad("j", "must be non-negative")
	}
	n, err = zLimitN(zBlockOf(j))
	if err != nil {
		return 0, 0, err
	}
	return n, 2*j - n*(n+2), nil
}

// ZernikeNmToOsa converts the degree n and the order m to the OSA/ANSI index (from 0).
func ZernikeNmToOsa(n, m int) (int, error) {
	if _, err := zCheckNM(n, m); err != nil {
		return 0, err
	}
	return (n*(n+2) + m) / 2, nil
}

// ZernikeNollToNm converts a Noll index j (from 1) to the degree n and the order m.
func ZernikeNollToNm(j int) (n, m int, err error) {
	if j <= 0 {
		return 0, 0, zBad("j", "the Noll index starts at 1")
	}
	p0 := j - 1
	n, err = zLimitN(zBlockOf(p0))
	if err != nil {
		return 0, 0, err
	}
	p := p0 - n*(n+1)/2
	a := 2*(p/2) + 1
	if n%2 == 0 {
		a = 2 * ((p + 1) / 2)
	}
	if a == 0 || j%2 == 0 {
		return n, a, nil
	}
	return n, -a, nil
}

// ZernikeNmToNoll converts the degree n and the order m to the Noll index (from 1).
func ZernikeNmToNoll(n, m int) (int, error) {
	a, err := zCheckNM(n, m)
	if err != nil {
		return 0, err
	}
	base := n * (n + 1) / 2
	if a == 0 {
		return base + 1, nil
	}
	first := base + a
	if (first%2 == 0) == (m > 0) {
		return first, nil
	}
	return first + 1, nil
}

func zTermNM(order IndexOrder, i int) (n, m int, err error) {
	if order == OrderOsa {
		return ZernikeOsaToNm(i)
	}
	return ZernikeNollToNm(i + 1)
}

func zCheckCoeffs[T Float](coeffs []T) error {
	if err := checkSlice("coeffs", len(coeffs), 0); err != nil {
		return err
	}
	for _, c := range coeffs {
		if !finite(c) {
			return zBad("coeffs", "must be finite")
		}
	}
	return nil
}

// ZernikeWavefront returns the sum of coeffs[i] times term i at (rho, theta).
func ZernikeWavefront[T Float](coeffs []T, order IndexOrder, norm Normalisation, rho, theta T) (T, error) {
	if err := zCheckCoeffs(coeffs); err != nil {
		return 0, err
	}
	if err := zCheckRho(rho); err != nil {
		return 0, err
	}
	if err := checkFinite("theta", theta); err != nil {
		return 0, err
	}
	w := T(0)
	for i, c := range coeffs {
		n, m, err := zTermNM(order, i)
		if err != nil {
			return 0, err
		}
		z, err := Zernike(n, m, rho, theta, norm)
		if err != nil {
			return 0, err
		}
		w = T(w + T(c*z))
	}
	return w, nil
}

// ZernikeWavefrontWithGradient returns the wavefront at (x, y) and its x, y derivatives.
func ZernikeWavefrontWithGradient[T Float](coeffs []T, order IndexOrder, norm Normalisation, x, y T) (w, wx, wy T, err error) {
	if err = zCheckCoeffs(coeffs); err != nil {
		return 0, 0, 0, err
	}
	if err = zCheckDisc(x, y); err != nil {
		return 0, 0, 0, err
	}
	for i, c := range coeffs {
		n, m, err := zTermNM(order, i)
		if err != nil {
			return 0, 0, 0, err
		}
		z, zx, zy := zTermXY(n, m, iabs(m), x, y, norm)
		w, wx, wy = T(w+T(c*z)), T(wx+T(c*zx)), T(wy+T(c*zy))
	}
	return w, wx, wy, nil
}

// ZernikeFitWorkLen returns the length of the work slice that ZernikeFit needs for ncoeffs terms.
func ZernikeFitWorkLen(ncoeffs int) int { return (ncoeffs + 1) * (ncoeffs + 1) }

// ZernikeFit finds the least-squares coefficients of the points (xs, ys, values) by Givens rotations.
func ZernikeFit[T Float](order IndexOrder, norm Normalisation, xs, ys, values, coeffs, work []T) error {
	nc := len(coeffs)
	if err := checkSlice("coeffs", nc, 0); err != nil {
		return err
	}
	if err := checkSlice("xs", len(xs), 0); err != nil {
		return err
	}
	if err := checkLen("ys", len(ys), len(xs)); err != nil {
		return err
	}
	if err := checkLen("values", len(values), len(xs)); err != nil {
		return err
	}
	if len(work) < ZernikeFitWorkLen(nc) {
		return &LengthMismatchError{"work", ZernikeFitWorkLen(nc), len(work)}
	}
	if len(xs) < nc {
		return zBad("points", "fewer points than coefficients")
	}
	for i, x := range xs {
		if err := zCheckDisc(x, ys[i]); err != nil {
			return err
		}
		if !finite(values[i]) {
			return zBad("values", "must be finite")
		}
	}
	work = work[:ZernikeFitWorkLen(nc)]
	clear(work)
	return zFitSolve(order, norm, xs, ys, values, coeffs, work)
}

func zFitSolve[T Float](order IndexOrder, norm Normalisation, xs, ys, values, coeffs, work []T) error {
	nc := len(coeffs)
	r, d, row := work[:nc*nc], work[nc*nc:nc*nc+nc], work[nc*nc+nc:nc*nc+2*nc]
	for p, x := range xs {
		y := ys[p]
		for i := range row {
			n, m, err := zTermNM(order, i)
			if err != nil {
				return err
			}
			row[i], _, _ = zTermXY(n, m, iabs(m), x, y, norm)
		}
		b := values[p]
		for i := range nc {
			ai := row[i]
			if ai == 0 {
				continue
			}
			rr := r[i*nc : (i+1)*nc]
			h := hypotT(rr[i], ai)
			c, s := T(rr[i]/h), T(ai/h)
			rr[i] = h
			for j := i + 1; j < nc; j++ {
				pj, qj := rr[j], row[j]
				rr[j] = T(c*pj) + T(s*qj)
				row[j] = T(c*qj) - T(s*pj)
			}
			old := d[i]
			d[i] = T(c*old) + T(s*b)
			b = T(c*b) - T(s*old)
		}
	}
	scale := T(0)
	for i := range nc {
		scale = fmax(scale, fabs(r[i*nc+i]))
	}
	tol := T(T(scale*epsilon[T]()) * T(nc))
	for i := nc - 1; i >= 0; i-- {
		sum := d[i]
		for j := i + 1; j < nc; j++ {
			sum -= T(r[i*nc+j] * coeffs[j])
		}
		rii := r[i*nc+i]
		if fabs(rii) <= tol {
			return zBad("points", "the points do not fix the coefficients")
		}
		coeffs[i] = sum / rii
	}
	return nil
}

func zMeanSquare[T Float](coeffs []T, order IndexOrder, norm Normalisation, skipPiston bool) (T, error) {
	if err := zCheckCoeffs(coeffs); err != nil {
		return 0, err
	}
	sum := T(0)
	for i, c := range coeffs {
		n, m, err := zTermNM(order, i)
		if err != nil {
			return 0, err
		}
		if skipPiston && n == 0 {
			continue
		}
		w := T(1)
		if norm == NormUnit {
			k := T(2)
			if m == 0 {
				k = 1
			}
			w = 1 / T(k*T(n+1))
		}
		sum = T(sum + T(T(c*c)*w))
	}
	return sum, nil
}

// ZernikeRms returns the root mean square of the wavefront without the piston term.
func ZernikeRms[T Float](coeffs []T, order IndexOrder, norm Normalisation) (T, error) {
	v, err := zMeanSquare(coeffs, order, norm, true)
	return sqrt(v), err
}

// ZernikeRmsTotal returns the root mean square of the wavefront with the piston term.
func ZernikeRmsTotal[T Float](coeffs []T, order IndexOrder, norm Normalisation) (T, error) {
	v, err := zMeanSquare(coeffs, order, norm, false)
	return sqrt(v), err
}
