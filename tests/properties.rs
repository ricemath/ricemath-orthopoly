#![doc = "Fixed-seed property tests: parity, special values, derivative identities, rule exactness, weight sums and recurrence round trips, in f64 and f32."]

use ricemath_orthopoly::*;

/// Fixed-seed xorshift64 generator (one seed per property).
struct XorShift64(u64);

impl XorShift64 {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    /// A value in [0, 1).
    fn unit(&mut self) -> f64 {
        exact_f64(self.next_u64() >> 11) / exact_f64(1u64 << 53)
    }
    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }
    /// An order in 0..=max.
    fn order(&mut self, max: usize) -> usize {
        usize::try_from(self.next_u64() % (u64::try_from(max).unwrap() + 1)).unwrap()
    }
}

/// `v` as `f64`, exact for `v <= 2^53`: both halves convert without loss and the sum fits.
fn exact_f64(v: u64) -> f64 {
    let high = u32::try_from(v >> 32).unwrap();
    let low = u32::try_from(v & u64::from(u32::MAX)).unwrap();
    f64::from(high) * 4_294_967_296.0 + f64::from(low)
}

const CASES: usize = 2000;

fn t<T: Float>(v: f64) -> T {
    T::from_f64(v)
}
fn eps<T: Float>() -> f64 {
    T::EPSILON.to_f64()
}
fn same<T: Float>(a: T, b: T) -> bool {
    // `==` so that +0 and -0 agree; any other value must match bit for bit.
    a == b || a.to_f64().to_bits() == b.to_f64().to_bits()
}
fn sign(n: usize) -> f64 {
    if n % 2 == 0 { 1.0 } else { -1.0 }
}
fn close(what: &str, got: f64, want: f64, tol: f64) {
    assert!(
        (got - want).abs() <= tol,
        "{what}: got {got:e}, want {want:e}, tol {tol:e}"
    );
}
/// The fixture magnitude `(n + 1) * max_{k <= n} |p_k|` from an `_all` table.
fn mag(all: &[f64]) -> f64 {
    f64::from(u32::try_from(all.len()).unwrap()) * all.iter().fold(0.0_f64, |m, v| m.max(v.abs()))
}
fn table<T: Float>(n: usize, f: impl Fn(&mut [T])) -> Vec<f64> {
    let mut out = vec![T::ZERO; n + 1];
    f(&mut out);
    out.iter().map(|v| v.to_f64()).collect()
}

/// Defines `mod <name>` with tests `f64` and `f32` that run `<name>::<T>(rng)`.
macro_rules! property {
    ($name:ident, $seed:expr) => {
        mod $name {
            #[test]
            fn f64() {
                super::$name::<f64>(&mut super::XorShift64($seed));
            }
            #[test]
            fn f32() {
                super::$name::<f32>(&mut super::XorShift64($seed ^ 0x9E37_79B9_7F4A_7C15));
            }
        }
    };
}

// Law: the recurrences of these families are odd/even in x for fixed n, so
// p_n(-x) = (-1)^n p_n(x) holds bit for bit (the weight is even).
fn parity<T: Float>(r: &mut XorShift64) {
    for _ in 0..CASES {
        let (n, x) = (r.order(40), t::<T>(r.range(-1.0, 1.0)));
        let (l, a) = (t::<T>(r.range(0.01, 4.0)), t::<T>(r.range(-0.9, 4.0)));
        let s = sign(n);
        let pairs: [(T, T); 7] = [
            (legendre_p(n, x).unwrap(), legendre_p(n, -x).unwrap()),
            (chebyshev_t(n, x).unwrap(), chebyshev_t(n, -x).unwrap()),
            (chebyshev_u(n, x).unwrap(), chebyshev_u(n, -x).unwrap()),
            (hermite_h(n, x).unwrap(), hermite_h(n, -x).unwrap()),
            (hermite_he(n, x).unwrap(), hermite_he(n, -x).unwrap()),
            (
                gegenbauer_c(n, l, x).unwrap(),
                gegenbauer_c(n, l, -x).unwrap(),
            ),
            (
                jacobi_p(n, a, a, x).unwrap(),
                jacobi_p(n, a, a, -x).unwrap(),
            ),
        ];
        for (i, (p, q)) in pairs.iter().enumerate() {
            assert!(same(*q, t::<T>(s) * *p), "parity {i} n={n} x={x}");
        }
    }
}
property!(parity, 0x1001);

