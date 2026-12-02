//go:build cgo

package orthopolycgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_orthopoly_capi.a -ldl -lpthread -lm
#include "ricemath_orthopoly.h"
#define BRIDGE(T,S) \
static int32_t bridge##S(int op, T a, T b, T *x, T *w, T *u, T *v, T *z, size_t n, int32_t m, rm_orthopoly_error *e) { \
switch(op) { \
case 0: return rm_orthopoly_gauss_legendre##S(x,w,n,e); \
case 1: return rm_orthopoly_gauss_chebyshev_t##S(x,w,n,e); \
case 2: return rm_orthopoly_gauss_chebyshev_u##S(x,w,n,e); \
case 3: return rm_orthopoly_gauss_lobatto_legendre##S(x,w,n,e); \
case 4: return rm_orthopoly_gauss_radau_legendre##S(x,w,n,e); \
case 5: return rm_orthopoly_gauss_hermite##S(x,w,u,n,e); \
case 6: return rm_orthopoly_gauss_hermite_e##S(x,w,u,n,e); \
case 7: return rm_orthopoly_gauss_laguerre##S(x,w,u,n,e); \
case 8: return rm_orthopoly_gauss_gen_laguerre##S(a,x,w,u,n,e); \
case 9: return rm_orthopoly_gauss_gegenbauer##S(a,x,w,u,n,e); \
case 10: return rm_orthopoly_gauss_jacobi##S(a,b,x,w,u,n,e); \
case 11: return rm_orthopoly_gauss_from_recurrence##S(v,z,x,w,u,n,e); \
case 12: return rm_orthopoly_recurrence_table##S(m,a,b,x,w,n,e); \
case 13: return rm_orthopoly_chebyshev_series##S(x,n,a,w,e); \
case 14: return rm_orthopoly_legendre_series##S(x,n,a,w,e); \
case 15: return rm_orthopoly_stieltjes##S(x,w,n,u,v,m,z,e); \
case 16: return rm_orthopoly_lanczos##S(x,w,n,u,v,m,z,e); \
default: return RM_ORTHOPOLY_UNKNOWN_ERROR; } }
BRIDGE(double,)
BRIDGE(float,_f32)
*/
import "C"

import (
	"fmt"
	"unsafe"

	op "github.com/ricemath/ricemath-orthopoly-rust/go"
)

func status(code C.int32_t, e *C.rm_orthopoly_error) error {
	name, reason := C.GoString(&e.name[0]), C.GoString(&e.reason[0])
	switch code {
	case C.RM_ORTHOPOLY_OK:
		return nil
	case C.RM_ORTHOPOLY_INVALID_INPUT:
		return &op.InvalidInputError{Name: name, Reason: reason}
	case C.RM_ORTHOPOLY_ORDER_TOO_LARGE:
		return &op.OrderTooLargeError{Name: name, Value: int(e.value), Max: int(e.limit)}
	case C.RM_ORTHOPOLY_LENGTH_MISMATCH:
		return &op.LengthMismatchError{Name: name, Found: int(e.value), Expected: int(e.limit)}
	case C.RM_ORTHOPOLY_EMPTY_SLICE:
		return &op.EmptySliceError{Name: name}
	case C.RM_ORTHOPOLY_NO_CONVERGENCE:
		return &op.NoConvergenceError{Reason: reason}
	default:
		return fmt.Errorf("orthopolycgo: C status %d (%s)", code, C.GoString(C.rm_orthopoly_status_name(code)))
	}
}

// pointer is used only during a C call; numeric backing arrays contain no pointers.
func pointer[T op.Float](s []T) unsafe.Pointer { return unsafe.Pointer(unsafe.SliceData(s)) }

// invoke checks lengths before C can access slices sharing one ABI length.
func invoke[T op.Float](id int, a, b T, m int, xs ...[]T) error {
	names := []string{"nodes", "weights", "work", "alpha", "beta"}
	extra := 0
	if id == 12 {
		names = []string{"alpha", "beta"}
		extra = 1
	}
	if id == 13 || id == 14 {
		names = []string{"coeffs", "out"}
		extra = 1
	}
	n := len(xs[0])
	if n == 0 {
		return &op.EmptySliceError{Name: names[0]}
	}
	if n-extra > op.MaxOrder {
		return &op.OrderTooLargeError{Name: names[0], Value: n - extra, Max: op.MaxOrder}
	}
	if id >= 15 {
		names = []string{"nodes", "weights", "alpha", "beta", "work"}
	}
	for i := 1; i < len(xs); i++ {
		expected := n
		if id == 13 || id == 14 {
			expected = 1
		}
		if id >= 15 {
			switch i {
			case 2:
				if len(xs[2]) > 0 && len(xs[2]) <= n {
					continue
				}
			case 3:
				expected = len(xs[2])
			case 4:
				expected = 2 * n
			}
			// Discrete beta length precedes the alpha range check.
			if i == 2 && len(xs[3]) != len(xs[2]) {
				return &op.LengthMismatchError{Name: "beta", Expected: len(xs[2]), Found: len(xs[3])}
			}
		}
		if len(xs[i]) != expected {
			return &op.LengthMismatchError{Name: names[i], Expected: expected, Found: len(xs[i])}
		}
	}
	var p [5]unsafe.Pointer
	for i, s := range xs {
		p[i] = pointer(s)
	}
	var e C.rm_orthopoly_error
	if _, ok := any(a).(float32); ok {
		return status(C.bridge_f32(C.int(id), C.float(a), C.float(b), (*C.float)(p[0]), (*C.float)(p[1]), (*C.float)(p[2]), (*C.float)(p[3]), (*C.float)(p[4]), C.size_t(n), C.int32_t(m), &e), &e)
	}
	return status(C.bridge(C.int(id), C.double(a), C.double(b), (*C.double)(p[0]), (*C.double)(p[1]), (*C.double)(p[2]), (*C.double)(p[3]), (*C.double)(p[4]), C.size_t(n), C.int32_t(m), &e), &e)
}

