package orthopoly

import (
	"math"
	"testing"

	"ricemath.com/orthopoly/internal/fixture"
)

// Replay of tests/data fixture assoc_legendre.tsv (made by tools/oracle, never typed). Tolerance of
// the Rust test: relative 2e-11 plus absolute 1e-14, slack 50 near the poles at degree 200 or more.

type alRow struct {
	kind string
	l, m int
	arg  float64
	want [3]float64
	ok   [3]bool
}

func readAssoc(t *testing.T) []alRow {
	t.Helper()
	table, err := fixture.Read("testdata/fixtures/assoc_legendre.tsv")
	if err != nil {
		t.Fatal(err)
	}
	rows := make([]alRow, 0, len(table.Rows))
	for _, r := range table.Rows {
		row := alRow{kind: r[table.Col("kind")]}
		l, m := mustFloat(t, r[table.Col("l")]), mustFloat(t, r[table.Col("m")])
		row.l, row.m = int(l), int(m)
		if r[table.Col("arg")] == "pi" {
			row.arg = math.Pi
		} else {
			row.arg = mustFloat(t, r[table.Col("arg")])
		}
		for i, name := range []string{"plain", "orthonormal", "schmidt"} {
			if cell := r[table.Col(name)]; cell != "NA" {
				row.want[i], row.ok[i] = mustFloat(t, cell), true
			}
		}
		rows = append(rows, row)
	}
	return rows
}

func mustFloat(t *testing.T, s string) float64 {
	t.Helper()
	v, _, err := fixture.Float(s)
	if err != nil {
		t.Fatal(err)
	}
	return v
}

func alClose(got, want float64) float64 {
	return math.Abs(got-want) / (math.Abs(want)*2e-11 + 1e-14)
}

func TestAssocLegendreReplay(t *testing.T) {
	counts := [2]int{}
	for _, r := range readAssoc(t) {
		for _, phase := range []Phase{CondonShortley, Omitted} {
			sign := 1.0
			if phase == Omitted && r.m%2 == 1 {
				sign = -1
			}
			var got [3]float64
			var err [3]error
			slack := 1.0
			if r.kind == "val" {
				got[0], err[0] = AssocLegendreP(r.l, r.m, r.arg, phase)
				got[1], err[1] = AssocLegendrePOrthonormal(r.l, r.m, r.arg, phase)
				got[2], err[2] = AssocLegendrePSchmidt(r.l, r.m, r.arg, phase)
				if r.l >= 200 && math.Abs(r.arg) > 0.99 {
					slack = 50
				}
			} else {
				_, got[0], err[0] = AssocLegendrePWithDtheta(r.l, r.m, r.arg, phase)
				_, got[1], err[1] = AssocLegendrePOrthonormalWithDtheta(r.l, r.m, r.arg, phase)
				_, got[2], err[2] = AssocLegendrePSchmidtWithDtheta(r.l, r.m, r.arg, phase)
				if r.l >= 200 {
					slack = 50
				}
			}
			for i := range got {
				if err[i] != nil {
					t.Fatalf("%s l=%d m=%d arg=%v: %v", r.kind, r.l, r.m, r.arg, err[i])
				}
				if !r.ok[i] {
					continue
				}
				if e := alClose(got[i], r.want[i]*sign) / slack; !(e <= 1) {
					t.Fatalf("%s l=%d m=%d arg=%v form %d: got %v want %v", r.kind, r.l, r.m, r.arg, i, got[i], r.want[i]*sign)
				}
				if r.kind == "val" {
					counts[0]++
				} else {
					counts[1]++
				}
			}
		}
	}
	if counts[0] == 0 || counts[1] == 0 {
		t.Fatalf("no rows compared: %v", counts)
	}
}

func TestAssocLegendreAllEqualsSingleCalls(t *testing.T) {
	const lmax = 30
	x := 0.37
	a := make([]float64, (lmax+1)*(lmax+2)/2)
	b, c := make([]float64, len(a)), make([]float64, len(a))
	if err := AssocLegendrePAll(lmax, x, CondonShortley, a); err != nil {
		t.Fatal(err)
	}
	if err := AssocLegendrePOrthonormalAll(lmax, x, CondonShortley, b); err != nil {
		t.Fatal(err)
	}
	if err := AssocLegendrePSchmidtAll(lmax, x, Omitted, c); err != nil {
		t.Fatal(err)
	}
	for l := 0; l <= lmax; l++ {
		for m := 0; m <= l; m++ {
			i := l*(l+1)/2 + m
			p, _ := AssocLegendreP(l, m, x, CondonShortley)
			o, _ := AssocLegendrePOrthonormal(l, m, x, CondonShortley)
			s, _ := AssocLegendrePSchmidt(l, m, x, Omitted)
			if a[i] != p || b[i] != o || c[i] != s {
				t.Fatalf("l=%d m=%d differs", l, m)
			}
		}
	}
}