// Law: the Jacobi weight (1-x)^a (1+x)^b maps to (1-x)^b (1+x)^a under x -> -x,
// so P_n^(a,b)(-x) = (-1)^n P_n^(b,a)(x). Rounding differs, so use the fixture tolerance.
fn jacobi_reflection<T: Float>(r: &mut XorShift64) {
    for _ in 0..CASES {
        let (n, x) = (r.order(40), t::<T>(r.range(-1.0, 1.0)));
        let (a, b) = (t::<T>(r.range(-0.99, 4.0)), t::<T>(r.range(-0.99, 4.0)));
        let m = mag(&table::<T>(n, |o| jacobi_p_all(b, a, x, o).unwrap()));
        let (p, q) = (
            jacobi_p(n, a, b, -x).unwrap(),
            jacobi_p(n, b, a, x).unwrap(),
        );
        close(
            "reflection",
            p.to_f64(),
            sign(n) * q.to_f64(),
            64.0 * eps::<T>() * m,
        );
    }
}
property!(jacobi_reflection, 0x1002);

// Law: P_n(1) = 1, T_n(1) = 1, U_n(1) = n + 1 (values at the endpoint; no locator copied),
// and T_n(cos t) = cos(n t). The cosine law gets a factor n from the argument rounding.
fn special_values<T: Float>(r: &mut XorShift64) {
    let (one, e) = (T::ONE, eps::<T>());
    for _ in 0..CASES {
        let n = r.order(40);
        let nf = f64::from(u32::try_from(n + 1).unwrap());
        close(
            "P_n(1)",
            legendre_p(n, one).unwrap().to_f64(),
            1.0,
            64.0 * e * nf,
        );
        close(
            "T_n(1)",
            chebyshev_t(n, one).unwrap().to_f64(),
            1.0,
            64.0 * e * nf,
        );
        close(
            "U_n(1)",
            chebyshev_u(n, one).unwrap().to_f64(),
            nf,
            64.0 * e * nf * nf,
        );
        let th = t::<T>(r.range(0.0, core::f64::consts::PI));
        let want = (t::<T>(f64::from(u32::try_from(n).unwrap())) * th)
            .cos()
            .to_f64();
        let got = chebyshev_t(n, th.cos()).unwrap().to_f64();
        close("T_n(cos t)", got, want, 64.0 * e * nf * nf);
    }
}
property!(special_values, 0x1003);

fn check_all_value<T: Float>(
    value: T,
    single: T,
    derivative_value: T,
    derivative_single: T,
    k: usize,
) {
    assert!(same(value, single), "all vs single k={k}");
    assert!(
        same(derivative_value, derivative_single),
        "derivative value k={k}"
    );
}

macro_rules! all_vs_single {
    ($out:ident, $m:ident, $all:expr, $one:expr, $der:expr) => {{
        let mut $out = vec![T::ZERO; $m + 1];
        $all.unwrap();
        for (k, v) in $out.iter().enumerate() {
            let $m = k;
            let single = $one.unwrap();
            let derivative_value = $der.unwrap().0;
            let derivative_single = $one.unwrap();
            check_all_value(*v, single, derivative_value, derivative_single, k);
        }
    }};
}

