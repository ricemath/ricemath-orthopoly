package orthopoly

import "math"

// Go translations of libm 0.2.16 (musl origin), licensed MIT / Apache-2.0.
// hypot and sq come from src/math/hypot.rs; hypotf from src/math/hypotf.rs.
// Modified for Go: explicit conversions preserve rounding and prevent FMA.
// MIT permission: Permission is hereby granted, free of charge, to any person obtaining
// a copy of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights to use,
// copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the
// Software, and to permit persons to whom the Software is furnished to do so, subject
// to the following conditions: The above copyright notice and this permission notice
// shall be included in all copies or substantial portions of the Software.
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED,
// INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A
// PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT
// HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
// OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE
// SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

func sq(x float64) (hi, lo float64) {
	const split = 0x1p27 + 1
	xc := x * split
	xh := x - xc + xc
	xl := x - xh
	hi = x * x
	lo = float64(xh*xh) - hi + float64(2*xh*xl) + float64(xl*xl)
	return hi, lo
}

func hypot(x, y float64) float64 {
	ux, uy := math.Float64bits(x)&0x7fffffffffffffff, math.Float64bits(y)&0x7fffffffffffffff
	if ux < uy {
		ux, uy = uy, ux
	}
	ex, ey := int(ux>>52), int(uy>>52)
	x, y = math.Float64frombits(ux), math.Float64frombits(uy)
	if ey == 0x7ff {
		return y
	}
	if ex == 0x7ff || uy == 0 {
		return x
	}
	if ex-ey > 64 {
		return x + y
	}
	z := 1.0
	if ex > 0x3ff+510 {
		z = 0x1p700
		x *= 0x1p-700
		y *= 0x1p-700
	} else if ey < 0x3ff-450 {
		z = 0x1p-700
		x *= 0x1p700
		y *= 0x1p700
	}
	hx, lx := sq(x)
	hy, ly := sq(y)
	return z * math.Sqrt(ly+lx+hy+hx)
}

func hypotf(x, y float32) float32 {
	ux, uy := math.Float32bits(x)&0x7fffffff, math.Float32bits(y)&0x7fffffff
	if ux < uy {
		ux, uy = uy, ux
	}
	x, y = math.Float32frombits(ux), math.Float32frombits(uy)
	if uy == 0xff<<23 {
		return y
	}
	if ux >= 0xff<<23 || uy == 0 || ux-uy >= 25<<23 {
		return x + y
	}
	z := float32(1)
	if ux >= (0x7f+60)<<23 {
		z = 0x1p90
		x *= 0x1p-90
		y *= 0x1p-90
	} else if uy < (0x7f-60)<<23 {
		z = 0x1p-90
		x *= 0x1p90
		y *= 0x1p90
	}
	sum := float64(float64(x)*float64(x)) + float64(float64(y)*float64(y))
	return z * float32(math.Sqrt(float64(float32(sum))))
}

func hypotT[T Float](x, y T) T {
	if is32[T]() {
		return T(hypotf(float32(x), float32(y)))
	}
	return T(hypot(float64(x), float64(y)))
}
