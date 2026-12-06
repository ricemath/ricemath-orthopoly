package orthopoly

import "math"

// RecurrenceCoefficients returns monic (alpha_k, beta_k), with beta_0 the weight
// integral. Symmetric families have exactly zero alpha. Checks k before family.
// Formulas: src/recurrence.rs; DLMF 3.5.30, Table 18.3.1 and 18.9.2 (spec read 2026-11-29).
func RecurrenceCoefficients[T Float](family Family[T], k int) (alpha, beta T, err error) {
	if err = checkOrder("k", k); err != nil {
		return
	}
	if err = family.Check(); err != nil {
		return
	}
	alpha, beta = recurrenceCoefficients(family, k)
	return
}

// RecurrenceTable fills monic alpha and beta coefficients. Checks alpha length,
// beta length, then family. Input errors leave both caller slices unchanged.
// Uses the formulas and normalization of RecurrenceCoefficients without allocation.
func RecurrenceTable[T Float](family Family[T], alpha, beta []T) error {
	if err := checkSlice("alpha", len(alpha), 1); err != nil {
		return err
	}
	if err := checkLen("beta", len(beta), len(alpha)); err != nil {
		return err
	}
	if err := family.Check(); err != nil {
		return err
	}
	for k := range alpha {
		alpha[k], beta[k] = recurrenceCoefficients(family, k)
	}
	return nil
}

func recurrenceCoefficients[T Float](f Family[T], k int) (alpha, beta T) {
	n, pi := T(k), T(math.Pi)
	switch f.Kind {
	case KindLegendre:
		if k == 0 {
			return 0, 2
		}
		return 0, n * n / (T(4*n*n) - 1)
	case KindChebyshevT:
		if k == 0 {
			return 0, pi
		}
		if k == 1 {
			return 0, 0.5
		}
		return 0, 0.25
	case KindChebyshevU:
		if k == 0 {
			return 0, pi * 0.5
		}
		return 0, 0.25
	case KindHermiteH:
		if k == 0 {
			return 0, sqrt(pi)
		}
		return 0, n * 0.5
	case KindHermiteHe:
		if k == 0 {
			return 0, sqrt(2 * pi)
		}
		return 0, n
	case KindLaguerre:
		a := T(2*n) + f.Alpha + 1
		if k == 0 {
			return a, exp(lgamma(f.Alpha + 1))
		}
		return a, n * (n + f.Alpha)
	case KindGegenbauer:
		l := f.Lambda
		if k == 0 {
			return 0, exp(T(0.5*ln(pi)) + lgamma(l+0.5) - lgamma(l+1))
		}
		if k == 1 {
			return 0, 1 / (2 * (l + 1))
		}
		return 0, n * (n + T(2*l) - 1) / (4 * (n + l) * (n + l - 1))
	case KindJacobi:
		return jacobiCoefficients(f.Alpha, f.Beta, n, k)
	}
	return 0, 0
}

func jacobiCoefficients[T Float](a, b, n T, k int) (alpha, beta T) {
	s := a + b
	t := T(2*n) + s
	al := T(0)
	if a != b {
		if k == 0 {
			al = (b - a) / (s + 2)
		} else {
			al = (b - a) * s / (t * (t + 2))
		}
	}
	if k == 0 {
		return al, exp(T((s+1)*ln(T(2))) + lgamma(a+1) + lgamma(b+1) - lgamma(s+2))
	}
	if k == 1 {
		return al, 4 * (1 + a) * (1 + b) / ((2 + s) * (2 + s) * (3 + s))
	}
	return al, 4 * n * (n + a) * (n + b) * (n + s) / (t * t * (t + 1) * (t - 1))
}