// Law: `_all` and the single-order routine run the same recurrence, so the values
// agree bit for bit; `_with_derivative` returns the same value.
fn all_matches_single<T: Float>(r: &mut XorShift64) {
    for _ in 0..CASES {
        let (m, x) = (r.order(40), t::<T>(r.range(-1.0, 1.0)));
        let l = t::<T>(r.range(0.01, 4.0));
        let (a, b) = (t::<T>(r.range(-0.9, 4.0)), t::<T>(r.range(-0.9, 4.0)));
        all_vs_single! {o, m, legendre_p_all(x, &mut o), legendre_p(m, x), legendre_p_with_derivative(m, x)}
        all_vs_single! {o, m, chebyshev_t_all(x, &mut o), chebyshev_t(m, x), chebyshev_t_with_derivative(m, x)}
        all_vs_single! {o, m, chebyshev_u_all(x, &mut o), chebyshev_u(m, x), chebyshev_u_with_derivative(m, x)}
        all_vs_single! {o, m, hermite_h_all(x, &mut o), hermite_h(m, x), hermite_h_with_derivative(m, x)}
        all_vs_single! {o, m, hermite_he_all(x, &mut o), hermite_he(m, x), hermite_he_with_derivative(m, x)}
        all_vs_single! {o, m, laguerre_l_all(x, &mut o), laguerre_l(m, x), laguerre_l_with_derivative(m, x)}
        all_vs_single! {o, m, gegenbauer_c_all(l, x, &mut o), gegenbauer_c(m, l, x), gegenbauer_c_with_derivative(m, l, x)}
        all_vs_single! {o, m, jacobi_p_all(a, b, x, &mut o), jacobi_p(m, a, b, x), jacobi_p_with_derivative(m, a, b, x)}
    }
}
property!(all_matches_single, 0x1004);

// Law: (1 - x^2) P_n' = n (P_{n-1} - x P_n) and T_n' = n U_{n-1}. Tolerance scaled by n:
// the derivative recurrence adds n steps of rounding.
fn derivative_identity<T: Float>(r: &mut XorShift64) {
    let e = eps::<T>();
    for _ in 0..CASES {
        let (n, xt) = (1 + r.order(39), t::<T>(r.range(-1.0, 1.0)));
        let x = xt.to_f64();
        let pa = table::<T>(n, |o| legendre_p_all(xt, o).unwrap());
        let (p, d) = legendre_p_with_derivative(n, xt).unwrap();
        let (p, d) = (p.to_f64(), d.to_f64());
        let nf = f64::from(u32::try_from(n).unwrap());
        close(
            "legendre",
            (1.0 - x * x) * d,
            nf * (pa[n - 1] - x * p),
            64.0 * e * mag(&pa) * nf,
        );
        let ua = table::<T>(n, |o| chebyshev_u_all(xt, o).unwrap());
        let d = chebyshev_t_with_derivative(n, xt).unwrap().1.to_f64();
        close("chebyshev", d, nf * ua[n - 1], 64.0 * e * mag(&ua) * nf);
    }
}
property!(derivative_identity, 0x1005);

// Law: Clenshaw summation is linear in the coefficients: it equals sum c_k p_k(x)
// and scaling c by s scales the result by s.
fn series_is_linear<T: Float>(r: &mut XorShift64) {
    let e = eps::<T>();
    for _ in 0..CASES {
        let (len, xt) = (1 + r.order(40), t::<T>(r.range(-1.0, 1.0)));
        let c: Vec<T> = (0..len).map(|_| t(r.range(-1.0, 1.0))).collect();
        let s = r.range(-4.0, 4.0);
        let cs: Vec<T> = c.iter().map(|&v| t::<T>(s) * v).collect();
        let abs: f64 = c.iter().map(|v| v.to_f64().abs()).sum();
        let tol = 64.0 * e * abs * (1.0 + s.abs());
        let ta = table::<T>(len - 1, |o| chebyshev_t_all(xt, o).unwrap());
        let pa = table::<T>(len - 1, |o| legendre_p_all(xt, o).unwrap());
        let sum = |b: &[f64]| c.iter().zip(b).map(|(c, p)| c.to_f64() * p).sum::<f64>();
        let ch = chebyshev_series(&c, xt).unwrap().to_f64();
        let le = legendre_series(&c, xt).unwrap().to_f64();
        close("chebyshev sum", ch, sum(&ta), tol);
        close("legendre sum", le, sum(&pa), tol);
        let chs = chebyshev_series(&cs, xt).unwrap().to_f64();
        let les = legendre_series(&cs, xt).unwrap().to_f64();
        close("chebyshev scale", chs, s * ch, tol);
        close("legendre scale", les, s * le, tol);
    }
}
property!(series_is_linear, 0x1006);

