//go:build cgo

package orthopolycgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_orthopoly_capi.a -ldl -lpthread -lm
#include "ricemath_orthopoly.h"
#include <string.h>
static int32_t length_error(rm_orthopoly_error *e, int code, const char *name, size_t found, size_t expected) {
 memset(e,0,sizeof(*e)); e->status=code; e->value=found; e->limit=expected; strcpy(e->name,name); return code;
}
static int32_t check_lengths(int id, int count, const size_t *len, rm_orthopoly_error *e) {
 const char *names[5]={"nodes","weights","work","alpha","beta"};
 size_t n=len[0], extra=(id>=12 && id<=14), expected[5]={n,n,n,n,n};
 int order[5]={0,1,2,3,4};
 if(id==12) { names[0]="alpha"; names[1]="beta"; }
 if(id==13 || id==14) { names[0]="coeffs"; expected[1]=1; }
 if(!n) return length_error(e,RM_ORTHOPOLY_EMPTY_SLICE,names[0],0,0);
 if(n-extra>rm_orthopoly_max_order()) return length_error(e,RM_ORTHOPOLY_ORDER_TOO_LARGE,names[0],n-extra,rm_orthopoly_max_order());
 if(id>=15) {
  names[2]="alpha"; names[3]="beta"; names[4]="work";
  expected[2]=(len[2]>0 && len[2]<=n)?len[2]:n; expected[3]=len[2]; expected[4]=2*n; order[2]=3; order[3]=2;
 }
 for(int j=1;j<count;j++) { int i=order[j]; if(len[i]!=expected[i]) return length_error(e,RM_ORTHOPOLY_LENGTH_MISMATCH,names[i],len[i],expected[i]); }
 return RM_ORTHOPOLY_OK;
}
#define BRIDGE(T,S) \
static int32_t bridge##S(int op, T a, T b, T *x, T *w, T *u, T *v, T *z, size_t n, int32_t m, rm_orthopoly_error *e) { \
switch(op) { \
case 0: return rm_orthopoly_gauss_legendre##S(x,w,n,e); case 1: return rm_orthopoly_gauss_chebyshev_t##S(x,w,n,e); \
case 2: return rm_orthopoly_gauss_chebyshev_u##S(x,w,n,e); case 3: return rm_orthopoly_gauss_lobatto_legendre##S(x,w,n,e); \
case 4: return rm_orthopoly_gauss_radau_legendre##S(x,w,n,e); \
case 5: return rm_orthopoly_gauss_hermite##S(x,w,u,n,e); case 6: return rm_orthopoly_gauss_hermite_e##S(x,w,u,n,e); \
case 7: return rm_orthopoly_gauss_laguerre##S(x,w,u,n,e); case 8: return rm_orthopoly_gauss_gen_laguerre##S(a,x,w,u,n,e); \
case 9: return rm_orthopoly_gauss_gegenbauer##S(a,x,w,u,n,e); case 10: return rm_orthopoly_gauss_jacobi##S(a,b,x,w,u,n,e); \
case 11: return rm_orthopoly_gauss_from_recurrence##S(v,z,x,w,u,n,e); case 12: return rm_orthopoly_recurrence_table##S(m,a,b,x,w,n,e); \
case 13: return rm_orthopoly_chebyshev_series##S(x,n,a,w,e); case 14: return rm_orthopoly_legendre_series##S(x,n,a,w,e); \
case 15: return rm_orthopoly_stieltjes##S(x,w,n,u,v,m,z,e); case 16: return rm_orthopoly_lanczos##S(x,w,n,u,v,m,z,e); \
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
	if code == C.RM_ORTHOPOLY_OK {
		return nil
	}
	errors := map[C.int32_t]error{
		C.RM_ORTHOPOLY_INVALID_INPUT:   &op.InvalidInputError{Name: name, Reason: reason},
		C.RM_ORTHOPOLY_ORDER_TOO_LARGE: &op.OrderTooLargeError{Name: name, Value: int(e.value), Max: int(e.limit)},
		C.RM_ORTHOPOLY_LENGTH_MISMATCH: &op.LengthMismatchError{Name: name, Found: int(e.value), Expected: int(e.limit)},
		C.RM_ORTHOPOLY_EMPTY_SLICE:     &op.EmptySliceError{Name: name},
		C.RM_ORTHOPOLY_NO_CONVERGENCE:  &op.NoConvergenceError{Reason: reason},
	}
	if err := errors[code]; err != nil {
		return err
	}
	return fmt.Errorf("orthopolycgo: C status %d (%s)", code, C.GoString(C.rm_orthopoly_status_name(code)))
}

