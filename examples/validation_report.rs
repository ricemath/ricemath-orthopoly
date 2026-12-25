//! Replay all fixture routes and write deterministic per-routine validation metrics.
//! Evaluation errors use eps * mag (derivatives: eps * dmag); Gauss errors use
//! eps * node scale and eps * weight. Other errors use the complete fixture bound.

#[path = "../tests/common/mod.rs"]
mod common;

use common::{Table, eps, eval, gauss, num, opt, tables};
use ricemath_orthopoly::assoc_legendre::{
    Phase, assoc_legendre_p, assoc_legendre_p_all, assoc_legendre_p_orthonormal,
    assoc_legendre_p_orthonormal_all, assoc_legendre_p_orthonormal_with_dtheta,
    assoc_legendre_p_schmidt, assoc_legendre_p_schmidt_all, assoc_legendre_p_schmidt_with_dtheta,
    assoc_legendre_p_with_dtheta,
};
use ricemath_orthopoly::zernike::{
    IndexOrder, Normalisation, nm_to_osa, zernike, zernike_radial, zernike_radial_with_derivative,
    zernike_rms_total, zernike_with_gradient,
};
use ricemath_orthopoly::{
    Error, Float, MAX_ORDER, chebyshev_series, chebyshev_t, chebyshev_t_all,
    chebyshev_t_with_derivative, chebyshev_u, chebyshev_u_all, chebyshev_u_with_derivative,
    gauss_chebyshev_t, gauss_chebyshev_u, gauss_from_recurrence, gauss_gegenbauer,
    gauss_gen_laguerre, gauss_hermite, gauss_hermite_e, gauss_jacobi, gauss_laguerre,
    gauss_legendre, gauss_lobatto_legendre, gauss_radau_legendre, gegenbauer_c, gegenbauer_c_all,
    gegenbauer_c_with_derivative, gen_laguerre_l, gen_laguerre_l_all,
    gen_laguerre_l_with_derivative, hermite_h, hermite_h_all, hermite_h_with_derivative,
    hermite_he, hermite_he_all, hermite_he_with_derivative, jacobi_p, jacobi_p_all,
    jacobi_p_with_derivative, laguerre_l, laguerre_l_all, laguerre_l_with_derivative, lanczos,
    legendre_p, legendre_p_all, legendre_p_with_derivative, legendre_series,
    recurrence_coefficients, recurrence_table, stieltjes,
};
use std::io;
const EXPECTED_ENTRIES: usize = 90 + 2 * 13 + 1;
type ReportResult<T> = Result<T, Box<dyn core::error::Error>>;
type Series<T> = fn(&[T], T) -> Result<T, Error>;
type Discrete<T> = fn(&[T], &[T], &mut [T], &mut [T], &mut [T]) -> Result<(), Error>;

fn entry<T: Float>(out: &mut Vec<String>, name: &str, metrics: &str) {
    let ty = core::any::type_name::<T>();
    out.push(format!(
        "  {{\"routine\":\"{name}\",\"type\":\"{ty}\",{metrics}}}"
    ));
}

fn eval_entry<T: Float>(out: &mut Vec<String>, name: &str, r: &eval::Report) {
    let metrics = format!(
        "\"rows\":{},\"error_rows\":{},\"infinite_rows\":{},\"max_o_err\":{:.3e},\"max_d_err\":{:.3e}",
        r.rows, r.error_rows, r.infinite_rows, r.max_o_err, r.max_d_err
    );
    entry::<T>(out, name, &metrics);
}

fn gauss_entry<T: Float>(out: &mut Vec<String>, name: &str, r: &gauss::Report) {
    let metrics = format!(
        "\"rules\":{},\"nodes\":{},\"moments\":{},\"max_x_err\":{:.3e},\"max_w_err\":{:.3e}",
        r.rules, r.nodes, r.moments, r.max_x_err, r.max_w_err
    );
    entry::<T>(out, name, &metrics);
}

fn bound_error(actual: f64, oracle: f64, bound: f64) -> f64 {
    let err = (actual - oracle).abs();
    assert!(err <= bound, "route O error exceeds fixture bound");
    if bound == 0.0 { 0.0 } else { err / bound }
}

