//! Tests of the uncertain forms (`_u`, `_propagate`) of the polynomial evaluators.
//!
//! The reference gradients are in `tests/data/uncertain_reference.tsv`, written by
//! `tools/oracle/uncertain_reference.py` (mpmath, 50 digits). Tolerance: relative 1e-9 (absolute
//! 1e-9 for a reference below 1). No function needs a larger one.

use ricemath_orthopoly::*;
use std::fs;
use std::path::Path;

type G = (Vec<f64>, Vec<f64>);

fn pair_grads<const N: usize>(r: Result<PropagatedPair<f64, N>, UncertainError>) -> G {
    let r = r.unwrap();
    (
        r.value.unwrap().gradient.to_vec(),
        r.derivative.unwrap().gradient.to_vec(),
    )
}

fn grads(name: &str, n: usize, v: &[f64]) -> G {
    let s1 = [0.1];
    let s2 = [0.1; 2];
    let s3 = [0.1; 3];
    match name {
        "chebyshev_t" => pair_grads(chebyshev_t_with_derivative_propagate(n, &[v[0]], &s1, None)),
        "chebyshev_u" => pair_grads(chebyshev_u_with_derivative_propagate(n, &[v[0]], &s1, None)),
        "hermite_h" => pair_grads(hermite_h_with_derivative_propagate(n, &[v[0]], &s1, None)),
        "hermite_he" => pair_grads(hermite_he_with_derivative_propagate(n, &[v[0]], &s1, None)),
        "laguerre_l" => pair_grads(laguerre_l_with_derivative_propagate(n, &[v[0]], &s1, None)),
        "legendre_p" => pair_grads(legendre_p_with_derivative_propagate(n, &[v[0]], &s1, None)),
        "gegenbauer_c" => pair_grads(gegenbauer_c_with_derivative_propagate(
            n,
            &[v[0], v[1]],
            &s2,
            None,
        )),
        "gen_laguerre_l" => pair_grads(gen_laguerre_l_with_derivative_propagate(
            n,
            &[v[0], v[1]],
            &s2,
            None,
        )),
        "jacobi_p" => pair_grads(jacobi_p_with_derivative_propagate(
            n,
            &[v[0], v[1], v[2]],
            &s3,
            None,
        )),
        _ => panic!("unknown function {name}"),
    }
}

/// The gradient of the single-output form, when the plain function has one.
fn single_grad(name: &str, n: usize, v: &[f64]) -> Option<Vec<f64>> {
    let s1 = [0.1];
    let s2 = [0.1; 2];
    let s3 = [0.1; 3];
    let g = |r: Result<Propagated<f64, 1>, UncertainError>| r.unwrap().gradient.to_vec();
    let g2 = |r: Result<Propagated<f64, 2>, UncertainError>| r.unwrap().gradient.to_vec();
    Some(match name {
        "chebyshev_t" => g(chebyshev_t_propagate(n, &[v[0]], &s1, None)),
        "hermite_h" => g(hermite_h_propagate(n, &[v[0]], &s1, None)),
        "hermite_he" => g(hermite_he_propagate(n, &[v[0]], &s1, None)),
        "laguerre_l" => g(laguerre_l_propagate(n, &[v[0]], &s1, None)),
        "legendre_p" => g(legendre_p_propagate(n, &[v[0]], &s1, None)),
        "gegenbauer_c" => g2(gegenbauer_c_propagate(n, &[v[0], v[1]], &s2, None)),
        "gen_laguerre_l" => g2(gen_laguerre_l_propagate(n, &[v[0], v[1]], &s2, None)),
        "jacobi_p" => jacobi_p_propagate(n, &[v[0], v[1], v[2]], &s3, None)
            .unwrap()
            .gradient
            .to_vec(),
        _ => return None,
    })
}

fn close(got: f64, want: f64) -> bool {
    (got - want).abs() <= 1e-9 * want.abs().max(1.0)
}

