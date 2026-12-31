package orthopoly

import "math"

// Phase selects the sign convention of the associated Legendre functions.
type Phase int

// Phase values: the Condon-Shortley factor (-1)^m is in the value, or it is left out.
const (
	CondonShortley Phase = iota
	Omitted
)

type scheme int

const (
	schemePlain scheme = iota
	schemeOrtho
	schemeSchmidt
)

const (
	alBig   = 18446744073709551616.0 // 2^64
	alSmall = 1.0 / alBig
	alHi    = 1099511627776.0 // 2^40
	alLo    = 1.0 / alHi
)

func alUnscale[T Float](v T, e int) T {
	k, n := T(alSmall), e
	if e <= 0 {
		k, n = T(alBig), -e
	}
	for range min(n, 40) {
		v = T(v * k)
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
		return alDiag[T]{v: 1 / sqrt(T(4*T(math.Pi)))}
	case schemeSchmidt:
		return alDiag[T]{v: sqrt(T(0.5))}
	}
	return alDiag[T]{v: 1}
}

func (d *alDiag[T]) renorm() {
	if d.v == 0 {
		return
	}
	for fabs(d.v) < T(alLo) {
		d.v = T(d.v * T(alBig))
		d.e++
	}
	for fabs(d.v) > T(alHi) {
		d.v = T(d.v * T(alSmall))
		d.e--
	}
}

func (d *alDiag[T]) next(sc scheme, m int, s T) {
	r := T(2*m - 1)
	if sc != schemePlain {
		r = sqrt(T(2*m+1) / T(2*m))
	}
	d.v = T(d.v * r)
	d.renorm()
	if m >= 2 {
		if s < T(alLo) && d.v != 0 {
			d.v = T(d.v * T(alBig))
			d.e++
		}
		d.v = T(d.v * s)
		d.renorm()
	}
}

func alCoef[T Float](sc scheme, l, m int) (a, b T) {
	lf, mf, l2 := T(l), T(m), T(2*l)
	if sc == schemePlain {
		d := lf - mf
		return (l2 - 1) / d, (lf + mf - 1) / d
	}
	a = sqrt(T(T(l2+1)*T(l2-1)) / T(T(lf+mf)*T(lf-mf)))
	num := T(T(T(l2+1)*T(lf+mf-1)) * T(lf-mf-1))
	den := T(T(T(l2-3)*T(lf+mf)) * T(lf-mf))
	return a, sqrt(num / den)
}

// alColumn walks the degrees m..lEnd of order m and calls sink(l, value, dtheta).
func alColumn[T Float](sc scheme, phase Phase, m, lEnd int, x, s T, diag alDiag[T], sink func(int, T, T)) {
	sign := T(1)
	if phase == CondonShortley && m%2 == 1 {
		sign = -1
	}
	e := diag.e
	q0, d0 := diag.v, T(0)
	if m != 0 {
		q0, d0 = T(s*diag.v), T(T(T(m)*x)*diag.v)
	}
	emit := func(l int, q, d T, e int) {
		f := sign
		if sc == schemeSchmidt {
			k := T(4)
			if m == 0 {
				k = 2
			}
			f = sign * sqrt(k/T(2*l+1))
		}
		sink(l, T(alUnscale(q, e)*f), T(alUnscale(d, e)*f))
	}
	emit(m, q0, d0, e)
	if lEnd == m {
		return
	}
	a, _ := alCoef[T](sc, m+1, m)
	q1, d1 := T(T(a*x)*q0), T(a*T(T(x*d0)-T(s*q0)))
	emit(m+1, q1, d1, e)
	for l := m + 2; l <= lEnd; l++ {
		a, b := alCoef[T](sc, l, m)
		q2 := T(T(a*x)*q1) - T(b*q0)
		d2 := T(a*T(T(x*d1)-T(s*q1))) - T(b*d0)
		q0, d0, q1, d1 = q1, d1, q2, d2
		if fabs(q1) > T(alHi) || fabs(d1) > T(alHi) {
			k := T(alSmall)
			q0, d0, q1, d1 = T(q0*k), T(d0*k), T(q1*k), T(d1*k)
			e--
		}
		emit(l, q1, d1, e)
	}
}

func alSingle[T Float](sc scheme, phase Phase, l, m int, x, s T) (val, dtheta T) {
	diag := newAlDiag[T](sc)
	for k := 1; k <= m; k++ {
		diag.next(sc, k, s)
	}
	alColumn(sc, phase, m, l, x, s, diag, func(k int, q, d T) {
		if k == l {
			val, dtheta = q, d
		}
	})
	return val, dtheta
}

