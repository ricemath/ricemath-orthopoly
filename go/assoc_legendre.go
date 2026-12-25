package orthopoly

import "math"

// Phase says whether the factor (-1)^m is kept in the function.
type Phase int

const (
	// CondonShortley keeps the factor (-1)^m.
	CondonShortley Phase = iota
	// Omitted leaves the factor out.
	Omitted
)

type scheme int

const (
	schemePlain scheme = iota
	schemeOrtho
	schemeSchmidt
)

const (
	alBig   = 4294967296.0 * 4294967296.0 // 2^64
	alSmall = 1.0 / alBig                 // 2^-64
	alHi    = 1099511627776.0             // 2^40
	alLo    = 1.0 / alHi                  // 2^-40
)

func alUnscale[T Float](v T, e int) T {
	k, n := T(alBig), -e
	if e > 0 {
		k, n = T(alSmall), e
	}
	for i := 0; i < min(n, 40); i++ {
		v *= k
	}
	return v
}

type alDiag[T Float] struct {
	v T
	e int
}

func newAlDiag[T Float](sc scheme) alDiag[T] {
	switch sc {
	case schemeOrtho:
		return alDiag[T]{v: 1 / sqrt(4*T(math.Pi))}
	case schemeSchmidt:
		return alDiag[T]{v: sqrt(T(0.5))}
	case schemePlain:
		return alDiag[T]{v: 1}
	}
	return alDiag[T]{v: 1}
}

func (d *alDiag[T]) renorm() {
	if d.v == 0 {
		return
	}
	for fabs(d.v) < T(alLo) {
		d.v *= T(alBig)
		d.e++
	}
	for fabs(d.v) > T(alHi) {
		d.v *= T(alSmall)
		d.e--
	}
}

func (d *alDiag[T]) next(sc scheme, m int, s T) {
	var r T
	if sc == schemePlain {
		r = T(2*m - 1)
	} else {
		r = sqrt(T(2*m+1) / T(2*m))
	}
	d.v *= r
	d.renorm()
	if m >= 2 {
		if s < T(alLo) && d.v != 0 {
			d.v *= T(alBig)
			d.e++
		}
		d.v *= s
		d.renorm()
	}
}

func alCoef[T Float](sc scheme, l, m int) (a, b T) {
	lf, mf := T(l), T(m)
	l2 := T(2 * l)
	if sc == schemePlain {
		d := lf - mf
		return (l2 - 1) / d, (lf + mf - 1) / d
	}
	a = sqrt((l2 + 1) * (l2 - 1) / ((lf + mf) * (lf - mf)))
	b = sqrt((l2 + 1) * (lf + mf - 1) * (lf - mf - 1) / ((l2 - 3) * (lf + mf) * (lf - mf)))
	return a, b
}

func alColumn[T Float](sc scheme, phase Phase, m, lEnd int, x, s T, diag alDiag[T], sink func(l int, q, d T)) {
	sign := T(1)
	if phase == CondonShortley && m%2 == 1 {
		sign = -1
	}
	e := diag.e
	q0, d0 := diag.v, T(0)
	if m != 0 {
		q0, d0 = s*diag.v, T(m)*x*diag.v
	}
	hi := T(alHi)
	emit := func(l int, q, d T, e int) {
		f := sign
		if sc == schemeSchmidt {
			k := T(4)
			if m == 0 {
				k = 2
			}
			f = sign * sqrt(k/T(2*l+1))
		}
		sink(l, alUnscale(q, e)*f, alUnscale(d, e)*f)
	}
	emit(m, q0, d0, e)
	if lEnd == m {
		return
	}
	a, _ := alCoef[T](sc, m+1, m)
	q1, d1 := a*x*q0, a*(x*d0-s*q0)
	emit(m+1, q1, d1, e)
	for l := m + 2; l <= lEnd; l++ {
		a, b := alCoef[T](sc, l, m)
		q2 := a*x*q1 - b*q0
		d2 := a*(x*d1-s*q1) - b*d0
		q0, d0, q1, d1 = q1, d1, q2, d2
		if fabs(q1) > hi || fabs(d1) > hi {
			k := T(alSmall)
			q0, d0, q1, d1 = q0*k, d0*k, q1*k, d1*k
			e--
		}
		emit(l, q1, d1, e)
	}
}

func alSingle[T Float](sc scheme, phase Phase, l, m int, x, s T) (q, d T) {
	diag := newAlDiag[T](sc)
	for k := 1; k <= m; k++ {
		diag.next(sc, k, s)
	}
	alColumn(sc, phase, m, l, x, s, diag, func(k int, qq, dd T) {
		if k == l {
			q, d = qq, dd
		}
	})
	return q, d
}

func checkLM(l, m int) error {
	if err := checkOrder("l", l); err != nil {
		return err
	}
	if err := checkNonNegative("m", m); err != nil {
		return err
	}
	if m > l {
		return &InvalidInputError{"m", "the order m must not be larger than the degree l"}
	}
	return nil
}

func alCheckX[T Float](x T) (T, error) {
	if err := checkFinite("x", x); err != nil {
		return 0, err
	}
	if fabs(x) > 1 {
		return 0, &InvalidInputError{"x", "must be in [-1, 1]"}
	}
	return sqrt((1 - x) * (1 + x)), nil
}

func alCheckTheta[T Float](theta T) (x, s T, err error) {
	if err = checkFinite("theta", theta); err != nil {
		return
	}
	if theta < 0 || theta > T(math.Pi) {
		return 0, 0, &InvalidInputError{"theta", "must be in [0, pi]"}
	}
	switch theta {
	case 0:
		return 1, 0, nil
	case T(math.Pi):
		return -1, 0, nil
	}
	return cos(theta), sin(theta), nil
}

