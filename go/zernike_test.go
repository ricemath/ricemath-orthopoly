package orthopoly

import (
	"math"
	"testing"

	"ricemath.com/orthopoly/internal/fixture"
)

// Replay of testdata/fixtures/zernike.tsv (made by tools/oracle, never typed). Tolerance of the
// Rust test: relative 1e-10 plus absolute 1e-12 for f64.

func zMiss(got, want, rel, abs float64) float64 {
	return math.Abs(got-want) / (math.Abs(want)*rel + abs)
}

func zRows(t *testing.T, kind string) [][]float64 {
	t.Helper()
	table, err := fixture.Read("testdata/fixtures/zernike.tsv")
	if err != nil {
		t.Fatal(err)
	}
	var out [][]float64
	for _, r := range table.Rows {
		if r[0] != kind {
			continue
		}
		row := make([]float64, len(r)-1)
		for i, cell := range r[1:] {
			if cell != "NA" {
				row[i] = mustFloat(t, cell)
			}
		}
		out = append(out, row)
	}
	if len(out) == 0 {
		t.Fatalf("no rows for %s", kind)
	}
	return out
}

func TestZernikeRadialReplay(t *testing.T) {
	for _, f := range zRows(t, "rad") {
		n, m, rho := int(f[0]), int(f[1]), f[2]
		gr, gd, err := ZernikeRadialWithDerivative(n, m, rho)
		single, err2 := ZernikeRadial(n, m, rho)
		neg, err3 := ZernikeRadial(n, -m, rho)
		if err != nil || err2 != nil || err3 != nil || gr != single || neg != gr {
			t.Fatalf("n=%d m=%d rho=%v: %v %v %v", n, m, rho, err, err2, err3)
		}
		if zMiss(gr, f[3], 1e-10, 1e-12) > 1 || zMiss(gd, f[4], 1e-10, 1e-12) > 1 {
			t.Fatalf("n=%d m=%d rho=%v: %v %v want %v %v", n, m, rho, gr, gd, f[3], f[4])
		}
	}
}

func TestZernikeFullAndGradientReplay(t *testing.T) {
	for _, f := range zRows(t, "xy") {
		n, m, x, y := int(f[0]), int(f[1]), f[2], f[3]
		for k, norm := range []Normalisation{NormUnit, NormOrthonormal} {
			z, zx, zy, err := ZernikeWithGradient(n, m, x, y, norm)
			if err != nil {
				t.Fatal(err)
			}
			for i, g := range []float64{z, zx, zy} {
				if zMiss(g, f[4+3*k+i], 1e-10, 1e-12) > 1 {
					t.Fatalf("n=%d m=%d x=%v y=%v norm %d part %d: %v want %v", n, m, x, y, k, i, g, f[4+3*k+i])
				}
			}
			polar, err := Zernike(n, m, math.Hypot(x, y), math.Atan2(y, x), norm)
			if err != nil || zMiss(polar, f[4+3*k], 1e-10, 1e-12) > 1 {
				t.Fatalf("polar n=%d m=%d: %v %v", n, m, polar, err)
			}
		}
	}
}

func TestZernikeFloat32Replay(t *testing.T) {
	for _, f := range zRows(t, "xy") {
		n, m := int(f[0]), int(f[1])
		if n > 10 {
			continue
		}
		z, zx, zy, err := ZernikeWithGradient(n, m, float32(f[2]), float32(f[3]), NormOrthonormal)
		if err != nil {
			t.Fatal(err)
		}
		for i, g := range []float32{z, zx, zy} {
			if zMiss(float64(g), f[7+i], 1e-3, 1e-4) > 1 {
				t.Fatalf("n=%d m=%d part %d: %v want %v", n, m, i, g, f[7+i])
			}
		}
	}
}

func TestZernikeMeanSquareReplay(t *testing.T) {
	for _, f := range zRows(t, "ms") {
		n, m := int(f[0]), int(f[1])
		osa, err := ZernikeNmToOsa(n, m)
		if err != nil {
			t.Fatal(err)
		}
		c := make([]float64, osa+1)
		c[osa] = 1
		total, err := ZernikeRmsTotal(c, OrderOsa, NormUnit)
		if err != nil || zMiss(total*total, f[3], 1e-12, 0) > 1 {
			t.Fatalf("n=%d m=%d: %v %v want %v", n, m, total*total, err, f[3])
		}
		o, _ := ZernikeRmsTotal(c, OrderOsa, NormOrthonormal)
		if math.Abs(o-1) > 1e-15 {
			t.Fatalf("n=%d m=%d orthonormal rms %v", n, m, o)
		}
		rms, _ := ZernikeRms(c, OrderOsa, NormOrthonormal)
		if (n == 0) != (rms == 0) {
			t.Fatalf("n=%d m=%d rms without piston %v", n, m, rms)
		}
	}
}

