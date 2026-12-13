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
#[cfg(test)]
mod tests {
    use super::recurrence_step;

    #[test]
    fn recurrence_step_uses_the_product_c_times_previous() {
        // Given a=1, b=0, c=2, x=0.5, p0=3, p1=1, when stepping, then p2 = 0.5 - 6.
        let (mut p0, mut p1, mut done) = ([3.0_f64], [1.0_f64], 0_u64);
        recurrence_step(1.0, 0.0, 2.0, &[0.5], &mut p0, &mut p1, &mut done);
        assert_eq!((p0, p1, done), ([1.0], [-5.5], 0));
    }

    #[test]
    fn recurrence_step_adds_b_to_a_times_x() {
        // Given a=1, b=1, c=0, x=0.5, p1=2, when stepping, then p2 = (0.5 + 1) * 2 = 3.
        let (mut p0, mut p1, mut done) = ([0.0_f64], [2.0_f64], 0_u64);
        recurrence_step(1.0, 1.0, 0.0, &[0.5], &mut p0, &mut p1, &mut done);
        assert_eq!((p0, p1, done), ([2.0], [3.0], 0));
    }

    #[test]
    fn recurrence_step_leaves_a_finished_lane_with_a_finite_step_unchanged() {
        // Given lane 1 is flagged done, when the step would be finite, then lane 1 keeps its state.
        let (mut p0, mut p1, mut done) = ([0.0_f64; 3], [1.0_f64; 3], 0b110_u64);
        recurrence_step(1.0, 1.0, 0.0, &[0.5; 3], &mut p0, &mut p1, &mut done);
        assert_eq!((p0, p1, done), ([1.0, 0.0, 0.0], [1.5, 1.0, 1.0], 0b110));
    }

    #[test]
    fn recurrence_step_marks_overflow_and_skips_done_lanes() {
        // Given an overflowing lane and a finished lane, when stepping, then flag and skip.
        let (mut p0, mut p1, mut done) = ([0.0_f64; 2], [f64::MAX; 2], 0b10_u64);
        recurrence_step(4.0, 0.0, 0.0, &[1.0, 1.0], &mut p0, &mut p1, &mut done);
        assert_eq!((p0, p1, done), ([0.0; 2], [f64::MAX; 2], 0b11));
    }
}
