//! Replay all fixture routes and write deterministic per-routine validation metrics.
//! Evaluation errors use eps * mag (derivatives: eps * dmag); Gauss errors use
//! eps * node scale and eps * weight. Other errors use the complete fixture bound.

#[path = "../tests/common/mod.rs"]
mod common;

use ricemath_orthopoly::*;
use std::io;

fn entry<T: Float>(out: &mut Vec<String>, name: &str, metrics: String) {
    let ty = if T::MANTISSA_DIGITS == 53 {
        "f64"
    } else {
        "f32"
    };
    out.push(format!(
        "  {{\"routine\":\"{name}\",\"type\":\"{ty}\",{metrics}}}"
    ));
}

fn eval_entry<T: Float>(out: &mut Vec<String>, name: &str, r: common::eval::Report) {
    entry::<T>(
        out,
        name,
        format!(
            "\"rows\":{},\"error_rows\":{},\"infinite_rows\":{},\"max_o_err\":{:.3e},\"max_d_err\":{:.3e}",
            r.rows, r.error_rows, r.infinite_rows, r.max_o_err, r.max_d_err
        ),
    );
}

fn gauss_entry<T: Float>(out: &mut Vec<String>, name: &str, r: common::gauss::Report) {
    entry::<T>(
        out,
        name,
        format!(
            "\"rules\":{},\"nodes\":{},\"moments\":{},\"max_x_err\":{:.3e},\"max_w_err\":{:.3e}",
            r.rules, r.nodes, r.moments, r.max_x_err, r.max_w_err
        ),
    );
}

fn bound_error(actual: f64, oracle: f64, bound: f64) -> f64 {
    let err = (actual - oracle).abs();
    assert!(
        err <= bound,
        "route O error {err:e} exceeds bound {bound:e}"
    );
    if bound == 0.0 { 0.0 } else { err / bound }
}

fn table_entry<T: Float>(out: &mut Vec<String>, name: &str, rows: usize, max: f64) {
    assert!(rows > 0 && max.is_finite());
    entry::<T>(
        out,
        name,
        format!("\"rows\":{rows},\"max_o_err\":{max:.3e}"),
    );
}