func family[T op.Float](f op.Family[T]) (int, T) {
	kinds := [...]int{C.RM_ORTHOPOLY_FAMILY_LEGENDRE, C.RM_ORTHOPOLY_FAMILY_CHEBYSHEV_T, C.RM_ORTHOPOLY_FAMILY_CHEBYSHEV_U, C.RM_ORTHOPOLY_FAMILY_HERMITE_H, C.RM_ORTHOPOLY_FAMILY_HERMITE_HE, C.RM_ORTHOPOLY_FAMILY_LAGUERRE, C.RM_ORTHOPOLY_FAMILY_GEGENBAUER, C.RM_ORTHOPOLY_FAMILY_JACOBI}
	if f.Kind < 0 || int(f.Kind) >= len(kinds) {
		return -1, 0
	}
	a := f.Alpha
	if f.Kind == op.KindGegenbauer {
		a = f.Lambda
	}
	return kinds[f.Kind], a
}

// GaussLegendre calls the Rust gauss_legendre routine for float64.
func GaussLegendre(nodes, weights []float64) error {
	return invoke(0, float64(0), float64(0), 0, nodes, weights)
}

// GaussLegendreF32 calls the Rust gauss_legendre routine for float32.
func GaussLegendreF32(nodes, weights []float32) error {
	return invoke(0, float32(0), float32(0), 0, nodes, weights)
}

// GaussChebyshevT calls the Rust gauss_chebyshev_t routine for float64.
func GaussChebyshevT(nodes, weights []float64) error {
	return invoke(1, float64(0), float64(0), 0, nodes, weights)
}

// GaussChebyshevTF32 calls the Rust gauss_chebyshev_t routine for float32.
func GaussChebyshevTF32(nodes, weights []float32) error {
	return invoke(1, float32(0), float32(0), 0, nodes, weights)
}

// GaussChebyshevU calls the Rust gauss_chebyshev_u routine for float64.
func GaussChebyshevU(nodes, weights []float64) error {
	return invoke(2, float64(0), float64(0), 0, nodes, weights)
}

// GaussChebyshevUF32 calls the Rust gauss_chebyshev_u routine for float32.
func GaussChebyshevUF32(nodes, weights []float32) error {
	return invoke(2, float32(0), float32(0), 0, nodes, weights)
}

// GaussLobattoLegendre calls the Rust gauss_lobatto_legendre routine for float64.
func GaussLobattoLegendre(nodes, weights []float64) error {
	return invoke(3, float64(0), float64(0), 0, nodes, weights)
}

// GaussLobattoLegendreF32 calls the Rust gauss_lobatto_legendre routine for float32.
func GaussLobattoLegendreF32(nodes, weights []float32) error {
	return invoke(3, float32(0), float32(0), 0, nodes, weights)
}

// GaussRadauLegendre calls the Rust gauss_radau_legendre routine for float64.
func GaussRadauLegendre(nodes, weights []float64) error {
	return invoke(4, float64(0), float64(0), 0, nodes, weights)
}

// GaussRadauLegendreF32 calls the Rust gauss_radau_legendre routine for float32.
func GaussRadauLegendreF32(nodes, weights []float32) error {
	return invoke(4, float32(0), float32(0), 0, nodes, weights)
}

// GaussHermite calls the Rust gauss_hermite routine for float64.
func GaussHermite(nodes, weights, work []float64) error {
	return invoke(5, float64(0), float64(0), 0, nodes, weights, work)
}

// GaussHermiteF32 calls the Rust gauss_hermite routine for float32.
func GaussHermiteF32(nodes, weights, work []float32) error {
	return invoke(5, float32(0), float32(0), 0, nodes, weights, work)
}

// GaussHermiteE calls the Rust gauss_hermite_e routine for float64.
func GaussHermiteE(nodes, weights, work []float64) error {
	return invoke(6, float64(0), float64(0), 0, nodes, weights, work)
}

// GaussHermiteEF32 calls the Rust gauss_hermite_e routine for float32.
func GaussHermiteEF32(nodes, weights, work []float32) error {
	return invoke(6, float32(0), float32(0), 0, nodes, weights, work)
}

