// Written by tools/gen_uncertain_rest.py from tools/uncertain_rest.tsv. Do not edit.
//! Monte Carlo test with a fixed seed for each generated form.
use ricemath_orthopoly::uncertain::Measured;

struct Random(u64);
impl Random {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        f64::from(u32::try_from((z ^ (z >> 31)) >> 32).unwrap()) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (1.0 - self.unit(), self.unit());
        libm::sqrt(-2.0 * libm::log(a)) * libm::cos(core::f64::consts::TAU * b)
    }
}

/// Compares each standard deviation with the spread of 4000 samples;
/// 5 % is more than four times the error of the sample.
fn check<const N: usize, const M: usize>(
    name: &str,
    x: [f64; N],
    u: [f64; N],
    f: impl Fn(&[f64; N]) -> [f64; M],
    got: [(f64, f64); M],
) {
    let mut random = Random(20_261_226);
    let centre = f(&x);
    let (mut sum, mut square) = ([0.0; M], [0.0; M]);
    let n = 4000.0;
    for _ in 0..4000 {
        let mut y = x;
        for (a, s) in y.iter_mut().zip(&u) {
            *a += s * random.normal();
        }
        for (j, v) in f(&y).iter().enumerate() {
            let d = v - centre[j];
            sum[j] += d;
            square[j] += d * d;
        }
    }
    for j in 0..M {
        let spread = libm::sqrt((square[j] - sum[j] * sum[j] / n) / (n - 1.0));
        assert_eq!(got[j].0.to_bits(), centre[j].to_bits(), "{name}: value {j}");
        assert!(
            (got[j].1 - spread).abs() <= 0.05 * spread + 1e-300,
            "{name}: result {j}: {} and {spread}",
            got[j].1
        );
    }
}

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

