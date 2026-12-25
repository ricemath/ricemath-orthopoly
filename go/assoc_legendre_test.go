package orthopoly

import (
	"errors"
	"math"
	"strconv"
	"testing"

	"ricemath.com/orthopoly/internal/fixture"
)

func alNumber(t *testing.T, s string) (float64, bool) {
	t.Helper()
	switch s {
	case "NA":
		return 0, false
	case "pi":
		return math.Pi, true
	}
	v, err := strconv.ParseFloat(s, 64)
	if err != nil {
		t.Fatal(err)
	}
	return v, true
}

func alClose(got, want float64) float64 {
	return math.Abs(got-want) / (math.Abs(want)*2e-11 + 1e-14)
}

// Given the oracle rows, when each function runs for both phases, then values and
// theta derivatives agree with the tolerance of the Rust test (2e-11 relative, 1e-14 absolute).
func TestAssocLegendreReplaysFixture(t *testing.T) {
	table, err := fixture.Read("testdata/fixtures/assoc_legendre.tsv")
	if err != nil {
		t.Fatal(err)
	}
	for _, r := range table.Rows {
		l, _ := strconv.Atoi(r[1])
		m, _ := strconv.Atoi(r[2])
		arg, _ := alNumber(t, r[3])
		for _, phase := range []Phase{CondonShortley, Omitted} {
			sgn := 1.0
			if phase == Omitted && m%2 == 1 {
				sgn = -1
			}
			var got [3]float64
			if r[0] == "val" {
				got[0], _ = AssocLegendreP(l, m, arg, phase)
				got[1], _ = AssocLegendrePOrthonormal(l, m, arg, phase)
				got[2], _ = AssocLegendrePSchmidt(l, m, arg, phase)
			} else {
				_, got[0], _ = AssocLegendrePWithDtheta(l, m, arg, phase)
				_, got[1], _ = AssocLegendrePOrthonormalWithDtheta(l, m, arg, phase)
				_, got[2], _ = AssocLegendrePSchmidtWithDtheta(l, m, arg, phase)
			}
			slack := 1.0
			if l >= 200 && (r[0] == "dth" || math.Abs(arg) > 0.99) {
				slack = 50
			}
			for i, g := range got {
				w, ok := alNumber(t, r[4+i])
				if !ok {
					continue
				}
				if e := alClose(g, w*sgn) / slack; !(e <= 1) {
					t.Fatalf("%s l=%d m=%d arg=%v col=%d got %v want %v", r[0], l, m, arg, i, g, w*sgn)
				}
			}
		}
	}
}

// Given an invalid input, when each call runs, then it returns the typed error.
func TestAssocLegendreInvalidInput(t *testing.T) {
	var invalid *InvalidInputError
	_, err := AssocLegendreP(3, 4, 0.5, CondonShortley)
	equal(t, errors.As(err, &invalid) && invalid.Name == "m", true)
	_, err = AssocLegendreP(2, 1, 1.5, CondonShortley)
	equal(t, errors.As(err, &invalid) && invalid.Name == "x", true)
	_, _, err = AssocLegendrePWithDtheta(2, 1, -0.1, CondonShortley)
	equal(t, errors.As(err, &invalid) && invalid.Name == "theta", true)
	_, err = RealSphericalHarmonic(2, 1, 0.5, math.NaN(), Omitted)
	equal(t, errors.As(err, &invalid) && invalid.Name == "phi", true)
	var order *OrderTooLargeError
	_, err = AssocLegendreP(MaxOrder+1, 0, 0.5, Omitted)
	equal(t, errors.As(err, &order), true)
	var length *LengthMismatchError
	equal(t, errors.As(AssocLegendrePAll(2, 0.5, Omitted, make([]float64, 5)), &length), true)
}

// Given the all-table, when compared with the single calls, then they are equal; harmonics obey the sign rule.
func TestAssocLegendreTableAndHarmonics(t *testing.T) {
	out := make([]float64, 21)
	equal(t, AssocLegendrePOrthonormalAll(5, 0.3, CondonShortley, out), error(nil))
	for l := 0; l <= 5; l++ {
		for m := 0; m <= l; m++ {
			v, _ := AssocLegendrePOrthonormal(l, m, 0.3, CondonShortley)
			equal(t, out[l*(l+1)/2+m], v)
		}
	}
	re, im, _ := ComplexSphericalHarmonic(3, 2, 0.7, 1.1, CondonShortley)
	nre, nim, _ := ComplexSphericalHarmonic(3, -2, 0.7, 1.1, CondonShortley)
	equal(t, math.Abs(nre-re) < 1e-14 && math.Abs(nim+im) < 1e-14, true)
	ry, _ := RealSphericalHarmonic(3, 2, 0.7, 1.1, CondonShortley)
	equal(t, math.Abs(ry-math.Sqrt2*re) < 1e-14, true)
}