func TestZernikeIndexConversions(t *testing.T) {
	seen := map[[2]int]bool{}
	for j := range 1000 {
		n, m, err := ZernikeOsaToNm(j)
		back, err2 := ZernikeNmToOsa(n, m)
		if err != nil || err2 != nil || back != j || seen[[2]int{n, m}] || 2*j != n*(n+2)+m {
			t.Fatalf("osa j=%d: %d %d %v %v", j, n, m, err, err2)
		}
		seen[[2]int{n, m}] = true
	}
	seen = map[[2]int]bool{}
	for j := 1; j <= 1000; j++ {
		n, m, err := ZernikeNollToNm(j)
		back, err2 := ZernikeNmToNoll(n, m)
		if err != nil || err2 != nil || back != j || seen[[2]int{n, m}] {
			t.Fatalf("noll j=%d: %d %d %v %v", j, n, m, err, err2)
		}
		seen[[2]int{n, m}] = true
	}
	want := [][2]int{{0, 0}, {1, -1}, {1, 1}, {2, -2}, {2, 0}, {2, 2}}
	for j, w := range want {
		if n, m, _ := ZernikeOsaToNm(j); n != w[0] || m != w[1] {
			t.Fatalf("osa %d: %d %d", j, n, m)
		}
	}
	noll := [][2]int{{0, 0}, {1, 1}, {1, -1}, {2, 0}, {2, -2}, {2, 2}, {3, -1}, {3, 1}, {3, -3}, {3, 3}}
	for j, w := range noll {
		if n, m, _ := ZernikeNollToNm(j + 1); n != w[0] || m != w[1] {
			t.Fatalf("noll %d: %d %d", j+1, n, m)
		}
	}
}

func TestZernikeFitWavefrontAndErrors(t *testing.T) {
	coeffs := []float64{0.3, -0.2, 0.5, 0.1, -0.4, 0.25}
	var xs, ys, vals []float64
	for i := -4; i <= 4; i++ {
		for j := -4; j <= 4; j++ {
			x, y := float64(i)/5, float64(j)/5
			if math.Hypot(x, y) > 0.9 {
				continue
			}
			w, wx, wy, err := ZernikeWavefrontWithGradient(coeffs, OrderOsa, NormOrthonormal, x, y)
			if err != nil {
				t.Fatal(err)
			}
			polar, err := ZernikeWavefront(coeffs, OrderOsa, NormOrthonormal, math.Hypot(x, y), math.Atan2(y, x))
			h := 1e-6
			wxp, _, _, _ := ZernikeWavefrontWithGradient(coeffs, OrderOsa, NormOrthonormal, x+h, y)
			wxm, _, _, _ := ZernikeWavefrontWithGradient(coeffs, OrderOsa, NormOrthonormal, x-h, y)
			if err != nil || math.Abs(w-polar) > 1e-13 || math.Abs(wx-(wxp-wxm)/(2*h)) > 1e-6 || math.IsNaN(wy) {
				t.Fatalf("wavefront at %v %v: %v %v %v", x, y, w, polar, err)
			}
			xs, ys, vals = append(xs, x), append(ys, y), append(vals, w)
		}
	}
	got := make([]float64, len(coeffs))
	if err := ZernikeFit(OrderOsa, NormOrthonormal, xs, ys, vals, got, make([]float64, ZernikeFitWorkLen(len(coeffs)))); err != nil {
		t.Fatal(err)
	}
	for i := range got {
		if math.Abs(got[i]-coeffs[i]) > 1e-10 {
			t.Fatalf("coeff %d: %v want %v", i, got[i], coeffs[i])
		}
	}
	if ZernikeFitWorkLen(6) != 49 {
		t.Fatal("work length")
	}
	if err := ZernikeFit(OrderOsa, NormUnit, xs, ys, vals, got, make([]float64, 3)); errorName(err) != "work" {
		t.Fatalf("work: %v", err)
	}
	if err := ZernikeFit(OrderOsa, NormUnit, xs[:3], ys[:3], vals[:3], got, make([]float64, 49)); errorName(err) != "points" {
		t.Fatalf("points: %v", err)
	}
	checks := []struct {
		name string
		err  error
	}{
		{"m", func() error { _, e := ZernikeRadial(3, 2, 0.5); return e }()},
		{"m", func() error { _, e := ZernikeRadial(2, 4, 0.5); return e }()},
		{"rho", func() error { _, e := ZernikeRadial(2, 0, 1.5); return e }()},
		{"theta", func() error { _, e := Zernike(2, 0, 0.5, math.NaN(), NormUnit); return e }()},
		{"x", func() error { _, _, _, e := ZernikeWithGradient(2, 0, 0.9, 0.9, NormUnit); return e }()},
		{"coeffs", func() error { _, e := ZernikeRms([]float64{math.NaN()}, OrderOsa, NormUnit); return e }()},
		{"coeffs", func() error { _, e := ZernikeRms[float64](nil, OrderOsa, NormUnit); return e }()},
		{"j", func() error { _, _, e := ZernikeNollToNm(0); return e }()},
	}
	for _, c := range checks {
		if c.err == nil || (errorName(c.err) != c.name && errorName(c.err) != "") {
			t.Fatalf("%s: %v", c.name, c.err)
		}
	}
	if _, _, err := ZernikeOsaToNm(MaxOrder * MaxOrder); errorName(err) != "j" {
		t.Fatalf("large j: %v", err)
	}
}