// pointer is used only during a C call; numeric backing arrays contain no pointers.
func pointer[T op.Float](s []T) unsafe.Pointer { return unsafe.Pointer(unsafe.SliceData(s)) }

// call checks slice lengths before passing numeric storage to C for this call only.
func call[T op.Float](id int, a, b T, m int, xs ...[]T) error {
	var p [5]unsafe.Pointer
	var lengths [5]C.size_t
	for i, s := range xs {
		p[i] = pointer(s)
		lengths[i] = C.size_t(len(s))
	}
	var e C.rm_orthopoly_error
	if code := C.check_lengths(C.int(id), C.int(len(xs)), &lengths[0], &e); code != 0 {
		return status(code, &e)
	}
	if _, ok := any(a).(float32); ok {
		return status(C.bridge_f32(C.int(id), C.float(a), C.float(b), (*C.float)(p[0]), (*C.float)(p[1]), (*C.float)(p[2]), (*C.float)(p[3]), (*C.float)(p[4]), lengths[0], C.int32_t(m), &e), &e)
	}
	return status(C.bridge(C.int(id), C.double(a), C.double(b), (*C.double)(p[0]), (*C.double)(p[1]), (*C.double)(p[2]), (*C.double)(p[3]), (*C.double)(p[4]), lengths[0], C.int32_t(m), &e), &e)
}

func series[T op.Float](id int, coeffs []T, x T) (T, error) {
	var out [1]T
	err := call(id, x, 0, 0, coeffs, out[:])
	return out[0], err
}

