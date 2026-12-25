package orthopoly

import (
	"errors"
	"math"
	"strconv"
	"testing"

	"ricemath.com/orthopoly/internal/fixture"
)

func zMiss(got, want, rel, abs float64) float64 {
	return math.Abs(got-want) / (math.Abs(want)*rel + abs)
}

func zNum(t *testing.T, s string) float64 {
	t.Helper()
	v, err := strconv.ParseFloat(s, 64)
	if err != nil {
		t.Fatal(err)
	}
	return v
}

// Given the reference rows, when radial, polar, gradient and mean-square calls run, then they
// agree with the tolerance of the Rust test (1e-10 relative, 1e-12 absolute; 1e-12 for mean square).
func TestZernikeReplaysFixture(t *testing.T) {
	table, err := fixture.Read("testdata/fixtures/zernike.tsv")
	if err != nil {
		t.Fatal(err)
	}
	for _, f := range table.Rows {
		n, _ := strconv.Atoi(f[1])
		m, _ := strconv.Atoi(f[2])
		switch f[0] {
		case "rad":
			rho, r, d := zNum(t, f[3]), zNum(t, f[4]), zNum(t, f[5])
			gr, gd, err := ZernikeRadialWithDerivative(n, m, rho)
			equal(t, err, error(nil))
			single, _ := ZernikeRadial(n, m, rho)
			neg, _ := ZernikeRadial(n, -m, rho)
			equal(t, gr == single, true)
			equal(t, gr == neg, true)
			if zMiss(gr, r, 1e-10, 1e-12) > 1 || zMiss(gd, d, 1e-10, 1e-12) > 1 {
				t.Fatalf("rad n=%d m=%d rho=%v got %v %v want %v %v", n, m, rho, gr, gd, r, d)
			}
		case "xy":
			x, y := zNum(t, f[3]), zNum(t, f[4])
			for k, norm := range []Normalisation{Unit, Orthonormal} {
				z, zx, zy, err := ZernikeWithGradient(n, m, x, y, norm)
				equal(t, err, error(nil))
				polar, _ := Zernike(n, m, math.Hypot(x, y), math.Atan2(y, x), norm)
				want := [4]float64{zNum(t, f[5+3*k]), zNum(t, f[6+3*k]), zNum(t, f[7+3*k]), zNum(t, f[5+3*k])}
				for i, g := range [4]float64{z, zx, zy, polar} {
					if zMiss(g, want[i], 1e-10, 1e-12) > 1 {
						t.Fatalf("xy n=%d m=%d x=%v y=%v i=%d got %v want %v", n, m, x, y, i, g, want[i])
					}
				}
			}
		case "ms":
			osa, err := NMToOsa(n, m)
			equal(t, err, error(nil))
			c := make([]float64, osa+1)
			c[osa] = 1
			rms, _ := ZernikeRMSTotal(c, Osa, Unit)
			if zMiss(rms*rms, zNum(t, f[4]), 1e-12, 0) > 1 {
				t.Fatalf("ms n=%d m=%d got %v", n, m, rms*rms)
			}
			o, _ := ZernikeRMSTotal(c, Osa, Orthonormal)
			equal(t, math.Abs(o-1) < 1e-15, true)
		}
	}
}

// Given indices 0..999, when converted both ways, then the maps are one-to-one; the first terms are fixed.
func TestZernikeIndexMaps(t *testing.T) {
	for j := 0; j < 1000; j++ {
		n, m, err := OsaToNM(j)
		equal(t, err, error(nil))
		back, _ := NMToOsa(n, m)
		equal(t, back, j)
		n, m, err = NollToNM(j + 1)
		equal(t, err, error(nil))
		back, _ = NMToNoll(n, m)
		equal(t, back, j+1)
	}
	n, m, _ := OsaToNM(1)
	equal(t, [2]int{n, m}, [2]int{1, -1})
	n, m, _ = NollToNM(5)
	equal(t, [2]int{n, m}, [2]int{2, -2})
	n, m, _ = NollToNM(6)
	equal(t, [2]int{n, m}, [2]int{2, 2})
}

// Given known coefficients, when the wavefront is sampled and fitted, then the fit returns them.
func TestZernikeFitWavefrontAndInvalidInput(t *testing.T) {
	known := []float64{0.5, -0.3, 0.2, 0.1, -0.4, 0.25}
	var xs, ys, vals []float64
	for i := -6; i <= 6; i++ {
		for j := -6; j <= 6; j++ {
			x, y := float64(i)/7, float64(j)/7
			if math.Hypot(x, y) > 1 {
				continue
			}
			w, _, _, err := ZernikeWavefrontWithGradient(known, Osa, Orthonormal, x, y)
			equal(t, err, error(nil))
			xs, ys, vals = append(xs, x), append(ys, y), append(vals, w)
		}
	}
	got := make([]float64, len(known))
	work := make([]float64, ZernikeFitWorkLen(len(known)))
	equal(t, ZernikeFit(Osa, Orthonormal, xs, ys, vals, got, work), error(nil))
	for i := range got {
		equal(t, math.Abs(got[i]-known[i]) < 1e-10, true)
	}
	w1, _ := ZernikeWavefront(known, Osa, Orthonormal, 0.5, 0.7)
	w2, _, _, _ := ZernikeWavefrontWithGradient(known, Osa, Orthonormal, 0.5*math.Cos(0.7), 0.5*math.Sin(0.7))
	equal(t, math.Abs(w1-w2) < 1e-14, true)
	rms, _ := ZernikeRMS([]float64{3, 3, 4}, Osa, Orthonormal)
	equal(t, math.Abs(rms-5) < 1e-14, true)

	var invalid *InvalidInputError
	_, err := ZernikeRadial(3, 2, 0.5)
	equal(t, errors.As(err, &invalid) && invalid.Name == "m", true)
	_, err = Zernike(2, 0, 1.5, 0, Unit)
	equal(t, errors.As(err, &invalid) && invalid.Name == "rho", true)
	_, _, _, err = ZernikeWithGradient(2, 0, 0.9, 0.9, Unit)
	equal(t, errors.As(err, &invalid) && invalid.Name == "x", true)
	_, _, err = NollToNM(0)
	equal(t, errors.As(err, &invalid) && invalid.Name == "j", true)
	var empty *EmptySliceError
	_, err = ZernikeRMS([]float64{}, Osa, Unit)
	equal(t, errors.As(err, &empty), true)
	var length *LengthMismatchError
	err = ZernikeFit(Osa, Unit, xs, ys[:3], vals, got, work)
	equal(t, errors.As(err, &length), true)
}