func alValue[T Float](sc scheme, phase Phase, l, m int, x T) (T, error) {
	if err := checkLM(l, m); err != nil {
		return 0, err
	}
	s, err := alCheckX(x)
	if err != nil {
		return 0, err
	}
	q, _ := alSingle(sc, phase, l, m, x, s)
	return q, nil
}

func alDtheta[T Float](sc scheme, phase Phase, l, m int, theta T) (val, deriv T, err error) {
	if err = checkLM(l, m); err != nil {
		return
	}
	x, s, err := alCheckTheta(theta)
	if err != nil {
		return 0, 0, err
	}
	val, deriv = alSingle(sc, phase, l, m, x, s)
	return val, deriv, nil
}

func alFill[T Float](sc scheme, phase Phase, lmax int, x T, out []T) error {
	if err := checkOrder("lmax", lmax); err != nil {
		return err
	}
	s, err := alCheckX(x)
	if err != nil {
		return err
	}
	if err := checkLen("out", len(out), (lmax+1)*(lmax+2)/2); err != nil {
		return err
	}
	diag := newAlDiag[T](sc)
	for m := 0; m <= lmax; m++ {
		if m > 0 {
			diag.next(sc, m, s)
		}
		alColumn(sc, phase, m, lmax, x, s, diag, func(l int, q, _ T) {
			out[l*(l+1)/2+m] = q
		})
	}
	return nil
}

// AssocLegendreP returns the associated Legendre function P_l^m(x), x in [-1, 1].
func AssocLegendreP[T Float](l, m int, x T, phase Phase) (T, error) {
	return alValue(schemePlain, phase, l, m, x)
}

// AssocLegendrePOrthonormal returns P_l^m(x) with the orthonormal factor.
func AssocLegendrePOrthonormal[T Float](l, m int, x T, phase Phase) (T, error) {
	return alValue(schemeOrtho, phase, l, m, x)
}

// AssocLegendrePSchmidt returns P_l^m(x) with the Schmidt semi-normalisation.
func AssocLegendrePSchmidt[T Float](l, m int, x T, phase Phase) (T, error) {
	return alValue(schemeSchmidt, phase, l, m, x)
}

// AssocLegendrePWithDtheta returns P_l^m(cos theta) and its derivative in theta.
func AssocLegendrePWithDtheta[T Float](l, m int, theta T, phase Phase) (val, deriv T, err error) {
	return alDtheta(schemePlain, phase, l, m, theta)
}

// AssocLegendrePOrthonormalWithDtheta is AssocLegendrePWithDtheta with the orthonormal factor.
func AssocLegendrePOrthonormalWithDtheta[T Float](l, m int, theta T, phase Phase) (val, deriv T, err error) {
	return alDtheta(schemeOrtho, phase, l, m, theta)
}

// AssocLegendrePSchmidtWithDtheta is AssocLegendrePWithDtheta with the Schmidt factor.
func AssocLegendrePSchmidtWithDtheta[T Float](l, m int, theta T, phase Phase) (val, deriv T, err error) {
	return alDtheta(schemeSchmidt, phase, l, m, theta)
}

// AssocLegendrePAll writes P_l^m(x) into out[l(l+1)/2+m] for l <= lmax; len(out) is (lmax+1)(lmax+2)/2.
func AssocLegendrePAll[T Float](lmax int, x T, phase Phase, out []T) error {
	return alFill(schemePlain, phase, lmax, x, out)
}

// AssocLegendrePOrthonormalAll is AssocLegendrePAll with the orthonormal factor.
func AssocLegendrePOrthonormalAll[T Float](lmax int, x T, phase Phase, out []T) error {
	return alFill(schemeOrtho, phase, lmax, x, out)
}

// AssocLegendrePSchmidtAll is AssocLegendrePAll with the Schmidt factor.
func AssocLegendrePSchmidtAll[T Float](lmax int, x T, phase Phase, out []T) error {
	return alFill(schemeSchmidt, phase, lmax, x, out)
}

func alHarmonicParts[T Float](l, m int, theta, phi T, phase Phase) (p, c, s T, err error) {
	ma := m
	if ma < 0 {
		ma = -ma
	}
	if err = checkLM(l, ma); err != nil {
		return
	}
	x, sn, err := alCheckTheta(theta)
	if err != nil {
		return 0, 0, 0, err
	}
	if err = checkFinite("phi", phi); err != nil {
		return
	}
	p, _ = alSingle(schemeOrtho, phase, l, ma, x, sn)
	arg := T(ma) * phi
	return p, cos(arg), sin(arg), nil
}

// ComplexSphericalHarmonic returns the real and imaginary part of Y_l^m(theta, phi).
func ComplexSphericalHarmonic[T Float](l, m int, theta, phi T, phase Phase) (re, im T, err error) {
	p, c, s, err := alHarmonicParts(l, m, theta, phi, phase)
	if err != nil {
		return 0, 0, err
	}
	if m < 0 {
		if phase == CondonShortley && m%2 != 0 {
			p = -p
		}
		s = -s
	}
	return p * c, p * s, nil
}

// RealSphericalHarmonic returns the real spherical harmonic of degree l and order m.
func RealSphericalHarmonic[T Float](l, m int, theta, phi T, phase Phase) (T, error) {
	p, c, s, err := alHarmonicParts(l, m, theta, phi, phase)
	if err != nil {
		return 0, err
	}
	switch {
	case m == 0:
		return p, nil
	case m > 0:
		return sqrt(T(2)) * p * c, nil
	}
	return sqrt(T(2)) * p * s, nil
}