func table[T op.Float](f op.Family[T], alpha, beta []T) error {
	kind, a := family(f)
	return call(12, a, f.Beta, kind, alpha, beta)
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
func GaussLegendre(x, w []float64) error { return call(0, 0, 0, 0, x, w) }

// GaussLegendreF32 calls the Rust gauss_legendre routine for float32.
func GaussLegendreF32(x, w []float32) error { return call(0, 0, 0, 0, x, w) }

// GaussChebyshevT calls the Rust gauss_chebyshev_t routine for float64.
func GaussChebyshevT(x, w []float64) error { return call(1, 0, 0, 0, x, w) }

// GaussChebyshevTF32 calls the Rust gauss_chebyshev_t routine for float32.
func GaussChebyshevTF32(x, w []float32) error { return call(1, 0, 0, 0, x, w) }

// GaussChebyshevU calls the Rust gauss_chebyshev_u routine for float64.
func GaussChebyshevU(x, w []float64) error { return call(2, 0, 0, 0, x, w) }

// GaussChebyshevUF32 calls the Rust gauss_chebyshev_u routine for float32.
func GaussChebyshevUF32(x, w []float32) error { return call(2, 0, 0, 0, x, w) }

// GaussLobattoLegendre calls the Rust gauss_lobatto_legendre routine for float64.
func GaussLobattoLegendre(x, w []float64) error { return call(3, 0, 0, 0, x, w) }

// GaussLobattoLegendreF32 calls the Rust gauss_lobatto_legendre routine for float32.
func GaussLobattoLegendreF32(x, w []float32) error { return call(3, 0, 0, 0, x, w) }

// GaussRadauLegendre calls the Rust gauss_radau_legendre routine for float64.
func GaussRadauLegendre(x, w []float64) error { return call(4, 0, 0, 0, x, w) }

// GaussRadauLegendreF32 calls the Rust gauss_radau_legendre routine for float32.
func GaussRadauLegendreF32(x, w []float32) error { return call(4, 0, 0, 0, x, w) }

// GaussHermite calls the Rust gauss_hermite routine for float64.
func GaussHermite(x, w, s []float64) error { return call(5, 0, 0, 0, x, w, s) }

// GaussHermiteF32 calls the Rust gauss_hermite routine for float32.
func GaussHermiteF32(x, w, s []float32) error { return call(5, 0, 0, 0, x, w, s) }

// GaussHermiteE calls the Rust gauss_hermite_e routine for float64.
func GaussHermiteE(x, w, s []float64) error { return call(6, 0, 0, 0, x, w, s) }

// GaussHermiteEF32 calls the Rust gauss_hermite_e routine for float32.
func GaussHermiteEF32(x, w, s []float32) error { return call(6, 0, 0, 0, x, w, s) }

// GaussLaguerre calls the Rust gauss_laguerre routine for float64.
func GaussLaguerre(x, w, s []float64) error { return call(7, 0, 0, 0, x, w, s) }

// GaussLaguerreF32 calls the Rust gauss_laguerre routine for float32.
func GaussLaguerreF32(x, w, s []float32) error { return call(7, 0, 0, 0, x, w, s) }

// GaussGenLaguerre calls the Rust gauss_gen_laguerre routine for float64.
func GaussGenLaguerre(a float64, x, w, s []float64) error { return call(8, a, 0, 0, x, w, s) }

// GaussGenLaguerreF32 calls the Rust gauss_gen_laguerre routine for float32.
func GaussGenLaguerreF32(a float32, x, w, s []float32) error { return call(8, a, 0, 0, x, w, s) }

// GaussGegenbauer calls the Rust gauss_gegenbauer routine for float64.
func GaussGegenbauer(a float64, x, w, s []float64) error { return call(9, a, 0, 0, x, w, s) }

// GaussGegenbauerF32 calls the Rust gauss_gegenbauer routine for float32.
func GaussGegenbauerF32(a float32, x, w, s []float32) error { return call(9, a, 0, 0, x, w, s) }

// GaussJacobi calls the Rust gauss_jacobi routine for float64.
func GaussJacobi(a, b float64, x, w, s []float64) error { return call(10, a, b, 0, x, w, s) }

// GaussJacobiF32 calls the Rust gauss_jacobi routine for float32.
func GaussJacobiF32(a, b float32, x, w, s []float32) error { return call(10, a, b, 0, x, w, s) }

// GaussFromRecurrence calls the Rust gauss_from_recurrence routine for float64.
func GaussFromRecurrence(a, b, x, w, s []float64) error { return call(11, 0, 0, 0, x, w, s, a, b) }

// GaussFromRecurrenceF32 calls the Rust gauss_from_recurrence routine for float32.
func GaussFromRecurrenceF32(a, b, x, w, s []float32) error { return call(11, 0, 0, 0, x, w, s, a, b) }

// RecurrenceTable calls the Rust recurrence_table routine for float64.
func RecurrenceTable(f op.Family[float64], a, b []float64) error { return table(f, a, b) }

// RecurrenceTableF32 calls the Rust recurrence_table routine for float32.
func RecurrenceTableF32(f op.Family[float32], a, b []float32) error { return table(f, a, b) }

// ChebyshevSeries calls the Rust chebyshev_series routine for float64.
func ChebyshevSeries(c []float64, x float64) (float64, error) { return series(13, c, x) }

// ChebyshevSeriesF32 calls the Rust chebyshev_series routine for float32.
func ChebyshevSeriesF32(c []float32, x float32) (float32, error) { return series(13, c, x) }

// LegendreSeries calls the Rust legendre_series routine for float64.
func LegendreSeries(c []float64, x float64) (float64, error) { return series(14, c, x) }

// LegendreSeriesF32 calls the Rust legendre_series routine for float32.
func LegendreSeriesF32(c []float32, x float32) (float32, error) { return series(14, c, x) }

// Stieltjes calls the Rust stieltjes routine for float64.
func Stieltjes(x, w, a, b, s []float64) error { return call(15, 0, 0, len(a), x, w, a, b, s) }

// StieltjesF32 calls the Rust stieltjes routine for float32.
func StieltjesF32(x, w, a, b, s []float32) error { return call(15, 0, 0, len(a), x, w, a, b, s) }

// Lanczos calls the Rust lanczos routine for float64.
func Lanczos(x, w, a, b, s []float64) error { return call(16, 0, 0, len(a), x, w, a, b, s) }

// LanczosF32 calls the Rust lanczos routine for float32.
func LanczosF32(x, w, a, b, s []float32) error { return call(16, 0, 0, len(a), x, w, a, b, s) }