#[test]
fn reference_gradients_agree_with_mpmath() {
    // Given each row of the mpmath reference, when replayed, then each partial derivative agrees.
    let text = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/uncertain_reference.tsv"),
    )
    .unwrap();
    let mut rows = 0;
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        if line.starts_with("recurrence_") {
            // Replayed by tests/uncertain_recurrence_coefficients.rs (no x input).
            continue;
        }
        let f: Vec<&str> = line.split('\t').collect();
        let n: usize = f[2].parse().unwrap();
        let inputs: Vec<f64> = f[3].split(',').map(|v| v.parse().unwrap()).collect();
        let want: Vec<f64> = f[4].split(',').map(|v| v.parse().unwrap()).collect();
        let (gv, gd) = grads(f[0], n, &inputs);
        let got = if f[1] == "value" { &gv } else { &gd };
        for (i, (a, b)) in got.iter().zip(&want).enumerate() {
            assert!(close(*a, *b), "{line}: partial {i}: got {a}, want {b}");
        }
        if f[1] == "value" {
            if let Some(s) = single_grad(f[0], n, &inputs) {
                assert_eq!(s, gv, "{line}: single form");
            }
        }
        rows += 1;
    }
    assert!(rows > 500, "rows = {rows}");
}

#[test]
fn value_bits_equal_plain_and_exact_inputs_give_zero() {
    // Given a point, when the _u form runs, then the value has the plain bits; exact inputs give std_dev 0.
    for n in [0, 1, 4, 9] {
        let m = |v: f64| Measured::new(v, 0.01).unwrap();
        let e = Measured::exact;
        let r = jacobi_p_u(n, m(0.5), m(0.25), m(0.3)).unwrap();
        assert_eq!(
            r.value.to_bits(),
            jacobi_p(n, 0.5_f64, 0.25, 0.3).unwrap().to_bits()
        );
        assert!(r.std_dev > 0.0 || n == 0);
        let z = jacobi_p_u(n, e(0.5), e(0.25), e(0.3)).unwrap();
        assert_eq!(z.std_dev, 0.0);
        let h = hermite_he_u(n, m(0.7)).unwrap();
        assert_eq!(h.value.to_bits(), hermite_he(n, 0.7_f64).unwrap().to_bits());
        let t = chebyshev_t_with_derivative_u(n, e(0.7)).unwrap();
        assert_eq!(t.value.unwrap().std_dev, 0.0);
        assert_eq!(t.derivative.unwrap().std_dev, 0.0);
        let g = gegenbauer_c_u(n, m(1.5), m(0.2)).unwrap();
        assert_eq!(
            g.value.to_bits(),
            gegenbauer_c(n, 1.5_f64, 0.2).unwrap().to_bits()
        );
        let f = laguerre_l_u(n, m(0.5_f64)).unwrap();
        assert_eq!(f.value.to_bits(), laguerre_l(n, 0.5_f64).unwrap().to_bits());
        let f32r = legendre_p_u(n, Measured::new(0.5_f32, 0.01).unwrap()).unwrap();
        assert_eq!(
            f32r.value.to_bits(),
            legendre_p(n, 0.5_f32).unwrap().to_bits()
        );
    }
}

#[test]
fn near_limit_warns_and_names_the_input() {
    // Given a nominal point within 2 std_dev of a limit, when the _u form runs, then it warns.
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let w = |r: Uncertain<f64>| r.warning.map(|w| w.input);
    assert_eq!(
        w(gen_laguerre_l_u(3, m(-0.9, 0.06), m(0.5, 0.0)).unwrap()),
        Some("alpha")
    );
    assert_eq!(
        w(gen_laguerre_l_u(3, m(-0.9, 0.04), m(0.5, 0.0)).unwrap()),
        None
    );
    assert_eq!(
        w(gegenbauer_c_u(3, m(-0.45, 0.03), m(0.5, 0.0)).unwrap()),
        Some("lambda")
    );
    assert_eq!(
        w(gegenbauer_c_u(3, m(0.01, 0.01), m(0.5, 0.0)).unwrap()),
        Some("lambda")
    );
    assert_eq!(
        w(jacobi_p_u(3, m(0.5, 0.0), m(-0.95, 0.03), m(0.5, 0.1)).unwrap()),
        Some("beta")
    );
    assert_eq!(
        w(jacobi_p_u(3, m(-0.95, 0.03), m(0.5, 0.0), m(0.5, 0.1)).unwrap()),
        Some("alpha")
    );
    assert_eq!(
        w(jacobi_p_u(3, m(0.5, 0.1), m(0.5, 0.1), m(0.5, 0.1)).unwrap()),
        None
    );
    // A nominal value outside the range is an error, as in the plain call.
    assert!(matches!(
        jacobi_p_u(3, m(-1.0, 0.1), m(0.5, 0.0), m(0.5, 0.1)),
        Err(UncertainError::Plain(_))
    ));
    let shown = gegenbauer_c_u(3, m(0.01, 0.01), m(0.5, 0.0))
        .unwrap()
        .to_string();
    assert!(shown.ends_with("(warning: near_limit: lambda)"), "{shown}");
}