fn report<T: Float>(out: &mut Vec<String>) {
    macro_rules! eval {
        ($v:ident, $d:ident, $all:ident, $value:expr, $deriv:expr, $fill:expr) => {
            eval_entry::<T>(
                out,
                stringify!($v),
                common::eval::replay::<T, _>(stringify!($v), $value),
            );
            eval_entry::<T>(
                out,
                stringify!($d),
                common::eval::replay_with_derivative::<T, _>(stringify!($v), $deriv),
            );
            eval_entry::<T>(
                out,
                stringify!($all),
                common::eval::replay_all::<T, _>(stringify!($v), $fill),
            );
        };
    }
    eval!(
        legendre_p,
        legendre_p_with_derivative,
        legendre_p_all,
        |n, _, _, x| legendre_p(n, x),
        |n, _, _, x| legendre_p_with_derivative(n, x),
        |_, _, x, o| legendre_p_all(x, o)
    );
    eval!(
        chebyshev_t,
        chebyshev_t_with_derivative,
        chebyshev_t_all,
        |n, _, _, x| chebyshev_t(n, x),
        |n, _, _, x| chebyshev_t_with_derivative(n, x),
        |_, _, x, o| chebyshev_t_all(x, o)
    );
    eval!(
        chebyshev_u,
        chebyshev_u_with_derivative,
        chebyshev_u_all,
        |n, _, _, x| chebyshev_u(n, x),
        |n, _, _, x| chebyshev_u_with_derivative(n, x),
        |_, _, x, o| chebyshev_u_all(x, o)
    );
    eval!(
        hermite_h,
        hermite_h_with_derivative,
        hermite_h_all,
        |n, _, _, x| hermite_h(n, x),
        |n, _, _, x| hermite_h_with_derivative(n, x),
        |_, _, x, o| hermite_h_all(x, o)
    );
    eval!(
        hermite_he,
        hermite_he_with_derivative,
        hermite_he_all,
        |n, _, _, x| hermite_he(n, x),
        |n, _, _, x| hermite_he_with_derivative(n, x),
        |_, _, x, o| hermite_he_all(x, o)
    );
    eval!(
        laguerre_l,
        laguerre_l_with_derivative,
        laguerre_l_all,
        |n, _, _, x| laguerre_l(n, x),
        |n, _, _, x| laguerre_l_with_derivative(n, x),
        |_, _, x, o| laguerre_l_all(x, o)
    );
    eval!(
        gen_laguerre_l,
        gen_laguerre_l_with_derivative,
        gen_laguerre_l_all,
        |n, a, _, x| gen_laguerre_l(n, a, x),
        |n, a, _, x| gen_laguerre_l_with_derivative(n, a, x),
        |a, _, x, o| gen_laguerre_l_all(a, x, o)
    );
    eval!(
        gegenbauer_c,
        gegenbauer_c_with_derivative,
        gegenbauer_c_all,
        |n, a, _, x| gegenbauer_c(n, a, x),
        |n, a, _, x| gegenbauer_c_with_derivative(n, a, x),
        |a, _, x, o| gegenbauer_c_all(a, x, o)
    );
    eval!(
        jacobi_p,
        jacobi_p_with_derivative,
        jacobi_p_all,
        jacobi_p,
        jacobi_p_with_derivative,
        jacobi_p_all
    );

    for table in [false, true] {
        let rows = if table {
            common::tables::replay_recurrence_table::<T, _>(recurrence_table)
        } else {
            common::tables::replay_recurrence::<T, _>(recurrence_coefficients)
        };
        let mut max = 0.0_f64;
        for r in common::tables::rec_rows::<T>()
            .1
            .iter()
            .filter(|r| r.error.is_none() && (!table || r.k <= 64))
        {
            let f =
                common::family::<T>(&r.family, r.a.unwrap_or(f64::NAN), r.b.unwrap_or(f64::NAN));
            let (a, b) = if table {
                let (mut a, mut b) = ([T::ZERO; 65], [T::ZERO; 65]);
                recurrence_table(f, &mut a, &mut b).unwrap();
                (a[r.k], b[r.k])
            } else {
                recurrence_coefficients(f, r.k).unwrap()
            };
            max = max.max(bound_error(
                a.to_f64(),
                r.alpha.unwrap(),
                r.k_tol * common::eps::<T>() * r.scale,
            ));
            max = max.max(bound_error(
                b.to_f64(),
                r.beta.unwrap(),
                r.k_tol * common::eps::<T>() * r.beta.unwrap(),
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

    macro_rules! gauss {
        ($name:ident, $call:expr) => {
            gauss_entry::<T>(
                out,
                stringify!($name),
                common::gauss::replay::<T, _>(stringify!($name), $call),
            );
        };
    }
    gauss!(gauss_legendre, |_, _, x, w| gauss_legendre(x, w));
    gauss!(gauss_chebyshev_t, |_, _, x, w| gauss_chebyshev_t(x, w));
    gauss!(gauss_chebyshev_u, |_, _, x, w| gauss_chebyshev_u(x, w));
    gauss!(gauss_lobatto_legendre, |_, _, x, w| gauss_lobatto_legendre(
        x, w
    ));
    gauss!(gauss_radau_legendre, |_, _, x, w| gauss_radau_legendre(
        x, w
    ));
    gauss!(gauss_hermite, |_, _, x, w| gauss_hermite(
        x,
        w,
        &mut vec![T::ZERO; x.len()]
    ));
    gauss!(gauss_hermite_e, |_, _, x, w| gauss_hermite_e(
        x,
        w,
        &mut vec![T::ZERO; x.len()]
    ));
    gauss!(gauss_laguerre, |_, _, x, w| gauss_laguerre(
        x,
        w,
        &mut vec![T::ZERO; x.len()]
    ));
    gauss!(gauss_gen_laguerre, |a, _, x, w| gauss_gen_laguerre(
        a,
        x,
        w,
        &mut vec![T::ZERO; x.len()]
    ));
    gauss!(gauss_gegenbauer, |a, _, x, w| gauss_gegenbauer(
        a,
        x,
        w,
        &mut vec![T::ZERO; x.len()]
    ));
    gauss!(gauss_jacobi, |a, b, x, w| gauss_jacobi(
        a,
        b,
        x,
        w,
        &mut vec![T::ZERO; x.len()]
    ));
    let mut total = common::gauss::Report::default();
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
        let r = common::gauss::replay::<T, _>(rule, |a, b, x, w| {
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
            let (al, be) = common::tables::coefficients::<T>(family, pa, pb, x.len());
            gauss_from_recurrence(&al, &be, x, w, &mut work)
        });
        total.rules += r.rules;
        total.nodes += r.nodes;
        total.moments += r.moments;
        total.max_x_err = total.max_x_err.max(r.max_x_err);
        total.max_w_err = total.max_w_err.max(r.max_w_err);
    }
    gauss_entry::<T>(out, "gauss_from_recurrence", total);

    for (name, f) in [
        (
            "chebyshev_series",
            chebyshev_series::<T> as fn(&[T], T) -> Result<T, Error>,
        ),
        ("legendre_series", legendre_series::<T>),
    ] {
        let rows = common::tables::replay_series::<T, _>(name, f);
        let t = common::Table::read::<T>("series");
        let c = t.index();
        let mut max = 0.0_f64;
        for r in t.rows.iter().filter(|r| r[c["function"]] == name) {
            let coeffs: Vec<T> = r[c["coeffs"]]
                .split(',')
                .map(|v| T::from_f64(common::num(v)))
                .collect();
            let y = f(&coeffs, T::from_f64(common::num(&r[c["x"]]))).unwrap();
            max = max.max(bound_error(
                y.to_f64(),
                common::num(&r[c["o"]]),
                common::num(&r[c["k"]]) * common::eps::<T>() * common::num(&r[c["mag"]]),
            ));
        }
        table_entry::<T>(out, name, rows, max);
    }
    for (name, f) in [
        (
            "stieltjes",
            stieltjes::<T> as fn(&[T], &[T], &mut [T], &mut [T], &mut [T]) -> Result<(), Error>,
        ),
        ("lanczos", lanczos::<T>),
    ] {
        let rows = common::tables::replay_discrete::<T, _>(name, |x, w, a, b| {
            f(x, w, a, b, &mut vec![T::ZERO; 2 * x.len()])
        });
        let t = common::Table::read::<T>("discrete");
        let c = t.index();
        let data: Vec<_> = t.rows.iter().filter(|r| r[c["method"]] == name).collect();
        let (mut i, mut max) = (0, 0.0_f64);
        while i < data.len() {
            let r = data[i];
            let n: usize = r[c["n"]].parse().unwrap();
            let (x, w) = common::gauss::oracle::<T>(
                &r[c["rule"]],
                common::opt(&r[c["a"]]),
                common::opt(&r[c["b"]]),
                n,
            )
            .unwrap();
            let (mut a, mut b, mut work) =
                (vec![T::ZERO; n], vec![T::ZERO; n], vec![T::ZERO; 2 * n]);
            f(&x, &w, &mut a, &mut b, &mut work).unwrap();
            for k in 0..n {
                let r = data[i + k];
                let scale = common::num(&r[c["k_tol"]]) * common::eps::<T>();
                max = max.max(bound_error(
                    a[k].to_f64(),
                    common::num(&r[c["alpha"]]),
                    scale * common::num(&r[c["scale"]]),
                ));
                max = max.max(bound_error(
                    b[k].to_f64(),
                    common::num(&r[c["beta"]]),
                    scale * common::num(&r[c["beta"]]),
                ));
            }
            i += n;
        }
        table_entry::<T>(out, name, rows, max);
    }
}

fn main() -> io::Result<()> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "expected output path"))?;
    let mut entries = Vec::new();
    report::<f64>(&mut entries);
    report::<f32>(&mut entries);
    assert_eq!(entries.len(), 90);
    std::fs::write(path, format!("[\n{}\n]\n", entries.join(",\n")))
}
