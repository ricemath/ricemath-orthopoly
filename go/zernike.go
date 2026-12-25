package orthopoly

import "math"

// Normalisation selects the scale of a Zernike term.
type Normalisation int

const (
	// Unit gives the radial polynomial the value 1 at the rim.
	Unit Normalisation = iota
	// Orthonormal gives each term mean square 1 on the disc (Noll).
	Orthonormal
)

// IndexOrder selects the numbering of the coefficients.
type IndexOrder int

const (
	// Osa numbers from 0: coefficient i is OSA index j = i.
	Osa IndexOrder = iota
	// Noll numbers from 1: coefficient i is Noll index j = i + 1.
	Noll
)

func absInt(m int) int {
	if m < 0 {
		return -m
	}
	return m
}

func checkNM(n, m int) (int, error) {
	if err := checkOrder("n", n); err != nil {
		return 0, err
	}
	a := absInt(m)
	if a > n {
		return 0, &InvalidInputError{"m", "|m| must be at most n"}
	}
	if (n-a)%2 != 0 {
		return 0, &InvalidInputError{"m", "n - |m| must be even"}
	}
	return a, nil
}

func normFactor[T Float](n, a int, norm Normalisation) T {
	if norm == Unit {
		return 1
	}
	k := T(2)
	if a == 0 {
		k = 1
	}
	return sqrt(k * (T(n) + 1))
}

func powu[T Float](base T, e int) T {
	b, r := base, T(1)
	for ; e > 0; e >>= 1 {
		if e&1 == 1 {
			r *= b
		}
		b *= b
	}
	return r
}

func signPow[T Float](k int) T {
	if k%2 == 0 {
		return 1
	}
	return -1
}

func radialPair[T Float](n, a int, rho T) (T, T, error) {
	k := (n - a) / 2
	x := 1 - 2*rho*rho
	p, dp, err := JacobiPWithDerivative(k, T(a), 0, x)
	if err != nil {
		return 0, 0, err
	}
	sg := signPow[T](k)
	lead := T(0)
	if a != 0 {
		lead = T(a) * powu(rho, a-1) * p
	}
	d := sg * (lead - T(4)*powu(rho, a+1)*dp)
	return sg * powu(rho, a) * p, d, nil
}

func checkRho[T Float](rho T) error {
	if err := checkFinite("rho", rho); err != nil {
		return err
	}
	if rho < 0 || rho > 1 {
		return &InvalidInputError{"rho", "must be in [0, 1]"}
	}
	return nil
}

func checkDisc[T Float](x, y T) error {
	if err := checkFinite("x", x); err != nil {
		return err
	}
	if err := checkFinite("y", y); err != nil {
		return err
	}
	if hypotT(x, y) > 1 {
		return &InvalidInputError{"x", "the point (x, y) must be in the unit disc"}
	}
	return nil
}

// ZernikeRadial returns the radial polynomial R_n^|m|(rho), rho in [0, 1].
func ZernikeRadial[T Float](n, m int, rho T) (T, error) {
	a, err := checkNM(n, m)
	if err != nil {
		return 0, err
	}
	if err = checkRho(rho); err != nil {
		return 0, err
	}
	k := (n - a) / 2
	p, err := JacobiP(k, T(a), 0, 1-2*rho*rho)
	if err != nil {
		return 0, err
	}
	return signPow[T](k) * powu(rho, a) * p, nil
}

// ZernikeRadialWithDerivative returns R_n^|m|(rho) and its derivative in rho.
func ZernikeRadialWithDerivative[T Float](n, m int, rho T) (val, deriv T, err error) {
	a, err := checkNM(n, m)
	if err != nil {
		return 0, 0, err
	}
	if err = checkRho(rho); err != nil {
		return 0, 0, err
	}
	return radialPair(n, a, rho)
}

// Zernike returns the term Z_n^m(rho, theta); m >= 0 is the cosine term and m < 0 the sine term.
func Zernike[T Float](n, m int, rho, theta T, norm Normalisation) (T, error) {
	a, err := checkNM(n, m)
	if err != nil {
		return 0, err
	}
	if err = checkRho(rho); err != nil {
		return 0, err
	}
	if err = checkFinite("theta", theta); err != nil {
		return 0, err
	}
	r, err := ZernikeRadial(n, m, rho)
	if err != nil {
		return 0, err
	}
	r *= normFactor[T](n, a, norm)
	if m == 0 {
		return r, nil
	}
	arg := T(a) * theta
	if m > 0 {
		return r * cos(arg), nil
	}
	return r * sin(arg), nil
}