func alCheckLM(l, m int) error {
	if err := checkOrder("l", l); err != nil {
		return err
	}
	if m < 0 || m > l {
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
	return sqrt(T(T(1-x) * T(1+x))), nil
}

func alCheckTheta[T Float](theta T) (x, s T, err error) {
	if err = checkFinite("theta", theta); err != nil {
		return 0, 0, err
	}
	switch {
	case theta < 0 || float64(theta) > math.Pi && theta != T(math.Pi):
		return 0, 0, &InvalidInputError{"theta", "must be in [0, pi]"}
	case theta == 0:
		return 1, 0, nil
	case theta == T(math.Pi):
		return -1, 0, nil
	}
	return cos(theta), sin(theta), nil
}

func alValue[T Float](sc scheme, phase Phase, l, m int, x T) (T, error) {
	if err := alCheckLM(l, m); err != nil {
		return 0, err
	}
	s, err := alCheckX(x)
	if err != nil {
		return 0, err
	}
	v, _ := alSingle(sc, phase, l, m, x, s)
	return v, nil
}

func alDtheta[T Float](sc scheme, phase Phase, l, m int, theta T) (val, dtheta T, err error) {
	if err = alCheckLM(l, m); err != nil {
		return 0, 0, err
	}
	x, s, err := alCheckTheta(theta)
	if err != nil {
		return 0, 0, err
	}
	val, dtheta = alSingle(sc, phase, l, m, x, s)
	return val, dtheta, nil
}

func alAll[T Float](sc scheme, phase Phase, lmax int, x T, out []T) error {
	if err := checkOrder("lmax", lmax); err != nil {
		return err
	}
	s, err := alCheckX(x)
	if err != nil {
		return err
	}
	if err = checkLen("out", len(out), (lmax+1)*(lmax+2)/2); err != nil {
		return err
	}
	diag := newAlDiag[T](sc)
	for m := 0; m <= lmax; m++ {
		if m > 0 {
			diag.next(sc, m, s)
		}
		alColumn(sc, phase, m, lmax, x, s, diag, func(l int, q, _ T) { out[l*(l+1)/2+m] = q })
	}
	return nil
}

// AssocLegendreP returns the associated Legendre function P_l^m(x), x in [-1, 1].
func AssocLegendreP[T Float](l, m int, x T, phase Phase) (T, error) {
	return alValue(schemePlain, phase, l, m, x)
}

// AssocLegendrePOrthonormal returns the orthonormal form of P_l^m(x).
func AssocLegendrePOrthonormal[T Float](l, m int, x T, phase Phase) (T, error) {
	return alValue(schemeOrtho, phase, l, m, x)
}

// AssocLegendrePSchmidt returns the Schmidt semi-normalised form of P_l^m(x).
func AssocLegendrePSchmidt[T Float](l, m int, x T, phase Phase) (T, error) {
	return alValue(schemeSchmidt, phase, l, m, x)
}

// AssocLegendrePWithDtheta returns P_l^m(cos theta) and its derivative in theta, theta in [0, pi].
func AssocLegendrePWithDtheta[T Float](l, m int, theta T, phase Phase) (val, dtheta T, err error) {
	return alDtheta(schemePlain, phase, l, m, theta)
}

// AssocLegendrePOrthonormalWithDtheta is AssocLegendrePWithDtheta for the orthonormal form.
func AssocLegendrePOrthonormalWithDtheta[T Float](l, m int, theta T, phase Phase) (val, dtheta T, err error) {
	return alDtheta(schemeOrtho, phase, l, m, theta)
}

// AssocLegendrePSchmidtWithDtheta is AssocLegendrePWithDtheta for the Schmidt form.
func AssocLegendrePSchmidtWithDtheta[T Float](l, m int, theta T, phase Phase) (val, dtheta T, err error) {
	return alDtheta(schemeSchmidt, phase, l, m, theta)
}

// AssocLegendrePAll writes P_l^m(x) for 0 <= m <= l <= lmax into out[l*(l+1)/2+m].
func AssocLegendrePAll[T Float](lmax int, x T, phase Phase, out []T) error {
	return alAll(schemePlain, phase, lmax, x, out)
}

// AssocLegendrePOrthonormalAll is AssocLegendrePAll for the orthonormal form.
func AssocLegendrePOrthonormalAll[T Float](lmax int, x T, phase Phase, out []T) error {
	return alAll(schemeOrtho, phase, lmax, x, out)
}

// AssocLegendrePSchmidtAll is AssocLegendrePAll for the Schmidt form.
func AssocLegendrePSchmidtAll[T Float](lmax int, x T, phase Phase, out []T) error {
	return alAll(schemeSchmidt, phase, lmax, x, out)
}

func harmonicParts[T Float](l, m int, theta, phi T, phase Phase) (p, c, s T, err error) {
	ma := m
	if m < 0 {
		ma = -m
	}
	if err = alCheckLM(l, ma); err != nil {
		return 0, 0, 0, err
	}
	x, st, err := alCheckTheta(theta)
	if err != nil {
		return 0, 0, 0, err
	}
	if err = checkFinite("phi", phi); err != nil {
		return 0, 0, 0, err
	}
	p, _ = alSingle(schemeOrtho, phase, l, ma, x, st)
	arg := T(T(ma) * phi)
	return p, cos(arg), sin(arg), nil
}

// ComplexSphericalHarmonic returns the real and imaginary part of Y_l^m(theta, phi).
func ComplexSphericalHarmonic[T Float](l, m int, theta, phi T, phase Phase) (re, im T, err error) {
	p, c, s, err := harmonicParts(l, m, theta, phi, phase)
	if err != nil {
		return 0, 0, err
	}
	if m < 0 && phase == CondonShortley && m%2 != 0 {
		p = -p
	}
	if m < 0 {
		s = -s
	}
	return T(p * c), T(p * s), nil
}

// RealSphericalHarmonic returns the real spherical harmonic of degree l and order m.
func RealSphericalHarmonic[T Float](l, m int, theta, phi T, phase Phase) (T, error) {
	p, c, s, err := harmonicParts(l, m, theta, phi, phase)
	if err != nil {
		return 0, err
	}
	switch {
	case m == 0:
		return p, nil
	case m > 0:
		return T(T(sqrt(T(2))*p) * c), nil
	}
	return T(T(sqrt(T(2))*p) * s), nil
}
