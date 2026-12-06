//! Replay all fixture routes and write deterministic per-routine validation metrics.
//! Evaluation errors use eps * mag (derivatives: eps * dmag); Gauss errors use
//! eps * node scale and eps * weight. Other errors use the complete fixture bound.

#[path = "../tests/common/mod.rs"]
mod common;

use common::{Table, eps, eval, gauss, num, opt, tables};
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

fn report<T: Float>(out: &mut Vec<String>) -> ReportResult<()> {
    report_eval::<T>(out);
    report_recurrence::<T>(out)?;
    report_gauss::<T>(out);
    report_golub_welsch::<T>(out);
    report_series::<T>(out)?;
    report_discrete::<T>(out)
}

fn main() -> ReportResult<()> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "expected output path"))?;
    let mut entries = Vec::new();
    report::<f64>(&mut entries)?;
    report::<f32>(&mut entries)?;
    assert_eq!(entries.len(), 90);
    Ok(std::fs::write(
        path,
        format!("[\n{}\n]\n", entries.join(",\n")),
    )?)
}