#[test]
fn assoc_legendre_p_u_agrees_with_monte_carlo() {
    let r = ricemath_orthopoly::uncertain_rest::assoc_legendre_p_u(
        3,
        1,
        m(0.3, 0.001),
        ricemath_orthopoly::assoc_legendre::Phase::CondonShortley,
    )
    .unwrap();
    let f = |[a2]: &[f64; 1]| {
        [ricemath_orthopoly::assoc_legendre::assoc_legendre_p(
            3,
            1,
            *a2,
            ricemath_orthopoly::assoc_legendre::Phase::CondonShortley,
        )
        .unwrap()]
    };
    check(
        "assoc_legendre_p",
        [0.3],
        [0.001],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn assoc_legendre_p_orthonormal_u_agrees_with_monte_carlo() {
    let r = ricemath_orthopoly::uncertain_rest::assoc_legendre_p_orthonormal_u(
        3,
        1,
        m(0.3, 0.001),
        ricemath_orthopoly::assoc_legendre::Phase::Omitted,
    )
    .unwrap();
    let f = |[a2]: &[f64; 1]| {
        [
            ricemath_orthopoly::assoc_legendre::assoc_legendre_p_orthonormal(
                3,
                1,
                *a2,
                ricemath_orthopoly::assoc_legendre::Phase::Omitted,
            )
            .unwrap(),
        ]
    };
    check(
        "assoc_legendre_p_orthonormal",
        [0.3],
        [0.001],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn assoc_legendre_p_schmidt_u_agrees_with_monte_carlo() {
    let r = ricemath_orthopoly::uncertain_rest::assoc_legendre_p_schmidt_u(
        3,
        1,
        m(0.3, 0.001),
        ricemath_orthopoly::assoc_legendre::Phase::Omitted,
    )
    .unwrap();
    let f = |[a2]: &[f64; 1]| {
        [
            ricemath_orthopoly::assoc_legendre::assoc_legendre_p_schmidt(
                3,
                1,
                *a2,
                ricemath_orthopoly::assoc_legendre::Phase::Omitted,
            )
            .unwrap(),
        ]
    };
    check(
        "assoc_legendre_p_schmidt",
        [0.3],
        [0.001],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn assoc_legendre_p_with_dtheta_u_agrees_with_monte_carlo() {
    let r = ricemath_orthopoly::uncertain_rest::assoc_legendre_p_with_dtheta_u(
        3,
        1,
        m(0.9, 0.005),
        ricemath_orthopoly::assoc_legendre::Phase::CondonShortley,
    )
    .unwrap();
    let f = |[a2]: &[f64; 1]| {
        let (p, q) = ricemath_orthopoly::assoc_legendre::assoc_legendre_p_with_dtheta(
            3,
            1,
            *a2,
            ricemath_orthopoly::assoc_legendre::Phase::CondonShortley,
        )
        .unwrap();
        [p, q]
    };
    check(
        "assoc_legendre_p_with_dtheta",
        [0.9],
        [0.005],
        f,
        r.map(|r| (r.value, r.std_dev)),
    );
}

#[test]
fn assoc_legendre_p_orthonormal_with_dtheta_u_agrees_with_monte_carlo() {
    let r = ricemath_orthopoly::uncertain_rest::assoc_legendre_p_orthonormal_with_dtheta_u(
        3,
        1,
        m(0.9, 0.005),
        ricemath_orthopoly::assoc_legendre::Phase::Omitted,
    )
    .unwrap();
    let f = |[a2]: &[f64; 1]| {
        let (p, q) = ricemath_orthopoly::assoc_legendre::assoc_legendre_p_orthonormal_with_dtheta(
            3,
            1,
            *a2,
            ricemath_orthopoly::assoc_legendre::Phase::Omitted,
        )
        .unwrap();
        [p, q]
    };
    check(
        "assoc_legendre_p_orthonormal_with_dtheta",
        [0.9],
        [0.005],
        f,
        r.map(|r| (r.value, r.std_dev)),
    );
}

#[test]
fn assoc_legendre_p_schmidt_with_dtheta_u_agrees_with_monte_carlo() {
    let r = ricemath_orthopoly::uncertain_rest::assoc_legendre_p_schmidt_with_dtheta_u(
        3,
        1,
        m(0.9, 0.005),
        ricemath_orthopoly::assoc_legendre::Phase::Omitted,
    )
    .unwrap();
    let f = |[a2]: &[f64; 1]| {
        let (p, q) = ricemath_orthopoly::assoc_legendre::assoc_legendre_p_schmidt_with_dtheta(
            3,
            1,
            *a2,
            ricemath_orthopoly::assoc_legendre::Phase::Omitted,
        )
        .unwrap();
        [p, q]
    };
    check(
        "assoc_legendre_p_schmidt_with_dtheta",
        [0.9],
        [0.005],
        f,
        r.map(|r| (r.value, r.std_dev)),
    );
}

#[test]
fn complex_spherical_harmonic_u_agrees_with_monte_carlo() {
    let r = ricemath_orthopoly::uncertain_rest::complex_spherical_harmonic_u(
        3,
        1,
        m(0.9, 0.005),
        m(0.4, 0.005),
        ricemath_orthopoly::assoc_legendre::Phase::CondonShortley,
    )
    .unwrap();
    let f = |[a2, a3]: &[f64; 2]| {
        let (p, q) = ricemath_orthopoly::assoc_legendre::complex_spherical_harmonic(
            3,
            1,
            *a2,
            *a3,
            ricemath_orthopoly::assoc_legendre::Phase::CondonShortley,
        )
        .unwrap();
        [p, q]
    };
    check(
        "complex_spherical_harmonic",
        [0.9, 0.4],
        [0.005, 0.005],
        f,
        r.map(|r| (r.value, r.std_dev)),
    );
}

#[test]
fn real_spherical_harmonic_u_agrees_with_monte_carlo() {
    let r = ricemath_orthopoly::uncertain_rest::real_spherical_harmonic_u(
        3,
        1,
        m(0.9, 0.005),
        m(0.4, 0.005),
        ricemath_orthopoly::assoc_legendre::Phase::CondonShortley,
    )
    .unwrap();
    let f = |[a2, a3]: &[f64; 2]| {
        [ricemath_orthopoly::assoc_legendre::real_spherical_harmonic(
            3,
            1,
            *a2,
            *a3,
            ricemath_orthopoly::assoc_legendre::Phase::CondonShortley,
        )
        .unwrap()]
    };
    check(
        "real_spherical_harmonic",
        [0.9, 0.4],
        [0.005, 0.005],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn chebyshev_u_u_agrees_with_monte_carlo() {
    let r = ricemath_orthopoly::uncertain_rest::chebyshev_u_u(4, m(0.3, 0.001)).unwrap();
    let f = |[a1]: &[f64; 1]| [ricemath_orthopoly::chebyshev::chebyshev_u(4, *a1).unwrap()];
    check("chebyshev_u", [0.3], [0.001], f, [(r.value, r.std_dev)]);
}

#[test]
fn zernike_radial_u_agrees_with_monte_carlo() {
    let r = ricemath_orthopoly::uncertain_rest::zernike_radial_u(4, 2, m(0.6, 0.002)).unwrap();
    let f = |[a2]: &[f64; 1]| [ricemath_orthopoly::zernike::zernike_radial(4, 2, *a2).unwrap()];
    check("zernike_radial", [0.6], [0.002], f, [(r.value, r.std_dev)]);
}

#[test]
fn zernike_radial_with_derivative_u_agrees_with_monte_carlo() {
    let r =
        ricemath_orthopoly::uncertain_rest::zernike_radial_with_derivative_u(4, 2, m(0.6, 0.002))
            .unwrap();
    let f = |[a2]: &[f64; 1]| {
        let (p, q) =
            ricemath_orthopoly::zernike::zernike_radial_with_derivative(4, 2, *a2).unwrap();
        [p, q]
    };
    check(
        "zernike_radial_with_derivative",
        [0.6],
        [0.002],
        f,
        r.map(|r| (r.value, r.std_dev)),
    );
}

#[test]
fn zernike_u_agrees_with_monte_carlo() {
    let r = ricemath_orthopoly::uncertain_rest::zernike_u(
        4,
        2,
        m(0.6, 0.002),
        m(0.5, 0.002),
        ricemath_orthopoly::zernike::Normalisation::Unit,
    )
    .unwrap();
    let f = |[a2, a3]: &[f64; 2]| {
        [ricemath_orthopoly::zernike::zernike(
            4,
            2,
            *a2,
            *a3,
            ricemath_orthopoly::zernike::Normalisation::Unit,
        )
        .unwrap()]
    };
    check(
        "zernike",
        [0.6, 0.5],
        [0.002, 0.002],
        f,
        [(r.value, r.std_dev)],
    );
}