// ZernikeWithGradient returns Z_n^m(x, y) and its partial derivatives in x and y.
func ZernikeWithGradient[T Float](n, m int, x, y T, norm Normalisation) (z, zx, zy T, err error) {
	a, err := checkNM(n, m)
	if err != nil {
		return 0, 0, 0, err
	}
	if err = checkFinite("y", y); err != nil {
		return 0, 0, 0, err
	}
	if err = checkDisc(x, y); err != nil {
		return 0, 0, 0, err
	}
	z, zx, zy = termXY(n, m, a, x, y, norm)
	return z, zx, zy, nil
}

func termXY[T Float](n, m, a int, x, y T, norm Normalisation) (T, T, T) {
	k := (n - a) / 2
	u := 1 - 2*(x*x+y*y)
	p, dp, _ := JacobiPWithDerivative(k, T(a), 0, u)
	sg := signPow[T](k)
	bigS := sg * p
	ds := -2 * sg * dp
	cr, ci := T(1), T(0)
	for i := 1; i < a; i++ {
		t := cr*x - ci*y
		ci = cr*y + ci*x
		cr = t
	}
	dr, di := T(1), T(0)
	if a != 0 {
		dr, di = cr*x-ci*y, cr*y+ci*x
	}
	fa := T(a)
	var c, cx, cy T
	switch {
	case a == 0:
		c = 1
	case m > 0:
		c, cx, cy = dr, fa*cr, -fa*ci
	default:
		c, cx, cy = di, fa*ci, fa*cr
	}
	nf := normFactor[T](n, a, norm)
	return nf * bigS * c, nf * (ds*2*x*c + bigS*cx), nf * (ds*2*y*c + bigS*cy)
}

func isqrt(v int) int {
	r := int(math.Sqrt(float64(v)))
	for r*r > v {
		r--
	}
	for (r+1)*(r+1) <= v {
		r++
	}
	return r
}

func blockOf(j int) int { return (isqrt(8*j+1) - 1) / 2 }

func limitN(n int) (int, error) {
	if n > MaxOrder {
		return 0, &OrderTooLargeError{"j", n, MaxOrder}
	}
	return n, nil
}

// OsaToNM returns the radial order n and azimuthal order m of OSA/ANSI index j (from 0).
func OsaToNM(j int) (n, m int, err error) {
	if err = checkNonNegative("j", j); err != nil {
		return
	}
	if n, err = limitN(blockOf(j)); err != nil {
		return 0, 0, err
	}
	return n, 2*j - n*(n+2), nil
}

// NMToOsa returns the OSA/ANSI index of the term (n, m).
func NMToOsa(n, m int) (int, error) {
	if _, err := checkNM(n, m); err != nil {
		return 0, err
	}
	return (n*(n+2) + m) / 2, nil
}

// NollToNM returns the radial order n and azimuthal order m of Noll index j (from 1).
func NollToNM(j int) (n, m int, err error) {
	if j < 1 {
		return 0, 0, &InvalidInputError{"j", "the Noll index starts at 1"}
	}
	p0 := j - 1
	if n, err = limitN(blockOf(p0)); err != nil {
		return 0, 0, err
	}
	p := p0 - n*(n+1)/2
	a := 2*(p/2) + 1
	if n%2 == 0 {
		a = 2 * ((p + 1) / 2)
	}
	m = a
	if a != 0 && j%2 != 0 {
		m = -a
	}
	return n, m, nil
}

// NMToNoll returns the Noll index of the term (n, m).
func NMToNoll(n, m int) (int, error) {
	a, err := checkNM(n, m)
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

func termNM(order IndexOrder, i int) (int, int, error) {
	if order == Osa {
		return OsaToNM(i)
	}
	return NollToNM(i + 1)
}

func checkCoeffs[T Float](coeffs []T) error {
	if err := checkSlice("coeffs", len(coeffs), 0); err != nil {
		return err
	}
	for _, c := range coeffs {
		if checkFinite("coeffs", c) != nil {
			return &InvalidInputError{"coeffs", "must be finite"}
		}
	}
	return nil
}

// ZernikeWavefront returns the sum of coeffs[i] * Z_i(rho, theta).
func ZernikeWavefront[T Float](coeffs []T, order IndexOrder, norm Normalisation, rho, theta T) (T, error) {
	if err := checkCoeffs(coeffs); err != nil {
		return 0, err
	}
	if err := checkRho(rho); err != nil {
		return 0, err
	}
	if err := checkFinite("theta", theta); err != nil {
		return 0, err
	}
	var w T
	for i, c := range coeffs {
		n, m, err := termNM(order, i)
		if err != nil {
			return 0, err
		}
		z, err := Zernike(n, m, rho, theta, norm)
		if err != nil {
			return 0, err
		}
		w += c * z
	}
	return w, nil
}

// ZernikeWavefrontWithGradient returns the wavefront and its partial derivatives in x and y.
func ZernikeWavefrontWithGradient[T Float](coeffs []T, order IndexOrder, norm Normalisation, x, y T) (w, wx, wy T, err error) {
	if err = checkCoeffs(coeffs); err != nil {
		return
	}
	if err = checkFinite("y", y); err != nil {
		return
	}
	if err = checkDisc(x, y); err != nil {
		return
	}
	for i, c := range coeffs {
		n, m, err := termNM(order, i)
		if err != nil {
			return 0, 0, 0, err
		}
		z, zx, zy := termXY(n, m, absInt(m), x, y, norm)
		w, wx, wy = w+c*z, wx+c*zx, wy+c*zy
	}
	return w, wx, wy, nil
}

// ZernikeFitWorkLen returns the work length that ZernikeFit needs for ncoeffs coefficients.
func ZernikeFitWorkLen(ncoeffs int) int { return (ncoeffs + 1) * (ncoeffs + 1) }

// zernikeFitCheck validates the inputs of ZernikeFit.
func zernikeFitCheck[T Float](xs, ys, values, coeffs, work []T) error {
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
		return &InvalidInputError{"points", "fewer points than coefficients"}
	}
	for k := range xs {
		if err := checkDisc(xs[k], ys[k]); err != nil {
			return err
		}
		if checkFinite("values", values[k]) != nil {
			return &InvalidInputError{"values", "must be finite"}
		}
	}
	return nil
}