fn table_entry<T: Float>(out: &mut Vec<String>, name: &str, rows: usize, max: f64) {
    assert!(rows > 0 && max.is_finite());
    let metrics = format!("\"rows\":{rows},\"max_o_err\":{max:.3e}");
    entry::<T>(out, name, &metrics);
}

fn report_eval<T: Float>(out: &mut Vec<String>) {
    macro_rules! eval {
        ($v:ident, $d:ident, $all:ident; $a:ident, $b:ident; $($p:ident),*) => {
            let value = eval::replay::<T, _>(stringify!($v), |n, $a, $b, x| {
                let _ = ($a, $b);
                $v(n, $($p,)* x)
            });
            let deriv = eval::replay_with_derivative::<T, _>(stringify!($v), |n, $a, $b, x| {
                let _ = ($a, $b);
                $d(n, $($p,)* x)
            });
            let fill = eval::replay_all::<T, _>(stringify!($v), |$a, $b, x, o| {
                let _ = ($a, $b);
                $all($($p,)* x, o)
            });
            eval_entry::<T>(out, stringify!($v), &value);
            eval_entry::<T>(out, stringify!($d), &deriv);
            eval_entry::<T>(out, stringify!($all), &fill);
        };
    }
    eval!(legendre_p, legendre_p_with_derivative, legendre_p_all; a, b;);
    eval!(chebyshev_t, chebyshev_t_with_derivative, chebyshev_t_all; a, b;);
    eval!(chebyshev_u, chebyshev_u_with_derivative, chebyshev_u_all; a, b;);
    eval!(hermite_h, hermite_h_with_derivative, hermite_h_all; a, b;);
    eval!(hermite_he, hermite_he_with_derivative, hermite_he_all; a, b;);
    eval!(laguerre_l, laguerre_l_with_derivative, laguerre_l_all; a, b;);
    eval!(gen_laguerre_l, gen_laguerre_l_with_derivative, gen_laguerre_l_all; a, b; a);
    eval!(gegenbauer_c, gegenbauer_c_with_derivative, gegenbauer_c_all; a, b; a);
    eval!(jacobi_p, jacobi_p_with_derivative, jacobi_p_all; a, b; a, b);
}

fn report_recurrence<T: Float>(out: &mut Vec<String>) -> ReportResult<()> {
    for table in [false, true] {
        let rows = if table {
            tables::replay_recurrence_table::<T, _>(recurrence_table)
        } else {
            tables::replay_recurrence::<T, _>(recurrence_coefficients)
        };
        let mut max = 0.0_f64;
        for r in tables::rec_rows::<T>()
            .1
            .iter()
            .filter(|r| r.error.is_none() && (!table || r.k <= 64))
        {
            let f =
                common::family::<T>(&r.family, r.a.unwrap_or(f64::NAN), r.b.unwrap_or(f64::NAN));
            let (a, b) = if table {
                let (mut a, mut b) = ([T::ZERO; 65], [T::ZERO; 65]);
                recurrence_table(f, &mut a, &mut b)?;
                (
                    *a.get(r.k).ok_or("recurrence index out of bounds")?,
                    *b.get(r.k).ok_or("recurrence index out of bounds")?,
                )
            } else {
                recurrence_coefficients(f, r.k)?
            };
            max = max.max(bound_error(
                a.to_f64(),
                r.alpha.ok_or("missing oracle value")?,
                r.k_tol * eps::<T>() * r.scale,
            ));
            max = max.max(bound_error(
                b.to_f64(),
                r.beta.ok_or("missing oracle value")?,
                r.k_tol * eps::<T>() * r.beta.ok_or("missing oracle value")?,
            ));
        }
        table_entry::<T>(
            out,
            if table {
                "recurrence_table"
            } else {
                "recurrence_coefficients"
            },
            rows,
            max,
        );
    }
    Ok(())
}