type Rule<T> = (Vec<T>, Vec<T>);

/// Sum w |x|^j and the signed sum w x^j.
fn moment<T: Float>(rule: &Rule<T>, j: usize) -> (f64, f64) {
    let (mut abs, mut sgn) = (0.0, 0.0);
    for (x, w) in rule.0.iter().zip(&rule.1) {
        let mut p = T::ONE;
        for _ in 0..j {
            p = p * *x;
        }
        abs += (w.to_f64() * p.to_f64()).abs();
        sgn += w.to_f64() * p.to_f64();
    }
    (abs, sgn)
}
fn exact<T: Float>(name: &str, rule: &Rule<T>, top: usize) {
    let n = rule.0.len();
    for j in 0..=top {
        let (abs, sgn) = moment(rule, j);
        let want = if j % 2 == 0 {
            2.0 / (f64::from(u32::try_from(j).unwrap()) + 1.0)
        } else {
            0.0
        };
        // k = 64 n: each node and weight carries a few eps of error, summed over n terms.
        let tol = 64.0 * f64::from(u32::try_from(n).unwrap()) * eps::<T>() * abs;
        close(&format!("{name} n={n} j={j}"), sgn, want, tol);
    }
}
fn new_rule<T: Float>(n: usize, f: impl Fn(&mut [T], &mut [T], &mut [T])) -> Rule<T> {
    let (mut x, mut w, mut work) = (vec![T::ZERO; n], vec![T::ZERO; n], vec![T::ZERO; n]);
    f(&mut x, &mut w, &mut work);
    (x, w)
}
fn weight_sum<T: Float>(name: &str, rule: &Rule<T>, f: Family<T>) {
    let n = f64::from(u32::try_from(rule.0.len()).unwrap());
    let sum: f64 = rule.1.iter().map(|w| w.to_f64()).sum();
    let b0 = recurrence_coefficients(f, 0).unwrap().1.to_f64();
    close(name, sum, b0, 64.0 * n * eps::<T>() * b0);
}

// Law: an n-point Gauss rule is exact to degree 2n - 1 (Lobatto 2n - 3, Radau 2n - 2),
// and the weights of each family sum to beta_0 = the integral of the weight.
fn rule_exactness<T: Float>(r: &mut XorShift64) {
    for _ in 0..CASES / 20 {
        let n = 1 + r.order(39);
        let leg = new_rule::<T>(n, |x, w, _| gauss_legendre(x, w).unwrap());
        exact("legendre", &leg, 2 * n - 1);
        let m = n.max(2);
        let lob = new_rule::<T>(m, |x, w, _| gauss_lobatto_legendre(x, w).unwrap());
        exact("lobatto", &lob, 2 * m - 3);
        let rad = new_rule::<T>(n, |x, w, _| gauss_radau_legendre(x, w).unwrap());
        exact("radau", &rad, 2 * n - 2);
    }
    for _ in 0..CASES {
        // small n: the f32 Laguerre weights underflow above about 28 nodes
        let n = 1 + r.order(11);
        let (a, b) = (t::<T>(r.range(-0.9, 3.0)), t::<T>(r.range(-0.9, 3.0)));
        let hh = new_rule::<T>(n, |x, w, k| gauss_hermite(x, w, k).unwrap());
        weight_sum("hermite", &hh, Family::HermiteH);
        let la = new_rule::<T>(n, |x, w, k| gauss_laguerre(x, w, k).unwrap());
        weight_sum("laguerre", &la, Family::Laguerre { alpha: T::ZERO });
        let ja = new_rule::<T>(n, |x, w, k| gauss_jacobi(a, b, x, w, k).unwrap());
        weight_sum("jacobi", &ja, Family::Jacobi { alpha: a, beta: b });
    }
}
property!(rule_exactness, 0x1007);

