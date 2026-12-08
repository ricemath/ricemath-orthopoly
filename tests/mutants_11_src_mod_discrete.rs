//! Mutation-test boundaries for `lanczos`.

use ricemath_orthopoly::lanczos;

#[test]
fn lanczos_keeps_the_signs_of_zero_recurrence_centres() {
    // Given two equal nodes at -0 and one node at the smallest negative subnormal,
    // when the Jacobi matrix is built, then the bulge chase stops before the last
    // row: the zero diagonals keep the signs +0, -0, +0. A chase of one more step
    // moves the negative zero to the last entry.
    let tiny = f64::from_bits(1);
    let (mut alpha, mut beta, mut work) = ([1.0_f64; 3], [1.0_f64; 3], [1.0_f64; 6]);
    lanczos(
        &[-tiny, -0.0, -0.0],
        &[1.0, 1e-300, 1.0],
        &mut alpha,
        &mut beta,
        &mut work,
    )
    .unwrap();
    assert_eq!(
        alpha.map(f64::to_bits),
        [0.0_f64, -0.0, 0.0].map(f64::to_bits)
    );
    // The total mass is 2 after rounding; the support has no width to square.
    assert_eq!(
        beta.map(f64::to_bits),
        [2.0_f64, 0.0, 0.0].map(f64::to_bits)
    );
}