fn report_gauss<T: Float>(out: &mut Vec<String>) {
    macro_rules! gauss {
        ($name:ident; $a:ident, $b:ident; $($p:ident),*; $($work:ident)?) => {
            let r = gauss::replay::<T, _>(stringify!($name), |$a, $b, x, w| {
                let _ = ($a, $b);
                $(let mut $work = vec![T::ZERO; x.len()];)?
                $name($($p,)* x, w $(, &mut $work)?)
            });
            gauss_entry::<T>(out, stringify!($name), &r);
        };
    }
    gauss!(gauss_legendre; a, b;;);
    gauss!(gauss_chebyshev_t; a, b;;);
    gauss!(gauss_chebyshev_u; a, b;;);
    gauss!(gauss_lobatto_legendre; a, b;;);
    gauss!(gauss_radau_legendre; a, b;;);
    gauss!(gauss_hermite; a, b;; work);
    gauss!(gauss_hermite_e; a, b;; work);
    gauss!(gauss_laguerre; a, b;; work);
    gauss!(gauss_gen_laguerre; a, b; a; work);
    gauss!(gauss_gegenbauer; a, b; a; work);
    gauss!(gauss_jacobi; a, b; a, b; work);
}

fn report_golub_welsch<T: Float>(out: &mut Vec<String>) {
    let mut total = gauss::Report::default();
    for rule in [
        "gauss_legendre",
        "gauss_chebyshev_t",
        "gauss_chebyshev_u",
        "gauss_hermite",
        "gauss_hermite_e",
        "gauss_laguerre",
        "gauss_gen_laguerre",
        "gauss_gegenbauer",
        "gauss_jacobi",
    ] {
        let r = gauss::replay::<T, _>(rule, |a, b, x, w| {
            let mut work = vec![T::ZERO; x.len()];
            if x.is_empty() || x.len() != w.len() || x.len() > MAX_ORDER {
                return gauss_from_recurrence(&[], &[], x, w, &mut work);
            }
            let family = common::rule_family(rule);
            common::family::<T>(family, a.to_f64(), b.to_f64()).check()?;
            let pa = match rule {
                "gauss_laguerre" => Some(0.0),
                "gauss_gen_laguerre" | "gauss_gegenbauer" | "gauss_jacobi" => Some(a.to_f64()),
                _ => None,
            };
            let pb = (rule == "gauss_jacobi").then(|| b.to_f64());
            let (al, be) = tables::coefficients::<T>(family, pa, pb, x.len());
            gauss_from_recurrence(&al, &be, x, w, &mut work)
        });
        total.rules += r.rules;
        total.nodes += r.nodes;
        total.moments += r.moments;
        total.max_x_err = total.max_x_err.max(r.max_x_err);
        total.max_w_err = total.max_w_err.max(r.max_w_err);
    }
    gauss_entry::<T>(out, "gauss_from_recurrence", &total);
}

fn report_series<T: Float>(out: &mut Vec<String>) -> ReportResult<()> {
    let functions: [(&str, Series<T>); 2] = [
        ("chebyshev_series", chebyshev_series::<T>),
        ("legendre_series", legendre_series::<T>),
    ];
    for (name, f) in functions {
        let rows = tables::replay_series::<T, _>(name, f);
        let t = Table::read::<T>("series");
        let field = |row: &Vec<String>, name: &str| -> ReportResult<String> {
            let index = t
                .columns
                .iter()
                .position(|c| c == name)
                .ok_or("missing column")?;
            Ok(row.get(index).ok_or("missing field")?.clone())
        };
        let mut max = 0.0_f64;
        for r in &t.rows {
            if field(r, "function")? != name {
                continue;
            }
            let coeffs: Vec<T> = field(r, "coeffs")?
                .split(',')
                .map(|v| T::from_f64(num(v)))
                .collect();
            let y = f(&coeffs, T::from_f64(num(&field(r, "x")?)))?;
            max = max.max(bound_error(
                y.to_f64(),
                num(&field(r, "o")?),
                num(&field(r, "k")?) * eps::<T>() * num(&field(r, "mag")?),
            ));
        }
        table_entry::<T>(out, name, rows, max);
    }
    Ok(())
}

