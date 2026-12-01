//! Fixture inputs replayed through the C ABI and compared bit for bit with the Rust core.
#[path = "../../tests/common/mod.rs"]
mod common;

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
    fn check<B: Eq + std::fmt::Debug>(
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
                Ok(bits) => bits == actual,
                Err(e) => {
                    detail.status == code
                        && common::error_name(&e).is_none_or(|name| {
                            detail
                                .name
                                .iter()
                                .take_while(|&&c| c != 0)
                                .map(|&c| c as u8)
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
        mod double { $(pub use ricemath_orthopoly_capi::$double as $name;)* pub const EXPORTS: &[&str] = &[$(stringify!($double)),*]; }
        mod single { $(pub use ricemath_orthopoly_capi::$single as $name;)* pub const EXPORTS: &[&str] = &[$(stringify!($single)),*]; }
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
            let (mut out, mut expected) = (vec![0.0 as $t; $n + 1], vec![0.0 as $t; $n + 1]);
            let r = rust::$all($($param,)* $x, &mut expected);
            let s = c::$all($($param,)* $x, out.as_mut_ptr(), $n + 1, &mut $d);
            $replay.check(concat!("rm_orthopoly_", stringify!($all), $ending), s, &$d, r.map(|()| expected.iter().map(|$v| $v.to_bits()).collect()), out.iter().map(|$v| $v.to_bits()).collect());
        }
    }};
}

macro_rules! replay {
    ($test:ident, $t:ty, $c:ident, $ending:literal) => {
        #[test]
        fn $test() {
            use $c as c;
            let started = std::time::Instant::now();
            let mut replay = Replay::default();
            let mut d = detail();
            let (mut v, mut dv) = (0.0 as $t, 0.0 as $t);
            // SAFETY: every pointer refers to distinct live storage of the specified size.
            // Input arrays remain readable and all output arrays are exclusively borrowed.
            unsafe {
                let table = Fixture::read("eval", $ending);
                for (line, row) in &table.rows {
                    replay.at = format!("{}:{line}", table.name);
                    let n = table.field(row, "n").parse::<usize>().unwrap();
                    let a = common::opt(table.field(row, "a")).unwrap_or(0.0) as $t;
                    let b = common::opt(table.field(row, "b")).unwrap_or(0.0) as $t;
                    let x = common::num(table.field(row, "x")) as $t;
                    match table.field(row, "function") {
                        "legendre_p" => evaluate!($t, replay, d, n, x, v, dv, $ending; legendre_p, legendre_p_with_derivative, legendre_p_all),
                        "chebyshev_t" => evaluate!($t, replay, d, n, x, v, dv, $ending; chebyshev_t, chebyshev_t_with_derivative, chebyshev_t_all),
                        "chebyshev_u" => evaluate!($t, replay, d, n, x, v, dv, $ending; chebyshev_u, chebyshev_u_with_derivative, chebyshev_u_all),
                        "hermite_h" => evaluate!($t, replay, d, n, x, v, dv, $ending; hermite_h, hermite_h_with_derivative, hermite_h_all),
                        "hermite_he" => evaluate!($t, replay, d, n, x, v, dv, $ending; hermite_he, hermite_he_with_derivative, hermite_he_all),
                        "laguerre_l" => evaluate!($t, replay, d, n, x, v, dv, $ending; laguerre_l, laguerre_l_with_derivative, laguerre_l_all),
                        "gen_laguerre_l" => evaluate!($t, replay, d, n, x, v, dv, $ending; gen_laguerre_l, gen_laguerre_l_with_derivative, gen_laguerre_l_all, a),
             
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 10790 bytes)
