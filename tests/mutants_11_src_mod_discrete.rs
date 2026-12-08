//! Temporary dump.
use ricemath_orthopoly::lanczos;

#[test]
fn dump() {
    let xs = [-0.0_f64, 0.0, -1.0, 1.0, 2.0, f64::MAX, -f64::MAX, 5e-324];
    let ws = [1.0_f64, 3.0, f64::MAX, 5e-324];
    let mut out = String::new();
    for n in 2..=4_usize {
        for code in 0..(32_usize.pow(n as u32)) {
            let (mut x, mut w, mut c) = ([0.0; 4], [0.0; 4], code);
            for i in 0..n {
                x[i] = xs[c % 8];
                w[i] = ws[(c % 32) / 8];
                c /= 32;
            }
            let (mut a, mut b, mut work) = ([0.0; 4], [0.0; 4], [0.0; 8]);
            lanczos(&x[..n], &w[..n], &mut a[..n], &mut b[..n], &mut work[..2 * n]).unwrap();
            let bits = |v: &f64| if v.is_nan() { 1 } else { v.to_bits() };
            out += &format!("{:?} {:?} {:?} {:?}\n", &x[..n], &w[..n], a.map(|v| bits(&v)), b.map(|v| bits(&v)));
        }
    }
    std::fs::write("target/dump11.txt", out).unwrap();
}