fn report_discrete<T: Float>(out: &mut Vec<String>) -> ReportResult<()> {
    let functions: [(&str, Discrete<T>); 2] =
        [("stieltjes", stieltjes::<T>), ("lanczos", lanczos::<T>)];
    for (name, f) in functions {
        let rows = tables::replay_discrete::<T, _>(name, |x, w, a, b| {
            f(x, w, a, b, &mut vec![T::ZERO; 2 * x.len()])
        });
        let t = Table::read::<T>("discrete");
        let field = |row: &Vec<String>, name: &str| -> ReportResult<String> {
            let index = t
                .columns
                .iter()
                .position(|c| c == name)
                .ok_or("missing column")?;
            Ok(row.get(index).ok_or("missing field")?.clone())
        };
        let mut data = Vec::new();
        for r in &t.rows {
            if field(r, "method")? == name {
                data.push(r);
            }
        }
        let (mut i, mut max) = (0, 0.0_f64);
        while i < data.len() {
            let r = data.get(i).ok_or("missing rule row")?;
            let n: usize = field(r, "n")?.parse()?;
            let (x, w) = gauss::oracle::<T>(
                &field(r, "rule")?,
                opt(&field(r, "a")?),
                opt(&field(r, "b")?),
                n,
            )
            .ok_or("missing oracle value")?;
            let (mut a, mut b, mut work) =
                (vec![T::ZERO; n], vec![T::ZERO; n], vec![T::ZERO; 2 * n]);
            f(&x, &w, &mut a, &mut b, &mut work)?;
            for k in 0..n {
                let r = data.get(i + k).ok_or("missing coefficient row")?;
                let scale = num(&field(r, "k_tol")?) * eps::<T>();
                max = max.max(bound_error(
                    a.get(k).ok_or("missing alpha")?.to_f64(),
                    num(&field(r, "alpha")?),
                    scale * num(&field(r, "scale")?),
                ));
                max = max.max(bound_error(
                    b.get(k).ok_or("missing beta")?.to_f64(),
                    num(&field(r, "beta")?),
                    scale * num(&field(r, "beta")?),
                ));
            }
            i += n;
        }
        table_entry::<T>(out, name, rows, max);
    }
    Ok(())
}

const ASSOC_FIXTURE: &str = include_str!("../tests/fixtures/assoc_legendre.tsv");
const ZERNIKE_FIXTURE: &str = include_str!("../tests/fixtures/zernike.tsv");
type Assoc<T> = fn(usize, usize, T, Phase) -> Result<T, Error>;
type AssocTheta<T> = fn(usize, usize, T, Phase) -> Result<(T, T), Error>;
type AssocAll<T> = fn(usize, T, Phase, &mut [T]) -> Result<(), Error>;

/// Counts of one new entry: compared values, calls that returned an error, largest scaled errors.
#[derive(Default)]
struct Acc {
    rows: usize,
    error_rows: usize,
    max_o: f64,
    max_d: f64,
}

fn special_entry<T: Float>(out: &mut Vec<String>, name: &str, a: &Acc, deriv: bool, value: bool) {
    assert!(a.rows > 0 && a.max_o.is_finite() && a.max_d.is_finite());
    assert!(
        a.max_o <= 1.0 && a.max_d <= 1.0,
        "{name}: error outside the tolerance"
    );
    let mut metrics = format!("\"rows\":{},\"error_rows\":{}", a.rows, a.error_rows);
    if value {
        metrics = format!("{metrics},\"max_o_err\":{:.3e}", a.max_o);
    }
    if deriv {
        metrics = format!("{metrics},\"max_d_err\":{:.3e}", a.max_d);
    }
    entry::<T>(out, name, &metrics);
}

fn is_f32<T: Float>() -> bool {
    size_of::<T>() == 4
}

fn ratio(got: f64, want: f64, rel: f64, abs: f64) -> f64 {
    (got - want).abs() / (want.abs() * rel + abs)
}

fn fixture_rows(text: &'static str, kinds: &[&str]) -> Vec<Vec<&'static str>> {
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .filter(|f| f.first().is_some_and(|k| kinds.contains(k)))
        .collect()
}

fn cell<'a>(r: &[&'a str], i: usize) -> ReportResult<&'a str> {
    Ok(r.get(i).ok_or("missing column")?)
}

fn assoc_arg(s: &str) -> f64 {
    if s == "pi" {
        core::f64::consts::PI
    } else {
        num(s)
    }
}