func TestSphericalHarmonicRelationsAndAddition(t *testing.T) {
	th, ph := 1.1, 0.9
	for l := 0; l <= 6; l++ {
		for m := 1; m <= l; m++ {
			re, im, _ := ComplexSphericalHarmonic(l, m, th, ph, CondonShortley)
			nr, ni, _ := ComplexSphericalHarmonic(l, -m, th, ph, CondonShortley)
			s := 1.0
			if m%2 == 1 {
				s = -1
			}
			ry, _ := RealSphericalHarmonic(l, m, th, ph, CondonShortley)
			rs, _ := RealSphericalHarmonic(l, -m, th, ph, CondonShortley)
			if math.Abs(nr-s*re) > 1e-14 || math.Abs(ni+s*im) > 1e-14 ||
				math.Abs(ry-math.Sqrt2*re) > 1e-14 || math.Abs(rs-math.Sqrt2*im) > 1e-14 {
				t.Fatalf("l=%d m=%d relation fails", l, m)
			}
		}
	}
	t1, p1, t2, p2 := 0.7, 0.3, 2.1, -1.2
	cg := math.Cos(t1)*math.Cos(t2) + math.Sin(t1)*math.Sin(t2)*math.Cos(p1-p2)
	for _, l := range []int{1, 2, 5, 12, 40} {
		sum := 0.0
		for m := -l; m <= l; m++ {
			ar, ai, _ := ComplexSphericalHarmonic(l, m, t1, p1, CondonShortley)
			br, bi, _ := ComplexSphericalHarmonic(l, m, t2, p2, CondonShortley)
			sum += ar*br + ai*bi
		}
		pl, _ := LegendreP(l, cg)
		if want := float64(2*l+1) / (4 * math.Pi) * pl; math.Abs(sum-want) > 1e-13 {
			t.Fatalf("l=%d sum=%v want=%v", l, sum, want)
		}
	}
}

func TestAssocLegendreErrors(t *testing.T) {
	if _, err := AssocLegendreP(3, 4, 0.5, CondonShortley); errorName(err) != "m" {
		t.Fatalf("m: %v", err)
	}
	if _, err := AssocLegendrePOrthonormal(MaxOrder+1, 0, 0.5, CondonShortley); errorName(err) != "l" {
		t.Fatalf("l: %v", err)
	}
	for _, x := range []float64{math.NaN(), math.Inf(1), 1.0000001, -2} {
		if _, err := AssocLegendrePSchmidt(2, 1, x, CondonShortley); errorName(err) != "x" {
			t.Fatalf("x=%v: %v", x, err)
		}
	}
	for _, th := range []float64{math.NaN(), -0.1, 3.2} {
		if _, _, err := AssocLegendrePWithDtheta(2, 1, th, CondonShortley); errorName(err) != "theta" {
			t.Fatalf("theta=%v: %v", th, err)
		}
	}
	if _, _, err := ComplexSphericalHarmonic(2, -3, 0.5, 0.5, CondonShortley); errorName(err) != "m" {
		t.Fatal("harmonic m")
	}
	if _, err := RealSphericalHarmonic(2, 1, 0.5, math.Inf(1), CondonShortley); errorName(err) != "phi" {
		t.Fatal("harmonic phi")
	}
	if err := AssocLegendrePAll(MaxOrder+1, 0.5, CondonShortley, make([]float64, 1)); errorName(err) != "lmax" {
		t.Fatal("lmax")
	}
	if err := AssocLegendrePOrthonormalAll(2, 0.5, CondonShortley, make([]float64, 5)); errorName(err) != "out" {
		t.Fatal("out")
	}
	v, err := AssocLegendreP(1000, 900, 0.5, Omitted)
	if err != nil || !math.IsInf(v, 1) {
		t.Fatalf("overflow: %v %v", v, err)
	}
}
