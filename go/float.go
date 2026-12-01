package orthopoly

// Bit finding: ln, exp, sin, cos and lgamma go through the Go math package. These are other
// algorithms than libm 0.2.16 (and Go math may use FMA on arm64), so results that depend on them
// (Gauss-Chebyshev nodes, Newton start values of the Legendre, Lobatto and Radau rules, beta_0 and
// the normalizations of recurrence_coefficients) can differ in the last bits; their Go tests check
// the fixture tolerances. fabs, copysign and sqrt are exact or correctly rounded.

import "math"

func is32[T Float]() bool { x := T(1 << 24); return x+1 == x }

func epsilon[T Float]() T {
	if is32[T]() {
		return T(1.1920928955078125e-07)
	}
	return T(2.220446049250313e-16)
}

func maxValue[T Float]() T {
	if m := math.MaxFloat64; !is32[T]() {
		return T(m)
	}
	return T(math.MaxFloat32)
}

// fmax is the larger value; NaN is ignored as in the Rust Float trait.
func fmax[T Float](a, b T) T {
	if a >= b || b != b {
		return a
	}
	return b
}

// fmin is the smaller value; NaN is ignored as in the Rust Float trait.
func fmin[T Float](a, b T) T { return -fmax(-a, -b) }

func fabs[T Float](x T) T        { return T(math.Abs(float64(x))) }
func copysign[T Float](x, y T) T { return T(math.Copysign(float64(x), float64(y))) }
func sqrt[T Float](x T) T        { return T(math.Sqrt(float64(x))) }
func ln[T Float](x T) T          { return T(math.Log(float64(x))) }
func exp[T Float](x T) T         { return T(math.Exp(float64(x))) }
func sin[T Float](x T) T         { return T(math.Sin(float64(x))) }
func cos[T Float](x T) T         { return T(math.Cos(float64(x))) }
func lgamma[T Float](x T) T      { v, _ := math.Lgamma(float64(x)); return T(v) }