/// Tolerance of `tests/assoc_legendre.rs`: (relative, absolute, slack divisor) or `None` to skip.
fn assoc_tol<T: Float>(l: usize, arg: f64, deriv: bool, cap: usize) -> Option<(f64, f64, f64)> {
    if is_f32::<T>() {
        return (l <= cap).then_some((2e-4, 1e-5, 1.0));
    }
    let slack = if deriv {
        if l >= 200 { 50.0 } else { 1.0 }
    } else if l >= 200 && arg.abs() > 0.99 {
        50.0
    } else {
        1.0
    };
    Some((2e-11, 1e-14, slack))
}

fn assoc_sign(phase: Phase, m: usize) -> f64 {
    if phase == Phase::Omitted && m % 2 == 1 {
        -1.0
    } else {
        1.0
    }
}

fn report_assoc<T: Float>(out: &mut Vec<String>) -> ReportResult<()> {
    let values: [(&str, usize, Assoc<T>); 3] = [
        ("assoc_legendre_p", 4, assoc_legendre_p::<T>),
        (
            "assoc_legendre_p_orthonormal",
            5,
            assoc_legendre_p_orthonormal::<T>,
        ),
        ("assoc_legendre_p_schmidt", 6, assoc_legendre_p_schmidt::<T>),
    ];
    let thetas: [(&str, usize, AssocTheta<T>); 3] = [
        (
            "assoc_legendre_p_with_dtheta",
            4,
            assoc_legendre_p_with_dtheta::<T>,
        ),
        (
            "assoc_legendre_p_orthonormal_with_dtheta",
            5,
            assoc_legendre_p_orthonormal_with_dtheta::<T>,
        ),
        (
            "assoc_legendre_p_schmidt_with_dtheta",
            6,
            assoc_legendre_p_schmidt_with_dtheta::<T>,
        ),
    ];
    let alls: [(&str, usize, AssocAll<T>); 3] = [
        ("assoc_legendre_p_all", 4, assoc_legendre_p_all::<T>),
        (
            "assoc_legendre_p_orthonormal_all",
            5,
            assoc_legendre_p_orthonormal_all::<T>,
        ),
        (
            "assoc_legendre_p_schmidt_all",
            6,
            assoc_legendre_p_schmidt_all::<T>,
        ),
    ];
    assoc_values::<T>(out, values)?;
    assoc_fills::<T>(out, alls)?;
    assoc_thetas::<T>(out, thetas)
}

const PHASES: [Phase; 2] = [Phase::CondonShortley, Phase::Omitted];

fn assoc_values<T: Float>(
    out: &mut Vec<String>,
    values: [(&str, usize, Assoc<T>); 3],
) -> ReportResult<()> {
    let val_rows = fixture_rows(ASSOC_FIXTURE, &["val"]);
    for (name, col, f) in values {
        let mut a = Acc::default();
        for r in &val_rows {
            let (l, m): (usize, usize) = (cell(&r, 1)?.parse()?, cell(&r, 2)?.parse()?);
            let arg = assoc_arg(cell(&r, 3)?);
            let Some((rel, abs, slack)) = assoc_tol::<T>(l, arg, false, 20) else {
                continue;
            };
            if cell(&r, col)? == "NA" {
                continue;
            }
            for phase in PHASES {
                let want = num(cell(&r, col)?) * assoc_sign(phase, m);
                match f(l, m, T::from_f64(arg), phase) {
                    Ok(g) => {
                        a.rows += 1;
                        a.max_o = a.max_o.max(ratio(g.to_f64(), want, rel, abs) / slack);
                    }
                    Err(_) => a.error_rows += 1,
                }
            }
        }
        special_entry::<T>(out, name, &a, false, true);
    }
    Ok(())
}

