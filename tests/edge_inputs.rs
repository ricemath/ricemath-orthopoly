#![doc = "Edge inputs: every public function with NaN, infinities, -0.0, subnormal, MAX, huge orders, empty or mismatched slices and bad family parameters gives a typed `Error` or a value, never a panic."]
#![expect(
    clippy::match_wild_err_arm,
    clippy::needless_pass_by_value,
    reason = "lint standard v1 baseline: refactory clears it"
)]
#[rustfmt::skip]
mod edge {
use ricemath_orthopoly::*;
use core::fmt::Debug;
use core::panic::{AssertUnwindSafe, UnwindSafe};
use std::panic::catch_unwind;
/// Runs `f`; `catch_unwind` only adds the function name to the failure message.
fn no_panic<R>(name: &str, f: impl FnOnce() -> R) -> R {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(r) => r,
        Err(_) => panic!("panic in {name}"),
    }
}
/// Float types under test, with the special values `S`.
trait Sp: Float + Debug + UnwindSafe {
    fn special() -> [Self; 7];
}
impl Sp for f64 {
    fn special() -> [f64; 7] {
        [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.0, f64::from_bits(1), f64::MAX, -f64::MAX]
    }
}
impl Sp for f32 {
    fn special() -> [f32; 7] {
        [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -0.0, f32::from_bits(1), f32::MAX, -f32::MAX]
    }
}
const ORDERS: [usize; 4] = [0, 1, 5, 50];
fn named(e: Error, want: &str) -> bool {
    matches!(e, Error::InvalidInput { name, .. } if name == want)
}
/// Checks the result for one special `x`.
fn check_x<T: Sp>(what: &str, x: T, r: Result<T, Error>) {
    let bad = x.is_nan() || !x.is_finite();
    match r {
        Err(e) => assert!(bad && named(e, "x"), "{what}: x={x:?} gave {e:?}"),
        Ok(v) => {
            assert!(!bad, "{what}: x={x:?} gave a value");
            // Overflow gives an infinity of the right sign; NaN is not allowed.
            assert!(!v.is_nan(), "{what}: x={x:?} gave NaN");
            // -0.0 and subnormal x: the value may still overflow (for example H_50 in f32),
            // so only NaN is excluded. The sign bit of a -0.0 result is not asserted.
        }
    }
}
macro_rules! poly_x {
    ($t:ty, $($f:ident, $fd:ident, $fa:ident);+ $(;)?) => {{
        for x in <$t as Sp>::special() {
            for n in ORDERS {
                $(
                let nm = stringify!($f);
                check_x(nm, x, no_panic(nm, || $f::<$t>(n, x)));
                let nm = stringify!($fd);
                check_x(nm, x, no_panic(nm, || $fd::<$t>(n, x).map(|p| p.0)));
                let nm = stringify!($fd);
                check_x(nm, x, no_panic(nm, || $fd::<$t>(n, x).map(|p| p.1)));
                let nm = stringify!($fa);
                let mut out = vec![<$t as Float>::ZERO; n + 1];
                let r = no_panic(nm, || $fa::<$t>(x, &mut out));
                check_x(nm, x, r.map(|_| out[n]));
                )+
            }
        }
    }};
}
#[test]
fn polynomial_special_x() {
    macro_rules! both {
        ($t:ty) => {
            poly_x!($t,
                chebyshev_t, chebyshev_t_with_derivative, chebyshev_t_all;
                chebyshev_u, chebyshev_u_with_derivative, chebyshev_u_all;
                legendre_p, legendre_p_with_derivative, legendre_p_all;
                hermite_h, hermite_h_with_derivative, hermite_h_all;
                hermite_he, hermite_he_with_derivative, hermite_he_all;
                laguerre_l, laguerre_l_with_derivative, laguerre_l_all)
        };
    }
    both!(f64);
    both!(f32);
}
fn order_limits_body<T: Sp>() {
    let x = T::HALF;
    for n in [MAX_ORDER + 1, usize::MAX] {
        let too_large = |e: Error| matches!(e, Error::OrderTooLarge { name: "n", .. });
        let rs = [
            chebyshev_t(n, x), chebyshev_u(n, x), legendre_p(n, x), hermite_h(n, x),
            hermite_he(n, x), laguerre_l(n, x), gen_laguerre_l(n, T::HALF, x),
            gegenbauer_c(n, T::ONE, x), jacobi_p(n, T::HALF, T::HALF, x),
        ];
        for (i, r) in rs.into_iter().enumerate() {
            assert!(too_large(r.unwrap_err()), "poly #{i} n={n}");
        }
        let ds = [
            chebyshev_t_with_derivative(n, x), chebyshev_u_with_derivative(n, x),
            legendre_p_with_derivative(n, x), hermite_h_with_derivative(n, x),
            hermite_he_with_derivative(n, x), laguerre_l_with_derivative(n, x),
            gen_laguerre_l_with_derivative(n, T::HALF, x),
            gegenbauer_c_with_derivative(n, T::ONE, x),
            jacobi_p_with_derivative(n, T::HALF, T::HALF, x),
        ];
        for (i, r) in ds.into_iter().enumerate() {
            assert!(too_large(r.unwrap_err()), "deriv #{i} n={n}");
        }
        for fam in [Family::<T>::Legendre, Family::ChebyshevT, Family::HermiteH] {
            let e = recurrence_coefficients(fam, n).unwrap_err();
            assert!(matches!(e, Error::OrderTooLarge { .. }), "{fam:?} k={n}: {e:?}");
        }
    }
    let mut empty: [T; 0] = [];
    let is_empty = |e: Error| e == Error::EmptySlice { name: "out" };
    assert!(is_empty(chebyshev_t_all(x, &mut empty).unwrap_err()));
    assert!(is_empty(chebyshev_u_all(x, &mut empty).unwrap_err()));
    assert!(is_empty(legendre_p_all(x, &mut empty).unwrap_err()));
    assert!(is_empty(hermite_h_all(x, &mut empty).unwrap_err()));
    assert!(is_empty(hermite_he_all(x, &mut empty).unwrap_err()));
    assert!(is_empty(laguerre_l_all(x, &mut empty).unwrap_err()));
    assert!(is_empty(gen_laguerre_l_all(T::HALF, x, &mut empty).unwrap_err()));
    assert!(is_empty(gegenbauer_c_all(T::ONE, x, &mut empty).unwrap_err()));
    assert!(is_empty(jacobi_p_all(T::HALF, T::HALF, x, &mut empty).unwrap_err()));
}
#[test]
fn order_limits() {
    order_limits_body::<f64>();
    order_limits_body::<f32>();
}
/// A parameter result is a value, or `InvalidInput` naming one of `names`.
fn param_ok<R>(what: &str, r: Result<R, Error>, names: &[&str]) {
    if let Err(e) = r {
        assert!(names.iter().any(|n| named(e, n)), "{what}: unexpected error {e:?}");
    }
}
fn family_parameters_body<T: Sp>() {
    let mut params: Vec<T> = T::special().to_vec();
    params.extend([T::ZERO, -T::HALF, -T::ONE, -T::TWO]);
    let x = T::HALF;
    for &p in &params {
        for n in [0usize, 1, 5] {
            let bad_alpha = p.is_nan() || !p.is_finite() || p <= -T::ONE;
            let r = no_panic("gen_laguerre_l", || gen_laguerre_l(n, p, x));
            if bad_alpha {
                assert!(named(r.unwrap_err(), "alpha"), "gen_laguerre_l alpha={p:?}");
            }
            let r = no_panic("gen_laguerre_l_all", || {
                let mut o = [T::ZERO; 6];
                gen_laguerre_l_all(p, x, &mut o)
            });
            param_ok("gen_laguerre_l_all", r, &["alpha"]);
            let r = no_panic("gegenbauer_c", || gegenbauer_c(n, p, x));
            param_ok("gegenbauer_c", r, &["lambda"]);
            let r = no_panic("gegenbauer_c_with_derivative", || gegenbauer_c_with_derivative(n, p, x));
            param_ok("gegenbauer_c_with_derivative", r, &["lambda"]);
            let r = no_panic("gegenbauer_c_all", || {
                let mut o = [T::ZERO; 6];
                gegenbauer_c_all(p, x, &mut o)
            });
            param_ok("gegenbauer_c_all", r, &["lambda"]);
            let r = no_panic("jacobi_p alpha", || jacobi_p(n, p, T::HALF, x));
            param_ok("jacobi_p alpha", r, &["alpha"]);
            let r = no_panic("jacobi_p beta", || jacobi_p(n, T::HALF, p, x));
            param_ok("jacobi_p beta", r, &["beta"]);
            let r = no_panic("jacobi_p_with_derivative", || jacobi_p_with_derivative(n, p, p, x));
            param_ok("jacobi_p_with_derivative", r, &["alpha", "beta"]);
            let r = no_panic("jacobi_p_all", || {
                let mut o = [T::ZERO; 6];
                jacobi_p_all(p, T::HALF, x, &mut o)
            });
            param_ok("jacobi_p_all", r, &["alpha", "beta"]);
        }
        let fams = [
            Family::Laguerre { alpha: p },
            Family::Gegenbauer { lambda: p },
            Family::Jacobi { alpha: p, beta: T::HALF },
            Family::Jacobi { alpha: T::HALF, beta: p },
        ];
        for fam in fams {
            let chk = no_panic("Family::check", || fam.check());
            for k in [0usize, 1, 5] {
                let r = no_panic("recurrence_coefficients", || recurrence_coefficients(fam, k));
                if let Err(e) = chk {
                    assert_eq!(r.unwrap_err(), e, "{fam:?} k={k}");
                }
            }
            let mut a = [T::ZERO; 4];
            let mut b = [T::ZERO; 4];
            let r = no_panic("recurrence_table", || recurrence_table(fam, &mut a, &mut b));
            if let Err(e) = chk {
                assert_eq!(r.unwrap_err(), e);
            }
        }
        let (mut nd, mut w, mut wk) = ([T::ZERO; 3], [T::ZERO; 3], [T::ZERO; 3]);
        let r = no_panic("gauss_gegenbauer", || gauss_gegenbauer(p, &mut nd, &mut w, &mut wk));
        param_ok("gauss_gegenbauer", r, &["lambda", "alpha", "beta"]);
        let r = no_panic("gauss_gen_laguerre", || gauss_gen_laguerre(p, &mut nd, &mut w, &mut wk));
        param_ok("gauss_gen_laguerre", r, &["alpha", "beta"]);
        let r = no_panic("gauss_jacobi alpha", || gauss_jacobi(p, T::HALF, &mut nd, &mut w, &mut wk));
        param_ok("gauss_jacobi alpha", r, &["alpha", "beta"]);
        let r = no_panic("gauss_jacobi beta", || gauss_jacobi(T::HALF, p, &mut nd, &mut w, &mut wk));
        param_ok("gauss_jacobi beta", r, &["alpha", "beta"]);
    }
}
#[test]
fn family_parameters() {
    family_parameters_body::<f64>();
    family_parameters_body::<f32>();
}
type SeriesFn<T> = fn(&[T], T) -> Result<T, Error>;
fn series_slices_body<T: Sp>() {
    let sp = T::special();
    let mut cases: Vec<Vec<T>> = vec![vec![], vec![T::ONE], vec![T::ONE, T::HALF, T::TWO]];
    for s in sp {
        cases.push(vec![s]);
        cases.push(vec![T::ONE, s, T::HALF]);
    }
    for c in &cases {
        for x in sp {
            let fs: [(&str, SeriesFn<T>); 2] =
                [("chebyshev_series", chebyshev_series::<T>), ("legendre_series", legendre_series::<T>)];
            for (nm, f) in fs {
                let r = no_panic(nm, || f(c, x));
                match r {
                    Err(Error::EmptySlice { .. }) => assert!(c.is_empty(), "{nm}"),
                    Err(e) => assert!(
                        matches!(e, Error::InvalidInput { .. }),
                        "{nm} c={c:?} x={x:?}: {e:?}"
                    ),
                    Ok(_) => assert!(!c.is_empty() && x.is_finite(), "{nm} c={c:?} x={x:?}"),
                }
                if !x.is_finite() && !c.is_empty() {
                    assert!(r.is_err(), "{nm} x={x:?} must be an error");
                }
            }
        }
    }
}
#[test]
fn series_slices() {
    series_slices_body::<f64>();
    series_slices_body::<f32>();
}
type Rule<T> = fn(&mut [T], &mut [T], &mut [T]) -> Result<(), Error>;
type Rule2<T> = fn(&mut [T], &mut [T]) -> Result<(), Error>;
fn rule_slices_body<T: Sp>() {
    let rules: [(&str, Rule<T>); 6] = [
        ("gauss_hermite", |a, b, c| gauss_hermite(a, b, c)),
        ("gauss_hermite_e", |a, b, c| gauss_hermite_e(a, b, c)),
        ("gauss_laguerre", |a, b, c| gauss_laguerre(a, b, c)),
        ("gauss_gen_laguerre", |a, b, c| gauss_gen_laguerre(T::HALF, a, b, c)),
        ("gauss_gegenbauer", |a, b, c| gauss_gegenbauer(T::ONE, a, b, c)),
        ("gauss_jacobi", |a, b, c| gauss_jacobi(T::HALF, T::HALF, a, b, c)),
    ];
    for (nm, f) in rules {
        for (ln, lw, lk) in [(0, 0, 0), (0, 3, 3), (3, 2, 3), (3, 4, 3), (3, 3, 2), (3, 3, 4), (3, 3, 0)] {
            let (mut a, mut b, mut c) = (vec![T::ZERO; ln], vec![T::ZERO; lw], vec![T::ZERO; lk]);
            let e = no_panic(nm, || f(&mut a, &mut b, &mut c)).unwrap_err();
            assert!(
                matches!(e, Error::EmptySlice { .. } | Error::LengthMismatch { .. }),
                "{nm} {ln},{lw},{lk}: {e:?}"
            );
            if ln == 3 && lw != 3 {
                assert_eq!(e, Error::LengthMismatch { name: "weights", expected: 3, found: lw });
            }
        }
        for n in [1usize, 2] {
            let (mut a, mut b, mut c) = (vec![T::ZERO; n], vec![T::ZERO; n], vec![T::ZERO; n]);
            let _ = no_panic(nm, || f(&mut a, &mut b, &mut c));
        }
    }
    let twos: [(&str, Rule2<T>); 5] = [
        ("gauss_legendre", |a, b| gauss_legendre(a, b)),
        ("gauss_chebyshev_t", |a, b| gauss_chebyshev_t(a, b)),
        ("gauss_chebyshev_u", |a, b| gauss_chebyshev_u(a, b)),
        ("gauss_lobatto_legendre", |a, b| gauss_lobatto_legendre(a, b)),
        ("gauss_radau_legendre", |a, b| gauss_radau_legendre(a, b)),
    ];
    for (nm, f) in twos {
        for (ln, lw) in [(0, 0), (0, 3), (3, 2), (3, 4)] {
            let (mut a, mut b) = (vec![T::ZERO; ln], vec![T::ZERO; lw]);
            let e = no_panic(nm, || f(&mut a, &mut b)).unwrap_err();
            assert!(
                matches!(
                    e,
                    Error::EmptySlice { .. } | Error::LengthMismatch { .. } | Error::InvalidInput { .. }
                ),
                "{nm} {ln},{lw}: {e:?}"
            );
            if ln == 3 {
                assert!(matches!(e, Error::LengthMismatch { name: "weights", .. }), "{nm}: {e:?}");
            }
        }
        for n in [1usize, 2] {
            let (mut a, mut b) = (vec![T::ZERO; n], vec![T::ZERO; n]);
            let _ = no_panic(nm, || f(&mut a, &mut b));
        }
    }
}
#[test]
fn rule_slices() {
    rule_slices_body::<f64>();
    rule_slices_body::<f32>();
}
type Rule5<T> = fn(&[T], &[T], &mut [T], &mut [T], &mut [T]) -> Result<(), Error>;
fn recurrence_input_slices_body<T: Sp>() {
    let sp = T::special();
    let mk = |n: usize| vec![T::ZERO; n];
    let (mut a, mut b, mut c) = (mk(3), mk(3), mk(3));
    let r = no_panic("gfr empty", || {
        gauss_from_recurrence::<T>(&[], &[], &mut a[..0], &mut b[..0], &mut c[..0])
    });
    assert!(r.is_err());
    let al = [T::ZERO; 3];
    for lb in [0usize, 2, 4] {
        let be = vec![T::ONE; lb];
        let r = no_panic("gfr beta len", || gauss_from_recurrence(&al, &be, &mut a, &mut b, &mut c));
        assert!(r.is_err(), "beta len {lb}");
    }
    for s in sp.into_iter().chain([T::ZERO, -T::ONE]) {
        let be = [T::ONE, s, T::ONE];
        let r = no_panic("gfr beta entry", || gauss_from_recurrence(&al, &be, &mut a, &mut b, &mut c));
        if s.is_nan() || s <= T::ZERO || !s.is_finite() {
            assert!(r.is_err(), "beta entry {s:?}");
        }
        let alx = [T::ZERO, s, T::ZERO];
        let _ = no_panic("gfr alpha entry", || {
            gauss_from_recurrence(&alx, &[T::ONE; 3], &mut a, &mut b, &mut c)
        });
    }
    let fs: [(&str, Rule5<T>); 2] = [
        ("stieltjes", |n, w, a, b, k| stieltjes(n, w, a, b, k)),
        ("lanczos", |n, w, a, b, k| lanczos(n, w, a, b, k)),
    ];
    for (nm, f) in fs {
        let nodes = [T::ZERO, T::ONE, T::TWO];
        let w = [T::ONE; 3];
        let run = |nd: &[T], wt: &[T], la: usize, lb: usize, lw: usize| {
            let (mut a, mut b, mut k) = (vec![T::ZERO; la], vec![T::ZERO; lb], vec![T::ZERO; lw]);
            no_panic(nm, || f(nd, wt, &mut a, &mut b, &mut k))
        };
        assert!(run(&[], &[], 3, 3, 6).is_err(), "{nm} empty nodes");
        assert!(run(&nodes, &w[..2], 3, 3, 6).is_err(), "{nm} weights");
        assert!(run(&nodes, &w, 2, 3, 6).is_err(), "{nm} alpha len");
        assert!(run(&nodes, &w, 3, 2, 6).is_err(), "{nm} beta len");
        assert!(run(&nodes, &w, 3, 3, 0).is_err(), "{nm} work empty");
        assert!(run(&nodes, &w, 3, 3, 5).is_err(), "{nm} work short");
        if nm == "stieltjes" {
            assert!(matches!(
                run(&nodes, &w, 3, 3, 5).unwrap_err(),
                Error::LengthMismatch { name: "work", .. }
            ));
        }
        for s in sp.into_iter().chain([T::ZERO, -T::ONE]) {
            let bad_w = [T::ONE, s, T::ONE];
            let r = run(&nodes, &bad_w, 3, 3, 6);
            if s.is_nan() || s <= T::ZERO || !s.is_finite() {
                assert!(r.is_err(), "{nm} weight {s:?}");
            }
            let bad_n = [T::ZERO, s, T::TWO];
            let _ = run(&bad_n, &w, 3, 3, 6);
        }
        // All nodes equal: fewer support points than requested coefficients.
        let same = [T::ONE; 3];
        let _ = run(&same, &w, 3, 3, 6);
        let _ = run(&same, &w, 1, 1, 2);
    }
}
#[test]
fn recurrence_input_slices() {
    recurrence_input_slices_body::<f64>();
    recurrence_input_slices_body::<f32>();
}
}
