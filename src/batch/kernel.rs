//! Scalar lane operations; arithmetic order matches the scalar evaluators.
use crate::Float;

pub(crate) fn recurrence_step<T: Float>(
    a: T,
    b: T,
    c: T,
    xs: &[T],
    p0: &mut [T],
    p1: &mut [T],
    done: &mut u64,
) {
    for (i, ((&x, q0), q1)) in xs.iter().zip(p0).zip(p1).enumerate() {
        let mask = 1_u64 << i;
        if *done & mask != 0 {
            continue;
        }
        let p2 = (a * x + b) * *q1 - c * *q0;
        if p2.is_finite() {
            *q0 = *q1;
            *q1 = p2;
        } else {
            *done |= mask;
        }
    }
}
pub(crate) fn chebyshev_step<T: Float>(c: T, xs: &[T], b1: &mut [T], b2: &mut [T]) {
    for ((&x, q1), q2) in xs.iter().zip(b1).zip(b2) {
        let b = c + T::TWO * (x * *q1) - *q2;
        *q2 = *q1;
        *q1 = b;
    }
}
pub(crate) fn legendre_step<T: Float>(c: T, a: T, c_next: T, xs: &[T], b1: &mut [T], b2: &mut [T]) {
    for ((&x, q1), q2) in xs.iter().zip(b1).zip(b2) {
        let b = c + a * (x * *q1) - c_next * *q2;
        *q2 = *q1;
        *q1 = b;
    }
}
