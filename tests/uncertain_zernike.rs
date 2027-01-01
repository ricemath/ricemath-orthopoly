//! The wavefront form with uncertainty against a Monte Carlo run with a fixed seed.
use ricemath_orthopoly::uncertain::Measured;
use ricemath_orthopoly::uncertain_zernike::zernike_wavefront_u;
use ricemath_orthopoly::zernike::{IndexOrder, Normalisation, zernike_wavefront};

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

const COEFFS: [f64; 6] = [0.1, 0.2, -0.3, 0.5, 0.25, -0.4];

fn plain(rho: f64, theta: f64) -> f64 {
    zernike_wavefront(&COEFFS, IndexOrder::Osa, Normalisation::Unit, rho, theta).unwrap()
}

#[test]
fn zernike_wavefront_u_agrees_with_monte_carlo() {
    let (rho, theta, sr, st) = (0.6, 0.5, 0.002, 0.002);
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let r = zernike_wavefront_u(
        &COEFFS,
        IndexOrder::Osa,
        Normalisation::Unit,
        m(rho, sr),
        m(theta, st),
    )
    .unwrap();
    assert_eq!(r.value.to_bits(), plain(rho, theta).to_bits());
    let mut random = Random(20_261_226);
    let centre = plain(rho, theta);
    let (mut sum, mut square, n) = (0.0, 0.0, 4000.0);
    for _ in 0..4000 {
        let d = plain(rho + sr * random.normal(), theta + st * random.normal()) - centre;
        sum += d;
        square += d * d;
    }
    let spread = libm::sqrt((square - sum * sum / n) / (n - 1.0));
    assert!(
        (r.std_dev - spread).abs() <= 0.05 * spread,
        "{} {spread}",
        r.std_dev
    );
}

#[test]
fn zernike_wavefront_u_refuses_a_point_outside_the_disc() {
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let r = zernike_wavefront_u(
        &COEFFS,
        IndexOrder::Osa,
        Normalisation::Unit,
        m(1.5, 0.01),
        m(0.5, 0.01),
    );
    assert!(r.is_err());
}
