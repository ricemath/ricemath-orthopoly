//! Fixture inputs replayed through the C ABI and compared bit for bit with the Rust core.

#[path = "../../tests/common/mod.rs"]
#[cfg(test)]
mod common;

#[cfg(test)]
mod tests {
    use super::common;

    use ricemath_orthopoly::{self as rust, Error};
    use ricemath_orthopoly_capi::RmOrthopolyError;
    use std::collections::{BTreeMap, BTreeSet};
    use std::fs;

    const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../tests/fixtures/");

    struct Fixture {
        name: String,
        columns: Vec<String>,
        rows: Vec<(usize, Vec<String>)>,
    }
    impl Fixture {
        fn read(base: &str, ending: &str) -> Self {
            let name = format!("{base}{ending}.tsv");
            let text = fs::read_to_string(format!("{FIXTURES}{name}")).unwrap();
            let mut lines = text
                .lines()
                .enumerate()
                .filter(|(_, l)| !l.starts_with('#'));
            let columns: Vec<_> = lines
                .next()
                .unwrap()
                .1
                .split('\t')
                .map(str::to_owned)
                .collect();
            let rows: Vec<_> = lines
                .map(|(i, l)| {
                    let fields: Vec<_> = l.split('\t').map(str::to_owned).collect();
                    assert_eq!(fields.len(), columns.len(), "{name}: line {}", i + 1);
                    (i + 1, fields)
                })
                .collect();
            let manifest = fs::read_to_string(format!("{FIXTURES}MANIFEST")).unwrap();
            let expected = manifest
                .lines()
                .filter(|l| !l.starts_with('#'))
                .find_map(|l| {
                    let fields: Vec<_> = l.split_whitespace().collect();
                    (fields[2] == format!("tests/fixtures/{name}"))
                        .then(|| fields[1].parse::<usize>().unwrap())
                })
                .unwrap();
            assert_eq!(rows.len(), expected, "{name}: MANIFEST row count");
            Self {
                name,
                columns,
                rows,
            }
        }
        fn field<'a>(&self, row: &'a [String], name: &str) -> &'a str {
            &row[self.columns.iter().position(|c| c == name).unwrap()]
        }
        fn key(&self, row: &[String], names: &[&str]) -> Vec<String> {
            names
                .iter()
                .map(|name| self.field(row, name).to_owned())
                .collect()
        }
    }

    #[derive(Default)]
    struct Replay {
        at: String,
        failures: Vec<String>,
        calls: BTreeMap<String, usize>,
    }
    impl Replay {
        fn check<B: Eq + core::fmt::Debug>(
            &mut self,
            function: &str,
            status: i32,
            detail: &RmOrthopolyError,
            expected: Result<Vec<B>, Error>,
            actual: Vec<B>,
        ) {
            *self.calls.entry(function.to_owned()).or_default() += 1;
            let code = match &expected {
                Ok(_) => 0,
                Err(Error::InvalidInput { .. }) => 1,
                Err(Error::OrderTooLarge { .. }) => 2,
                Err(Error::LengthMismatch { .. }) => 3,
                Err(Error::EmptySlice { .. }) => 4,
                Err(Error::NoConvergence { .. }) => 5,
                Err(e) => panic!("unmapped core error: {e:?}"),
            };
            let matches = status == code
                && match expected {
                    Ok(bits) => bits.into_iter().eq(actual),
                    Err(e) => {
                        detail.status == code
                            && common::error_name(&e).is_none_or(|name| {
                                detail
                                    .name
                                    .iter()
                                    .take_while(|&&c| c != 0)
                                    .map(|&c| c.to_ne_bytes()[0])
                                    .eq(name.bytes())
                            })
                    }
                };
            if !matches {
                self.failures.push(format!(
                    "{}: {function}: C status {status}, core status {code}, output/detail mismatch",
                    self.at
                ));
            }
        }
    }
    fn detail() -> RmOrthopolyError {
        RmOrthopolyError {
            value: 0,
            limit: 0,
            status: -1,
            name: [0; 20],
            reason: [0; 64],
        }
    }

    // Aliases keep the replay body identical for both C symbol suffixes.
    macro_rules! aliases {
    ($($name:ident => $double:ident, $single:ident;)*) => {
        mod double { $(pub(super) use ricemath_orthopoly_capi::$double as $name;)* pub(super) const EXPORTS: &[&str] = &[$(stringify!($double)),*]; }
        mod single { $(pub(super) use ricemath_orthopoly_capi::$single as $name;)* pub(super) const EXPORTS: &[&str] = &[$(stringify!($single)),*]; }
    };
}
    aliases! {
        legendre_p => rm_orthopoly_legendre_p, rm_orthopoly_legendre_p_f32;
        legendre_p_with_derivative => rm_orthopoly_legendre_p_with_derivative, rm_orthopoly_legendre_p_with_derivative_f32;
        legendre_p_all => rm_orthopoly_legendre_p_all, rm_orthopoly_legendre_p_all_f32;
        chebyshev_t => rm_orthopoly_chebyshev_t, rm_orthopoly_chebyshev_t_f32;
        chebyshev_t_with_derivative => rm_orthopoly_chebyshev_t_with_derivative, rm_orthopoly_chebyshev_t_with_derivative_f32;
        chebyshev_t_all => rm_orthopoly_chebyshev_t_all, rm_orthopoly_chebyshev_t_all_f32;
        chebyshev_u => rm_orthopoly_chebyshev_u, rm_orthopoly_chebyshev_u_f32;
        chebyshev_u_with_derivative => rm_orthopoly_chebyshev_u_with_derivative, rm_orthopoly_chebyshev_u_with_derivative_f32;
        chebyshev_u_all => rm_orthopoly_chebyshev_u_all, rm_orthopoly_chebyshev_u_all_f32;
        hermite_h => rm_orthopoly_hermite_h, rm_orthopoly_hermite_h_f32;
        hermite_h_with_derivative => rm_orthopoly_hermite_h_with_derivative, rm_orthopoly_hermite_h_with_derivative_f32;
        hermite_h_all => rm_orthopoly_hermite_h_all, rm_orthopoly_hermite_h_all_f32;
        hermite_he => rm_orthopoly_hermite_he, rm_orthopoly_hermite_he_f32;
        hermite_he_with_derivative => rm_orthopoly_hermite_he_with_derivative, rm_orthopoly_hermite_he_with_derivative_f32;
        hermite_he_all => rm_orthopoly_hermite_he_all, rm_orthopoly_hermite_he_all_f32;
        laguerre_l => rm_orthopoly_laguerre_l, rm_orthopoly_laguerre_l_f32;
        laguerre_l_with_derivative => rm_orthopoly_laguerre_l_with_derivative, rm_orthopoly_laguerre_l_with_derivative_f32;
        laguerre_l_all => rm_orthopoly_laguerre_l_all, rm_orthopoly_laguerre_l_all_f32;
        gen_laguerre_l => rm_orthopoly_gen_laguerre_l, rm_orthopoly_gen_laguerre_l_f32;
        gen_laguerre_l_with_derivative => rm_orthopoly_gen_laguerre_l_with_derivative, rm_orthopoly_gen_laguerre_l_with_derivative_f32;
        gen_laguerre_l_all => rm_orthopoly_gen_laguerre_l_all, rm_orthopoly_gen_laguerre_l_all_f32;
        gegenbauer_c => rm_orthopoly_gegenbauer_c, rm_orthopoly_gegenbauer_c_f32;
        gegenbauer_c_with_derivative => rm_orthopoly_gegenbauer_c_with_derivative, rm_orthopoly_gegenbauer_c_with_derivative_f32;
        gegenbauer_c_all => rm_orthopoly_gegenbauer_c_all, rm_orthopoly_gegenbauer_c_all_f32;
        jacobi_p => rm_orthopoly_jacobi_p, rm_orthopoly_jacobi_p_f32;
        jacobi_p_with_derivative => rm_orthopoly_jacobi_p_with_derivative, rm_orthopoly_jacobi_p_with_derivative_f32;
        jacobi_p_all => rm_orthopoly_jacobi_p_all, rm_orthopoly_jacobi_p_all_f32;
        family_check => rm_orthopoly_family_check, rm_orthopoly_family_check_f32;
        family_support => rm_orthopoly_family_support, rm_orthopoly_family_support_f32;
        family_is_symmetric => rm_orthopoly_family_is_symmetric, rm_orthopoly_family_is_symmetric_f32;
        recurrence_coefficients => rm_orthopoly_recurrence_coefficients, rm_orthopoly_recurrence_coefficients_f32;
        recurrence_table => rm_orthopoly_recurrence_table, rm_orthopoly_recurrence_table_f32;
        chebyshev_series => rm_orthopoly_chebyshev_series, rm_orthopoly_chebyshev_series_f32;
        legendre_series => rm_orthopoly_legendre_series, rm_orthopoly_legendre_series_f32;
        gauss_legendre => rm_orthopoly_gauss_legendre, rm_orthopoly_gauss_legendre_f32;
        gauss_chebyshev_t => rm_orthopoly_gauss_chebyshev_t, rm_orthopoly_gauss_chebyshev_t_f32;
        gauss_chebyshev_u => rm_orthopoly_gauss_chebyshev_u, rm_orthopoly_gauss_chebyshev_u_f32;
        gauss_lobatto_legendre => rm_orthopoly_gauss_lobatto_legendre, rm_orthopoly_gauss_lobatto_legendre_f32;
        gauss_radau_legendre => rm_orthopoly_gauss_radau_legendre, rm_orthopoly_gauss_radau_legendre_f32;
        gauss_hermite => rm_orthopoly_gauss_hermite, rm_orthopoly_gauss_hermite_f32;
        gauss_hermite_e => rm_orthopoly_gauss_hermite_e, rm_orthopoly_gauss_hermite_e_f32;
        gauss_laguerre => rm_orthopoly_gauss_laguerre, rm_orthopoly_gauss_laguerre_f32;
        gauss_gen_laguerre => rm_orthopoly_gauss_gen_laguerre, rm_orthopoly_gauss_gen_laguerre_f32;
        gauss_gegenbauer => rm_orthopoly_gauss_gegenbauer, rm_orthopoly_gauss_gegenbauer_f32;
        gauss_jacobi => rm_orthopoly_gauss_jacobi, rm_orthopoly_gauss_jacobi_f32;
        gauss_from_recurrence => rm_orthopoly_gauss_from_recurrence, rm_orthopoly_gauss_from_recurrence_f32;
        stieltjes => rm_orthopoly_stieltjes, rm_orthopoly_stieltjes_f32;
        lanczos => rm_orthopoly_lanczos, rm_orthopoly_lanczos_f32;
    }

    macro_rules! evaluate {
    ($t:ty, $replay:ident, $d:ident, $n:ident, $x:ident, $v:ident, $dv:ident, $ending:literal; $p:ident, $der:ident, $all:ident $(, $param:expr)*) => {{
        let r = rust::$p($n, $($param,)* $x);
        let s = c::$p($n, $($param,)* $x, &mut $v, &mut $d);
        $replay.check(concat!("rm_orthopoly_", stringify!($p), $ending), s, &$d, r.map(|$v| vec![$v.to_bits()]), vec![$v.to_bits()]);
        let r = rust::$der($n, $($param,)* $x);
        let s = c::$der($n, $($param,)* $x, &mut $v, &mut $dv, &mut $d);
        $replay.check(concat!("rm_orthopoly_", stringify!($der), $ending), s, &$d, r.map(|($v, $dv)| vec![$v.to_bits(), $dv.to_bits()]), vec![$v.to_bits(), $dv.to_bits()]);
        if $n <= 300 {
            let (mut out, mut expected) = (vec![<$t as rust::Float>::ZERO; $n + 1], vec![<$t as rust::Float>::ZERO; $n + 1]);
            let r = rust::$all($($param,)* $x, &mut expected);
            let s = c::$all($($param,)* $x, out.as_mut_ptr(), $n + 1, &mut $d);
            $replay.check(concat!("rm_orthopoly_", stringify!($all), $ending), s, &$d, r.map(|()| expected.iter().map(|$v| $v.to_bits()).collect()), out.iter().map(|$v| $v.to_bits()).collect());
        }
    }};
}

    macro_rules! replay {
    ($test:ident, $t:ty, $c:ident, $ending:literal) => {
        mod $test {
            use super::*;
            use $c as c;
            type Rules = BTreeMap<Vec<String>, (usize, Vec<$t>, Vec<$t>)>;
fn eval(replay: &mut Replay) {
let mut d = detail();
let (mut v, mut dv) = (<$t as rust::Float>::ZERO, <$t as rust::Float>::ZERO);
// SAFETY: inputs and exclusive outputs remain live for each C call.
unsafe {
                let table = Fixture::read("eval", $ending);
                for (line, row) in &table.rows {
                    replay.at = format!("{}:{line}", table.name);
                    let n = table.field(row, "n").parse::<usize>().unwrap();
                    let a = <$t as rust::Float>::from_f64(common::opt(table.field(row, "a")).unwrap_or(0.0));
                    let b = <$t as rust::Float>::from_f64(common::opt(table.field(row, "b")).unwrap_or(0.0));
                    let x = <$t as rust::Float>::from_f64(common::num(table.field(row, "x")));
                    match table.field(row, "function") {
                        "legendre_p" => evaluate!($t, replay, d, n, x, v, dv, $ending; legendre_p, legendre_p_with_derivative, legendre_p_all),
                        "chebyshev_t" => evaluate!($t, replay, d, n, x, v, dv, $ending; chebyshev_t, chebyshev_t_with_derivative, chebyshev_t_all),
                        "chebyshev_u" => evaluate!($t, replay, d, n, x, v, dv, $ending; chebyshev_u, chebyshev_u_with_derivative, chebyshev_u_all),
                        "hermite_h" => evaluate!($t, replay, d, n, x, v, dv, $ending; hermite_h, hermite_h_with_derivative, hermite_h_all),
                        "hermite_he" => evaluate!($t, replay, d, n, x, v, dv, $ending; hermite_he, hermite_he_with_derivative, hermite_he_all),
                        "laguerre_l" => evaluate!($t, replay, d, n, x, v, dv, $ending; laguerre_l, laguerre_l_with_derivative, laguerre_l_all),
                        "gen_laguerre_l" => evaluate!($t, replay, d, n, x, v, dv, $ending; gen_laguerre_l, gen_laguerre_l_with_derivative, gen_laguerre_l_all, a),
                        "gegenbauer_c" => evaluate!($t, replay, d, n, x, v, dv, $ending; gegenbauer_c, gegenbauer_c_with_derivative, gegenbauer_c_all, a),
                        "jacobi_p" => evaluate!($t, replay, d, n, x, v, dv, $ending; jacobi_p, jacobi_p_with_derivative, jacobi_p_all, a, b),
                        name => panic!("unknown evaluation {name}"),
                    }
                }

}
}
fn recurrence(replay: &mut Replay) {
let mut d = detail();
let (mut v, mut dv) = (<$t as rust::Float>::ZERO, <$t as rust::Float>::ZERO);
// SAFETY: inputs and exclusive outputs remain live for each C call.
unsafe {
                let table = Fixture::read("recurrence", $ending);
                let mut seen = BTreeSet::new();
                for (line, row) in &table.rows {
                    replay.at = format!("{}:{line}", table.name);
                    let name = table.field(row, "family");
                    let a = common::opt(table.field(row, "a")).unwrap_or(0.0);
                    let b = common::opt(table.field(row, "b")).unwrap_or(0.0);
                    let family = common::family::<$t>(name, a, b);
                    let code = i32::try_from(["legendre", "chebyshev_t", "chebyshev_u", "hermite_h", "hermite_he", "laguerre", "gegenbauer", "jacobi"].iter().position(|&s| s == name).unwrap()).unwrap();
                    let k = table.field(row, "k").parse::<usize>().unwrap();
                    let r = rust::recurrence_coefficients(family, k);
                    let s = c::recurrence_coefficients(code, <$t as rust::Float>::from_f64(a), <$t as rust::Float>::from_f64(b), k, &mut v, &mut dv, &mut d);
                    replay.check(concat!("rm_orthopoly_recurrence_coefficients", $ending), s, &d, r.map(|(a,b)| vec![a.to_bits(),b.to_bits()]), vec![v.to_bits(),dv.to_bits()]);
                    if seen.insert(table.key(row, &["family", "a", "b"])) {
                        let (mut ca, mut cb, mut ra, mut rb) = (vec![<$t as rust::Float>::ZERO; 65], vec![<$t as rust::Float>::ZERO; 65], vec![<$t as rust::Float>::ZERO; 65], vec![<$t as rust::Float>::ZERO; 65]);
                        let r = rust::recurrence_table(family, &mut ra, &mut rb);
                        let s = c::recurrence_table(code, <$t as rust::Float>::from_f64(a), <$t as rust::Float>::from_f64(b), ca.as_mut_ptr(), cb.as_mut_ptr(), 65, &mut d);
                        replay.check(concat!("rm_orthopoly_recurrence_table", $ending), s, &d, r.map(|()| ra.iter().chain(&rb).map(|v| v.to_bits()).collect()), ca.iter().chain(&cb).map(|v| v.to_bits()).collect());
                        let s = c::family_check(code, <$t as rust::Float>::from_f64(a), <$t as rust::Float>::from_f64(b), &mut d);
                        replay.check(concat!("rm_orthopoly_family_check", $ending), s, &d, family.check().map(|()| Vec::<i32>::new()), vec![]);
                        let s = c::family_support(code, <$t as rust::Float>::from_f64(a), <$t as rust::Float>::from_f64(b), &mut v, &mut dv);
                        let (lo, hi) = family.support();
                        replay.check(concat!("rm_orthopoly_family_support", $ending), s, &d, Ok(vec![lo.to_bits(),hi.to_bits()]), vec![v.to_bits(),dv.to_bits()]);
                        let mut symmetric = -1;
                        let s = c::family_is_symmetric(code, <$t as rust::Float>::from_f64(a), <$t as rust::Float>::from_f64(b), &mut symmetric);
                        replay.check(concat!("rm_orthopoly_family_is_symmetric", $ending), s, &d, Ok(vec![i32::from(family.is_symmetric())]), vec![symmetric]);
                    }
                }

}
}
fn series(replay: &mut Replay) {
let mut d = detail();
let mut v = <$t as rust::Float>::ZERO;
// SAFETY: inputs and exclusive outputs remain live for each C call.
unsafe {
                let table = Fixture::read("series", $ending);
                for (line, row) in &table.rows {
                    replay.at = format!("{}:{line}", table.name);
                    let x = <$t as rust::Float>::from_f64(common::num(table.field(row, "x")));
                    let coeffs: Vec<$t> = table.field(row, "coeffs").split(',').map(|v| <$t as rust::Float>::from_f64(common::num(v))).collect();
                    let (r, s) = match table.field(row, "function") {
                        "chebyshev_series" => (rust::chebyshev_series(&coeffs, x), c::chebyshev_series(coeffs.as_ptr(), coeffs.len(), x, &mut v, &mut d)),
                        "legendre_series" => (rust::legendre_series(&coeffs, x), c::legendre_series(coeffs.as_ptr(), coeffs.len(), x, &mut v, &mut d)),
                        name => panic!("unknown series {name}"),
                    };
                    replay.check(&format!("rm_orthopoly_{}{}", table.field(row, "function"), $ending), s, &d, r.map(|v| vec![v.to_bits()]), vec![v.to_bits()]);
                }

}
}
fn gauss(replay: &mut Replay) -> Rules {
let mut d = detail();
// SAFETY: inputs and exclusive outputs remain live for each C call.
unsafe {
                let table = Fixture::read("gauss", $ending);
                let mut rules = BTreeMap::new();
                for (line, row) in &table.rows {
                    let key = table.key(row, &["rule", "a", "b", "n"]);
                    let entry = rules.entry(key).or_insert_with(|| (*line, Vec::<$t>::new(), Vec::<$t>::new()));
                    entry.1.push(<$t as rust::Float>::from_f64(common::num(table.field(row, "x"))));
                    entry.2.push(<$t as rust::Float>::from_f64(common::num(table.field(row, "w"))));
                }
                for (key, (line, oracle_x, oracle_w)) in &rules {
                    replay.at = format!("{}:{line}", table.name);
                    let rule = key[0].as_str();
                    let a = <$t as rust::Float>::from_f64(common::opt(&key[1]).unwrap_or(0.0));
                    let b = <$t as rust::Float>::from_f64(common::opt(&key[2]).unwrap_or(0.0));
                    let n = key[3].parse::<usize>().unwrap();
                    assert_eq!((oracle_x.len(), oracle_w.len()), (n,n));
                    let (mut cx, mut cw, mut work, mut rx, mut rw, mut rwork) = (vec![<$t as rust::Float>::ZERO; n], vec![<$t as rust::Float>::ZERO; n], vec![<$t as rust::Float>::ZERO; n], vec![<$t as rust::Float>::ZERO; n], vec![<$t as rust::Float>::ZERO; n], vec![<$t as rust::Float>::ZERO; n]);
                    let (r, s) = match rule {
                        "gauss_legendre" => (rust::gauss_legendre(&mut rx, &mut rw), c::gauss_legendre(cx.as_mut_ptr(), cw.as_mut_ptr(), n, &mut d)),
                        "gauss_chebyshev_t" => (rust::gauss_chebyshev_t(&mut rx, &mut rw), c::gauss_chebyshev_t(cx.as_mut_ptr(), cw.as_mut_ptr(), n, &mut d)),
                        "gauss_chebyshev_u" => (rust::gauss_chebyshev_u(&mut rx, &mut rw), c::gauss_chebyshev_u(cx.as_mut_ptr(), cw.as_mut_ptr(), n, &mut d)),
                        "gauss_lobatto_legendre" => (rust::gauss_lobatto_legendre(&mut rx, &mut rw), c::gauss_lobatto_legendre(cx.as_mut_ptr(), cw.as_mut_ptr(), n, &mut d)),
                        "gauss_radau_legendre" => (rust::gauss_radau_legendre(&mut rx, &mut rw), c::gauss_radau_legendre(cx.as_mut_ptr(), cw.as_mut_ptr(), n, &mut d)),
                        "gauss_hermite" => (rust::gauss_hermite(&mut rx, &mut rw, &mut rwork), c::gauss_hermite(cx.as_mut_ptr(), cw.as_mut_ptr(), work.as_mut_ptr(), n, &mut d)),
                        "gauss_hermite_e" => (rust::gauss_hermite_e(&mut rx, &mut rw, &mut rwork), c::gauss_hermite_e(cx.as_mut_ptr(), cw.as_mut_ptr(), work.as_mut_ptr(), n, &mut d)),
                        "gauss_laguerre" => (rust::gauss_laguerre(&mut rx, &mut rw, &mut rwork), c::gauss_laguerre(cx.as_mut_ptr(), cw.as_mut_ptr(), work.as_mut_ptr(), n, &mut d)),
                        "gauss_gen_laguerre" => (rust::gauss_gen_laguerre(a, &mut rx, &mut rw, &mut rwork), c::gauss_gen_laguerre(a, cx.as_mut_ptr(), cw.as_mut_ptr(), work.as_mut_ptr(), n, &mut d)),
                        "gauss_gegenbauer" => (rust::gauss_gegenbauer(a, &mut rx, &mut rw, &mut rwork), c::gauss_gegenbauer(a, cx.as_mut_ptr(), cw.as_mut_ptr(), work.as_mut_ptr(), n, &mut d)),
                        "gauss_jacobi" => (rust::gauss_jacobi(a, b, &mut rx, &mut rw, &mut rwork), c::gauss_jacobi(a, b, cx.as_mut_ptr(), cw.as_mut_ptr(), work.as_mut_ptr(), n, &mut d)),
                        name => panic!("unknown rule {name}"),
                    };
                    replay.check(&format!("rm_orthopoly_{rule}{}", $ending), s, &d, r.map(|()| rx.iter().chain(&rw).map(|v| v.to_bits()).collect()), cx.iter().chain(&cw).map(|v| v.to_bits()).collect());
                    if !matches!(rule, "gauss_lobatto_legendre" | "gauss_radau_legendre") {
                        let (mut alpha, mut beta) = (vec![<$t as rust::Float>::ZERO; n], vec![<$t as rust::Float>::ZERO; n]);
                        rust::recurrence_table(common::family(common::rule_family(rule), rust::Float::to_f64(a), rust::Float::to_f64(b)), &mut alpha, &mut beta).unwrap();
                        cx.fill(0.0); cw.fill(0.0); work.fill(0.0); rx.fill(0.0); rw.fill(0.0); rwork.fill(0.0);
                        let r = rust::gauss_from_recurrence(&alpha, &beta, &mut rx, &mut rw, &mut rwork);
                        let s = c::gauss_from_recurrence(alpha.as_ptr(), beta.as_ptr(), cx.as_mut_ptr(), cw.as_mut_ptr(), work.as_mut_ptr(), n, &mut d);
                        replay.check(concat!("rm_orthopoly_gauss_from_recurrence", $ending), s, &d, r.map(|()| rx.iter().chain(&rw).map(|v| v.to_bits()).collect()), cx.iter().chain(&cw).map(|v| v.to_bits()).collect());
                    }
                }

rules
}
}
fn discrete(replay: &mut Replay, rules: &Rules) {
let mut d = detail();
// SAFETY: inputs and exclusive outputs remain live for each C call.
unsafe {
                let table = Fixture::read("discrete", $ending);
                let mut seen = BTreeSet::new();
                for (line, row) in &table.rows {
                    if !seen.insert(table.key(row, &["method", "rule", "a", "b", "n"])) { continue; }
                    replay.at = format!("{}:{line}", table.name);
                    let key = table.key(row, &["rule", "a", "b", "n"]);
                    let (_, nodes, weights) = &rules[&key];
                    let n = key[3].parse::<usize>().unwrap();
                    let (mut ca, mut cb, mut work, mut ra, mut rb, mut rwork) = (vec![<$t as rust::Float>::ZERO; n], vec![<$t as rust::Float>::ZERO; n], vec![<$t as rust::Float>::ZERO; 2*n], vec![<$t as rust::Float>::ZERO; n], vec![<$t as rust::Float>::ZERO; n], vec![<$t as rust::Float>::ZERO; 2*n]);
                    let (r, s) = match table.field(row, "method") {
                        "stieltjes" => (rust::stieltjes(nodes, weights, &mut ra, &mut rb, &mut rwork), c::stieltjes(nodes.as_ptr(), weights.as_ptr(), n, ca.as_mut_ptr(), cb.as_mut_ptr(), n, work.as_mut_ptr(), &mut d)),
                        "lanczos" => (rust::lanczos(nodes, weights, &mut ra, &mut rb, &mut rwork), c::lanczos(nodes.as_ptr(), weights.as_ptr(), n, ca.as_mut_ptr(), cb.as_mut_ptr(), n, work.as_mut_ptr(), &mut d)),
                        name => panic!("unknown method {name}"),
                    };
                    replay.check(&format!("rm_orthopoly_{}{}", table.field(row, "method"), $ending), s, &d, r.map(|()| ra.iter().chain(&rb).map(|v| v.to_bits()).collect()), ca.iter().chain(&cb).map(|v| v.to_bits()).collect());
                }
}
}

            #[test]
            fn replay() {
                let started = std::time::Instant::now();
                let mut replay = Replay::default();
                eval(&mut replay);
                recurrence(&mut replay);
                series(&mut replay);
                let rules = gauss(&mut replay);
                discrete(&mut replay, &rules);
            assert_eq!(replay.calls.len(), 48, "every routine for this type must be called");
            for function in c::EXPORTS { assert!(replay.calls.get(*function).is_some_and(|&n| n > 0), "uncalled export {function}"); }
            println!("{}: {} calls across {} exports in {:.3}s", stringify!($t), replay.calls.values().sum::<usize>(), replay.calls.len(), started.elapsed().as_secs_f64());
            assert!(started.elapsed().as_secs() < 60, "replay exceeded one minute");
            assert!(replay.failures.is_empty(), "{} differences:\n{}", replay.failures.len(), replay.failures.iter().take(20).cloned().collect::<Vec<_>>().join("\n"));
            }
        }
    };
}
    replay!(replay_f64, f64, double, "");
    replay!(replay_f32, f32, single, "_f32");
}