// zernikeBackSubstitute solves the triangular system of ZernikeFit.
func zernikeBackSubstitute[T Float](r, d, coeffs []T) error {
	nc := len(coeffs)
	var scale T
	for i := 0; i < nc; i++ {
		scale = fmax(scale, fabs(r[i*nc+i]))
	}
	tol := scale * epsilon[T]() * T(nc)
	for i := nc - 1; i >= 0; i-- {
		sum := d[i]
		for j := i + 1; j < nc; j++ {
			sum -= r[i*nc+j] * coeffs[j]
		}
		rii := r[i*nc+i]
		if fabs(rii) <= tol {
			return &InvalidInputError{"points", "the points do not fix the coefficients"}
		}
		coeffs[i] = sum / rii
	}
	return nil
}

// ZernikeFit finds the coefficients by least squares (Givens rotations) from the samples values at (xs, ys).
func ZernikeFit[T Float](order IndexOrder, norm Normalisation, xs, ys, values, coeffs, work []T) error {
	nc := len(coeffs)
	if err := zernikeFitCheck(xs, ys, values, coeffs, work); err != nil {
		return err
	}
	work = work[:ZernikeFitWorkLen(nc)]
	clear(work)
	r, d, row := work[:nc*nc], work[nc*nc:nc*nc+nc], work[nc*nc+nc:nc*nc+2*nc]
	for k := range xs {
		for i := range row {
			n, m, err := termNM(order, i)
			if err != nil {
				return err
			}
			row[i], _, _ = termXY(n, m, absInt(m), xs[k], ys[k], norm)
		}
		b := values[k]
		for i := 0; i < nc; i++ {
			ai := row[i]
			if ai == 0 {
				continue
			}
			rr := r[i*nc : (i+1)*nc]
			h := hypotT(rr[i], ai)
			c, s := rr[i]/h, ai/h
			rr[i] = h
			for j := i + 1; j < nc; j++ {
				p, q := rr[j], row[j]
				rr[j] = c*p + s*q
				row[j] = c*q - s*p
			}
			old := d[i]
			d[i] = c*old + s*b
			b = c*b - s*old
		}
	}
	return zernikeBackSubstitute(r, d, coeffs)
}

func meanSquare[T Float](coeffs []T, order IndexOrder, norm Normalisation, skipPiston bool) (T, error) {
	if err := checkCoeffs(coeffs); err != nil {
		return 0, err
	}
	var sum T
	for i, c := range coeffs {
		n, m, err := termNM(order, i)
		if err != nil {
			return 0, err
		}
		if skipPiston && n == 0 {
			continue
		}
		w := T(1)
		if norm == Unit {
			k := T(2)
			if m == 0 {
				k = 1
			}
			w = 1 / (k * (T(n) + 1))
		}
		sum += c * c * w
	}
	return sum, nil
}

// ZernikeRMS returns the root mean square of the wavefront, piston left out.
func ZernikeRMS[T Float](coeffs []T, order IndexOrder, norm Normalisation) (T, error) {
	v, err := meanSquare(coeffs, order, norm, true)
	return sqrt(v), err
}

// ZernikeRMSTotal returns the root mean square of the wavefront, piston kept.
func ZernikeRMSTotal[T Float](coeffs []T, order IndexOrder, norm Normalisation) (T, error) {
	v, err := meanSquare(coeffs, order, norm, false)
	return sqrt(v), err
}
