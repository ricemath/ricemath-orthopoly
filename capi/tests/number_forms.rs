//! Number-form coverage and conversion contracts at the C boundary.
use ricemath_orthopoly_capi as capi;

#[test]
fn ratio_declarations_exist() {
    let header = include_str!("../include/ricemath_orthopoly.h");
    assert!(header.contains("rm_orthopoly_legendre_p_ratio("));
    assert!(header.contains("rm_orthopoly_legendre_p_i64("));
}
