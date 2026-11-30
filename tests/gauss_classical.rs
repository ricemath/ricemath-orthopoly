mod common;

use ricemath_orthopoly::Float;
use ricemath_orthopoly::gauss_classical;

macro_rules! replay_test {
    ($name:ident, $count64:expr, $count32:expr, |$a:ident, $b:ident, $x:ident, $w:ident, $work:ident| $call:expr) => {
        #[test]
        fn $name() {
            fn replay<T: Float>(expected: usize) {
                let report = common::gauss::replay::<T, _>(stringify!($name), |$a, $b, $x, $w| {
                    let mut $work = vec![T::ZERO; $x.len()];
                    $call
                });
                assert_eq!(report.rules, expected);
            }
            replay::<f64>($count64);
            replay::<f32>($count32);
        }
    };
}

replay_test!(gauss_hermite, 11, 9, |_a, _b, x, w, work| {
    gauss_classical::gauss_hermite(x, w, &mut work)
});
replay_test!(gauss_hermite_e, 11, 9, |_a, _b, x, w, work| {
    gauss_classical::gauss_hermite_e(x, w, &mut work)
});
replay_test!(gauss_laguerre, 11, 9, |_a, _b, x, w, work| {
    gauss_classical::gauss_laguerre(x, w, &mut work)
});
replay_test!(gauss_gen_laguerre, 44, 36, |a, _b, x, w, work| {
    gauss_classical::gauss_gen_laguerre(a, x, w, &mut work)
});
replay_test!(gauss_gegenbauer, 44, 36, |a, _b, x, w, work| {
    gauss_classical::gauss_gegenbauer(a, x, w, &mut work)
});
replay_test!(gauss_jacobi, 66, 54, |a, b, x, w, work| {
    gauss_classical::gauss_jacobi(a, b, x, w, &mut work)
});