fn assoc_fills<T: Float>(
    out: &mut Vec<String>,
    alls: [(&str, usize, AssocAll<T>); 3],
) -> ReportResult<()> {
    let val_rows = fixture_rows(ASSOC_FIXTURE, &["val"]);
    for (name, col, f) in alls {
        let mut a = Acc::default();
        for r in &val_rows {
            let (l, m): (usize, usize) = (cell(&r, 1)?.parse()?, cell(&r, 2)?.parse()?);
            let arg = assoc_arg(cell(&r, 3)?);
            let Some((rel, abs, slack)) = assoc_tol::<T>(l, arg, false, 20) else {
                continue;
            };
            if cell(&r, col)? == "NA" || l > 60 {
                continue;
            }
            for phase in PHASES {
                let want = num(cell(&r, col)?) * assoc_sign(phase, m);
                let mut buf = vec![T::ZERO; (l + 1) * (l + 2) / 2];
                match f(l, T::from_f64(arg), phase, &mut buf) {
                    Ok(()) => {
                        let g = buf
                            .get(l * (l + 1) / 2 + m)
                            .ok_or("fill index out of bounds")?;
                        a.rows += 1;
                        a.max_o = a.max_o.max(ratio(g.to_f64(), want, rel, abs) / slack);
                    }
                    Err(_) => a.error_rows += 1,
                }
            }
        }
        special_entry::<T>(out, name, &a, false, true);
    }
    Ok(())
}

fn assoc_thetas<T: Float>(
    out: &mut Vec<String>,
    thetas: [(&str, usize, AssocTheta<T>); 3],
) -> ReportResult<()> {
    let dth_rows = fixture_rows(ASSOC_FIXTURE, &["dth"]);
    for (name, col, f) in thetas {
        let mut a = Acc::default();
        for r in &dth_rows {
            let (l, m): (usize, usize) = (cell(&r, 1)?.parse()?, cell(&r, 2)?.parse()?);
            let arg = assoc_arg(cell(&r, 3)?);
            let Some((rel, abs, slack)) = assoc_tol::<T>(l, arg, true, 20) else {
                continue;
            };
            if cell(&r, col)? == "NA" {
                continue;
            }
            for phase in PHASES {
                let want = num(cell(&r, col)?) * assoc_sign(phase, m);
                match f(l, m, T::from_f64(arg), phase) {
                    Ok((_, d)) => {
                        a.rows += 1;
                        a.max_d = a.max_d.max(ratio(d.to_f64(), want, rel, abs) / slack);
                    }
                    Err(_) => a.error_rows += 1,
                }
            }
        }
        special_entry::<T>(out, name, &a, true, false);
    }
    Ok(())
}

/// Tolerance of tests/zernike.rs: f64 1e-10 + 1e-12 for all orders, f32 1e-3 + 1e-4 up to order 10.
fn zernike_tol<T: Float>(n: usize) -> Option<(f64, f64)> {
    if is_f32::<T>() {
        (n <= 10).then_some((1e-3, 1e-4))
    } else {
        Some((1e-10, 1e-12))
    }
}

fn report_zernike<T: Float>(out: &mut Vec<String>) -> ReportResult<()> {
    let (mut radial, mut radial_d) = (Acc::default(), Acc::default());
    for r in &fixture_rows(ZERNIKE_FIXTURE, &["rad"]) {
        let (n, m): (usize, isize) = (cell(&r, 1)?.parse()?, cell(&r, 2)?.parse()?);
        let Some((rel, abs)) = zernike_tol::<T>(n) else {
            continue;
        };
        let rho = T::from_f64(num(cell(&r, 3)?));
        let (want, want_d) = (num(cell(&r, 4)?), num(cell(&r, 5)?));
        match zernike_radial(n, m, rho) {
            Ok(g) => {
                radial.rows += 1;
                radial.max_o = radial.max_o.max(ratio(g.to_f64(), want, rel, abs));
            }
            Err(_) => radial.error_rows += 1,
        }
        match zernike_radial_with_derivative(n, m, rho) {
            Ok((g, d)) => {
                radial_d.rows += 1;
                radial_d.max_o = radial_d.max_o.max(ratio(g.to_f64(), want, rel, abs));
                radial_d.max_d = radial_d.max_d.max(ratio(d.to_f64(), want_d, rel, abs));
            }
            Err(_) => radial_d.error_rows += 1,
        }
    }
    special_entry::<T>(out, "zernike_radial", &radial, false, true);
    special_entry::<T>(out, "zernike_radial_with_derivative", &radial_d, true, true);
    zernike_xy::<T>(out)?;
    zernike_ms::<T>(out)
}