// GaussLaguerre calls the Rust gauss_laguerre routine for float64.
func GaussLaguerre(nodes, weights, work []float64) error {
	return invoke(7, float64(0), float64(0), 0, nodes, weights, work)
}

// GaussLaguerreF32 calls the Rust gauss_laguerre routine for float32.
func GaussLaguerreF32(nodes, weights, work []float32) error {
	return invoke(7, float32(0), float32(0), 0, nodes, weights, work)
}

// GaussGenLaguerre calls the Rust gauss_gen_laguerre routine for float64.
func GaussGenLaguerre(alpha float64, nodes, weights, work []float64) error {
	return invoke(8, alpha, float64(0), 0, nodes, weights, work)
}

// GaussGenLaguerreF32 calls the Rust gauss_gen_laguerre routine for float32.
func GaussGenLaguerreF32(alpha float32, nodes, weights, work []float32) error {
	return invoke(8, alpha, float32(0), 0, nodes, weights, work)
}

// GaussGegenbauer calls the Rust gauss_gegenbauer routine for float64.
func GaussGegenbauer(alpha float64, nodes, weights, work []float64) error {
	return invoke(9, alpha, float64(0), 0, nodes, weights, work)
}

// GaussGegenbauerF32 calls the Rust gauss_gegenbauer routine for float32.
func GaussGegenbauerF32(alpha float32, nodes, weights, work []float32) error {
	return invoke(9, alpha, float32(0), 0, nodes, weights, work)
}

// GaussJacobi calls the Rust gauss_jacobi routine for float64.
func GaussJacobi(alpha, beta float64, nodes, weights, work []float64) error {
	return invoke(10, alpha, beta, 0, nodes, weights, work)
}

// GaussJacobiF32 calls the Rust gauss_jacobi routine for float32.
func GaussJacobiF32(alpha, beta float32, nodes, weights, work []float32) error {
	return invoke(10, alpha, beta, 0, nodes, weights, work)
}

// GaussFromRecurrence calls the Rust gauss_from_recurrence routine for float64.
func GaussFromRecurrence(alpha, beta, nodes, weights, work []float64) error {
	return invoke(11, float64(0), float64(0), 0, nodes, weights, work, alpha, beta)
}

// GaussFromRecurrenceF32 calls the Rust gauss_from_recurrence routine for float32.
func GaussFromRecurrenceF32(alpha, beta, nodes, weights, work []float32) error {
	return invoke(11, float32(0), float32(0), 0, nodes, weights, work, alpha, beta)
}

// RecurrenceTable calls the Rust recurrence_table routine for float64.
func RecurrenceTable(f op.Family[float64], alpha, beta []float64) error {
	kind, a := family(f)
	return invoke(12, a, f.Beta, kind, alpha, beta)
}

// RecurrenceTableF32 calls the Rust recurrence_table routine for float32.
func RecurrenceTableF32(f op.Family[float32], alpha, beta []float32) error {
	kind, a := family(f)
	return invoke(12, a, f.Beta, kind, alpha, beta)
}

// ChebyshevSeries calls the Rust chebyshev_series routine for float64.
func ChebyshevSeries(coeffs []float64, x float64) (float64, error) {
	var out [1]float64
	err := invoke(13, x, float64(0), 0, coeffs, out[:])
	return out[0], err
}

// ChebyshevSeriesF32 calls the Rust chebyshev_series routine for float32.
func ChebyshevSeriesF32(coeffs []float32, x float32) (float32, error) {
	var out [1]float32
	err := invoke(13, x, float32(0), 0, coeffs, out[:])
	return out[0], err
}

// LegendreSeries calls the Rust legendre_series routine for float64.
func LegendreSeries(coeffs []float64, x float64) (float64, error) {
	var out [1]float64
	err := invoke(14, x, float64(0), 0, coeffs, out[:])
	return out[0], err
}

// LegendreSeriesF32 calls the Rust legendre_series routine for float32.
func LegendreSeriesF32(coeffs []float32, x float32) (float32, error) {
	var out [1]float32
	err := invoke(14, x, float32(0), 0, coeffs, out[:])
	return out[0], err
}

// Stieltjes calls the Rust stieltjes routine for float64.
func Stieltjes(nodes, weights, alpha, beta, work []float64) error {
	return invoke(15, float64(0), float64(0), len(alpha), nodes, weights, alpha, beta, work)
}

// StieltjesF32 calls the Rust stieltjes routine for float32.
func StieltjesF32(nodes, weights, alpha, beta, work []float32) error {
	return invoke(15, float32(0), float32(0), len(alpha), nodes, weights, alpha, beta, work)
}

// Lanczos calls the Rust lanczos routine for float64.
func Lanczos(nodes, weights, alpha, beta, work []float64) error {
	return invoke(16, float64(0), float64(0), len(alpha), nodes, weights, alpha, beta, work)
}

// LanczosF32 calls the Rust lanczos routine for float32.
func LanczosF32(nodes, weights, alpha, beta, work []float32) error {
	return invoke(16, float32(0), float32(0), len(alpha), nodes, weights, alpha, beta, work)
}
