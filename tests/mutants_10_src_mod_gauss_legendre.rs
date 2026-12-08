//! Observable checks for the middle Gauss-Legendre node beyond the orders of earlier rows.
use ricemath_orthopoly::gauss_legendre;

fn middle_is_positive_zero(n: usize) {
    let (mut x, mut w) = (vec![9.0_f64; n], vec![7.0; n]);
    gauss_legendre(&mut x, &mut w).unwrap();
    assert_eq!(x[n / 2].to_bits(), 0, "f64 n = {n}");
    assert_eq!(
        w[n / 2 - 1].to_bits(),
        w[n / 2 + 1].to_bits(),
        "f64 n = {n}"
    );
    let (mut x, mut w) = (vec![9.0_f32; n], vec![7.0; n]);
    gauss_legendre(&mut x, &mut w).unwrap();
    assert_eq!(x[n / 2].to_bits(), 0, "f32 n = {n}");
    assert_eq!(
        w[n / 2 - 1].to_bits(),
        w[n / 2 + 1].to_bits(),
        "f32 n = {n}"
    );
}

#[test]
fn odd_orders_153_to_201_have_a_positive_zero_middle_node() {
    // Given each odd order from 153 to 201, when building the rule in f64 and f32,
    // then the middle node has the bits of +0 and its neighbours have equal weights.
    for n in (153_usize..=201).step_by(2) {
        middle_is_positive_zero(n);
    }
}

#[test]
fn large_odd_orders_have_a_positive_zero_middle_node() {
    // Given some large odd orders, when building the rule, then the middle node is +0.
    for n in [1001_usize, 2047] {
        middle_is_positive_zero(n);
    }
}