fn zernike_xy<T: Float>(out: &mut Vec<String>) -> ReportResult<()> {
    let (mut polar, mut grad) = (Acc::default(), Acc::default());
    let norms = [Normalisation::Unit, Normalisation::Orthonormal];
    for r in &fixture_rows(ZERNIKE_FIXTURE, &["xy"]) {
        let (n, m): (usize, isize) = (cell(&r, 1)?.parse()?, cell(&r, 2)?.parse()?);
        let Some((rel, abs)) = zernike_tol::<T>(n) else {
            continue;
        };
        let (x, y) = (num(cell(&r, 3)?), num(cell(&r, 4)?));
        for (k, norm) in norms.into_iter().enumerate() {
            if is_f32::<T>() && k == 0 {
                continue;
            }
            let want: Vec<f64> = r
                .get(5 + 3 * k..8 + 3 * k)
                .ok_or("missing columns")?
                .iter()
                .map(|s| num(s))
                .collect();
            match zernike_with_gradient(n, m, T::from_f64(x), T::from_f64(y), norm) {
                Ok((z, zx, zy)) => {
                    grad.rows += 1;
                    grad.max_o = grad.max_o.max(ratio(
                        z.to_f64(),
                        *want.first().ok_or("missing value")?,
                        rel,
                        abs,
                    ));
                    grad.max_d = grad.max_d.max(ratio(
                        zx.to_f64(),
                        *want.get(1).ok_or("missing value")?,
                        rel,
                        abs,
                    ));
                    grad.max_d = grad.max_d.max(ratio(
                        zy.to_f64(),
                        *want.get(2).ok_or("missing value")?,
                        rel,
                        abs,
                    ));
                }
                Err(_) => grad.error_rows += 1,
            }
            match zernike(n, m, T::from_f64(x.hypot(y)), T::from_f64(y.atan2(x)), norm) {
                Ok(z) => {
                    polar.rows += 1;
                    polar.max_o = polar.max_o.max(ratio(
                        z.to_f64(),
                        *want.first().ok_or("missing value")?,
                        rel,
                        abs,
                    ));
                }
                Err(_) => polar.error_rows += 1,
            }
        }
    }
    special_entry::<T>(out, "zernike", &polar, false, true);
    special_entry::<T>(out, "zernike_with_gradient", &grad, true, true);
    Ok(())
}

fn zernike_ms<T: Float>(out: &mut Vec<String>) -> ReportResult<()> {
    if !is_f32::<T>() {
        let mut total = Acc::default();
        for r in &fixture_rows(ZERNIKE_FIXTURE, &["ms"]) {
            let (n, m): (usize, isize) = (cell(&r, 1)?.parse()?, cell(&r, 2)?.parse()?);
            let osa = nm_to_osa(n, m)?;
            let mut c = vec![T::ZERO; osa + 1];
            *c.get_mut(osa).ok_or("coefficient index out of bounds")? = T::ONE;
            match zernike_rms_total(&c, IndexOrder::Osa, Normalisation::Unit) {
                Ok(g) => {
                    total.rows += 1;
                    total.max_o =
                        total
                            .max_o
                            .max(ratio(g.to_f64().powi(2), num(cell(&r, 4)?), 1e-12, 0.0));
                }
                Err(_) => total.error_rows += 1,
            }
        }
        special_entry::<T>(out, "zernike_rms_total", &total, false, true);
    }
    Ok(())
}

fn report<T: Float>(out: &mut Vec<String>) -> ReportResult<()> {
    report_eval::<T>(out);
    report_recurrence::<T>(out)?;
    report_gauss::<T>(out);
    report_golub_welsch::<T>(out);
    report_series::<T>(out)?;
    report_discrete::<T>(out)?;
    report_assoc::<T>(out)?;
    report_zernike::<T>(out)
}

fn main() -> ReportResult<()> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "expected output path"))?;
    let mut entries = Vec::new();
    report::<f64>(&mut entries)?;
    report::<f32>(&mut entries)?;
    assert_eq!(entries.len(), EXPECTED_ENTRIES);
    Ok(std::fs::write(
        path,
        format!("[\n{}\n]\n", entries.join(",\n")),
    )?)
}