#[test]
fn gegenbauer_corner_at_lambda_zero_keeps_the_full_gradient() {
    // Given lambda near the hole 0, when the _u form runs, then the std_dev is the smooth continuation.
    let a = gegenbauer_c_with_derivative_propagate(4, &[0.001, 0.25], &[0.01, 0.0], None).unwrap();
    let b = gegenbauer_c_with_derivative_propagate(4, &[-0.001, 0.25], &[0.01, 0.0], None).unwrap();
    let (a, b) = (a.value.unwrap(), b.value.unwrap());
    assert!((a.output.std_dev - b.output.std_dev).abs() < 0.05 * a.output.std_dev);
    assert!(a.output.warning.is_some() && b.output.warning.is_some());
    // The reference slope at lambda = 0, n = 4, x = 0.25 is 0.265_625 (docs/uncertainty-scope.md).
    assert!((a.gradient[0] - 0.265_625).abs() < 1e-2);
}

#[test]
fn bad_inputs_are_errors() {
    // Given a bad std_dev or correlation matrix, when used, then the error names the cause.
    for s in [-1.0, f64::INFINITY, f64::NAN] {
        let e = Measured::new(1.0, s).unwrap_err();
        assert_eq!(e.to_string(), "std_dev is negative, infinite or NaN");
        let e = legendre_p_propagate(2, &[0.5], &[s], None).unwrap_err();
        assert_eq!(
            e.to_string(),
            "std_dev of input `x` is negative, infinite or NaN"
        );
    }
    let sd = [0.1, 0.1];
    let v = [1.5, 0.3];
    let bad = |r: [[f64; 2]; 2]| {
        gegenbauer_c_propagate(2, &v, &sd, Some(&r))
            .unwrap_err()
            .to_string()
    };
    assert_eq!(
        bad([[1.0, 0.5], [0.4, 1.0]]),
        "correlation matrix is not symmetric"
    );
    assert_eq!(
        bad([[0.9, 0.0], [0.0, 1.0]]),
        "correlation matrix has a diagonal other than 1"
    );
    assert_eq!(
        bad([[1.0, 1.1], [1.1, 1.0]]),
        "correlation matrix is not positive semidefinite"
    );
    assert!(gegenbauer_c_propagate(2, &v, &sd, Some(&[[1.0, 1.0], [1.0, 1.0]])).is_ok());
}

#[test]
fn overflow_is_unavailable_never_infinite() {
    // Given an order that overflows, when the _u form runs, then it is an error or unavailable, never an infinite std_dev.
    let r = chebyshev_t_with_derivative_u(2000, Measured::new(3.0, 0.1).unwrap());
    match r {
        Ok(v) => assert!(v.value.is_err() && v.derivative.is_err()),
        Err(e) => assert!(matches!(e, UncertainError::Unavailable(_))),
    }
    assert!(matches!(
        chebyshev_t_u(2000, Measured::new(3.0, 0.1).unwrap()),
        Err(UncertainError::Unavailable(_))
    ));
}

struct Rng(u64);
impl Rng {
    fn uniform(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        // The top 53 bits as two exact halves, so no `as` cast is needed.
        let m = self.0 >> 11;
        let hi = f64::from(u32::try_from(m >> 32).unwrap());
        let lo = f64::from(u32::try_from(m & 0xFFFF_FFFF).unwrap());
        (hi * 4_294_967_296.0 + lo + 0.5) / 9_007_199_254_740_992.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (self.uniform(), self.uniform());
        (-2.0 * a.ln()).sqrt() * (2.0 * core::f64::consts::PI * b).cos()
    }
}