// Law: an even weight gives nodes x_i = -x_{n-1-i} and equal mirrored weights; nodes
// rise strictly and weights are positive. Tolerances: 256 eps s (nodes); 64 n^2 eps w (weights: the
// Golub-Welsch weights of Hermite and Gegenbauer carry an eigenvector error that grows like n^2).
fn rule_symmetry<T: Float>(r: &mut XorShift64) {
    let e = eps::<T>();
    for _ in 0..CASES {
        let n = 1 + r.order(39);
        let l = t::<T>(r.range(0.01, 3.0));
        let rules = [
            new_rule::<T>(n, |x, w, _| gauss_legendre(x, w).unwrap()),
            new_rule::<T>(n, |x, w, _| gauss_chebyshev_t(x, w).unwrap()),
            new_rule::<T>(n, |x, w, _| gauss_chebyshev_u(x, w).unwrap()),
            new_rule::<T>(n.min(20), |x, w, k| gauss_hermite(x, w, k).unwrap()),
            new_rule::<T>(n, |x, w, k| gauss_gegenbauer(l, x, w, k).unwrap()),
        ];
        for (i, (x, w)) in rules.iter().enumerate() {
            let s = x.iter().fold(0.0_f64, |m, v| m.max(v.to_f64().abs()));
            let n = x.len();
            for k in 0..n {
                let (xa, xb) = (x[k].to_f64(), x[n - 1 - k].to_f64());
                close("node mirror", xa, -xb, 256.0 * e * s);
                let (wa, wb) = (w[k].to_f64(), w[n - 1 - k].to_f64());
                let wtol = 64.0 * f64::from(u32::try_from(n * n).unwrap()) * e * wa.max(wb);
                close("weight mirror", wa, wb, wtol);
                assert!(w[k] > T::ZERO, "rule {i} weight");
                if k + 1 < n {
                    assert!(x[k] < x[k + 1], "rule {i} order");
                }
            }
        }
    }
}
property!(rule_symmetry, 0x1008);

// Law: Golub-Welsch, Stieltjes and Lanczos are mutually inverse on the coefficients:
// table -> rule -> table. Tolerance k * eps * scale with k = 64 n, scale = max |node|.
fn recurrence_round_trip<T: Float>(r: &mut XorShift64) {
    let e = eps::<T>();
    for _ in 0..CASES / 4 {
        // small n: Laguerre weights underflow in f32 for larger n
        let n = 2 + r.order(10);
        let p = t::<T>(r.range(-0.5, 3.0));
        let q = t::<T>(r.range(0.1, 3.0));
        let fam = match r.order(7) {
            0 => Family::Legendre,
            1 => Family::ChebyshevT,
            2 => Family::ChebyshevU,
            3 => Family::HermiteH,
            4 => Family::HermiteHe,
            5 => Family::Laguerre { alpha: p },
            6 => Family::Gegenbauer { lambda: q },
            _ => Family::Jacobi { alpha: p, beta: q },
        };
        let (mut a, mut b) = (vec![T::ZERO; n], vec![T::ZERO; n]);
        recurrence_table(fam, &mut a, &mut b).unwrap();
        let (mut x, mut w, mut work) = (vec![T::ZERO; n], vec![T::ZERO; n], vec![T::ZERO; 2 * n]);
        gauss_from_recurrence(&a, &b, &mut x, &mut w, &mut work[..n]).unwrap();
        let s = x.iter().fold(0.0_f64, |m, v| m.max(v.to_f64().abs()));
        let tol = 64.0 * f64::from(u32::try_from(n).unwrap()) * e;
        for method in 0..2 {
            let (mut a2, mut b2) = (vec![T::ZERO; n], vec![T::ZERO; n]);
            if method == 0 {
                stieltjes(&x, &w, &mut a2, &mut b2, &mut work).unwrap();
            } else {
                lanczos(&x, &w, &mut a2, &mut b2, &mut work).unwrap();
            }
            for k in 0..n {
                close("alpha", a2[k].to_f64(), a[k].to_f64(), tol * s);
                close("beta", b2[k].to_f64(), b[k].to_f64(), tol * b[k].to_f64());
            }
        }
    }
}
property!(recurrence_round_trip, 0x1009);