/// Sample standard deviation of `f(draw)` over 100000 fixed-seed draws.
fn monte_carlo(seed: u64, mut f: impl FnMut(&mut Rng) -> f64) -> f64 {
    let mut rng = Rng(seed);
    let (mut s, mut s2) = (0.0, 0.0);
    let k = 100_000_i32;
    let kf = f64::from(k);
    for _ in 0..k {
        let y = f(&mut rng);
        s += y;
        s2 += y * y;
    }
    let mean = s / kf;
    ((s2 / kf - mean * mean) * kf / (kf - 1.0)).sqrt()
}

fn within(got: f64, mc: f64, what: &str) {
    // 100000 draws give about 0.2 percent of sampling noise; the bound is 2 percent each way.
    assert!(
        got >= 0.98 * mc && got <= 1.02 * mc,
        "{what}: got {got}, Monte Carlo {mc}"
    );
}

#[test]
fn monte_carlo_agrees_for_five_functions() {
    let (x0, sx) = (0.3, 1e-3);
    let n = 6;
    let r = hermite_h_u(n, Measured::new(x0, sx).unwrap()).unwrap();
    within(
        r.std_dev,
        monte_carlo(1, |g| hermite_h(n, x0 + sx * g.normal()).unwrap()),
        "hermite_h",
    );
    let r = legendre_p_with_derivative_u(n, Measured::new(x0, sx).unwrap()).unwrap();
    within(
        r.derivative.unwrap().std_dev,
        monte_carlo(2, |g| {
            legendre_p_with_derivative(n, x0 + sx * g.normal())
                .unwrap()
                .1
        }),
        "legendre_p derivative",
    );
    let (l0, sl) = (1.5, 1e-3);
    let r = gegenbauer_c_u(
        n,
        Measured::new(l0, sl).unwrap(),
        Measured::new(x0, sx).unwrap(),
    )
    .unwrap();
    within(
        r.std_dev,
        monte_carlo(3, |g| {
            gegenbauer_c(n, l0 + sl * g.normal(), x0 + sx * g.normal()).unwrap()
        }),
        "gegenbauer_c",
    );
    let r = gen_laguerre_l_u(
        n,
        Measured::new(0.5, sl).unwrap(),
        Measured::new(x0, sx).unwrap(),
    )
    .unwrap();
    within(
        r.std_dev,
        monte_carlo(4, |g| {
            gen_laguerre_l(n, 0.5 + sl * g.normal(), x0 + sx * g.normal()).unwrap()
        }),
        "gen_laguerre_l",
    );
    // Correlated inputs: alpha and beta with correlation 0.8, x independent.
    let (a0, b0, rho) = (0.5, 0.25, 0.8_f64);
    let sd = [1e-3, 2e-3, 1e-3];
    let corr = [[1.0, rho, 0.0], [rho, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let p = jacobi_p_propagate(n, &[a0, b0, x0], &sd, Some(&corr)).unwrap();
    let mc = monte_carlo(5, |g| {
        let (z1, z2, z3) = (g.normal(), g.normal(), g.normal());
        let zb = rho * z1 + (1.0 - rho * rho).sqrt() * z2;
        jacobi_p(n, a0 + sd[0] * z1, b0 + sd[1] * zb, x0 + sd[2] * z3).unwrap()
    });
    within(p.output.std_dev, mc, "jacobi_p correlated");
    let independent = jacobi_p_u(
        n,
        Measured::new(a0, sd[0]).unwrap(),
        Measured::new(b0, sd[1]).unwrap(),
        Measured::new(x0, sd[2]).unwrap(),
    )
    .unwrap();
    assert!((independent.std_dev - p.output.std_dev).abs() > 1e-6 * p.output.std_dev);
}

#[test]
fn f32_forms_round_once() {
    // Given f32 inputs, when the _u form runs, then the std_dev is the f64 calculation rounded once.
    let x = Measured::new(0.5_f32, 0.01_f32).unwrap();
    let r = laguerre_l_u(5, x).unwrap();
    let d = laguerre_l_u(5, Measured::new(0.5_f64, f64::from(0.01_f32)).unwrap()).unwrap();
    assert_eq!(r.std_dev, <f32 as Float>::from_f64(d.std_dev));
}
