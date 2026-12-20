//! Replay of `tests/fixtures/eval.tsv` (f64) and `eval_f32.tsv` (f32).
//!
//! A row holds `function n a b x`, the oracle value `o` and derivative `d`, the error scales
//! `mag` and `dmag`, the factor `k`, the scipy value `x_ref`, the parity rule and the name of
//! a bad input (`error`). A test passes a closure `|n, a, b, x| ...` (a function without
//! parameters ignores `a` and `b`; a missing parameter is given as 0). Checks (`y` is the
//! computed value, `eps` the machine epsilon of the type):
//!
//! - Route O: `|y - o| <= k * eps * mag` (and `|y' - d| <= k * eps * dmag`). A row with
//!   `o = inf` or `-inf` needs exactly that infinity.
//! - Route X: `|y - x_ref| <= k * eps * mag + |x_ref - o|` where the row has `x_ref`.
//! - Route P: parity (`sym`: `p_n(-x) = (-1)^n p_n(x)`; `swap`: `P_n^(a,b)(-x) = (-1)^n
//!   P_n^(b,a)(x)`) within `2 * k * eps * mag`; the value of the derivative form and of the fill
//!   form agree with route O as the value form does; `p_0' = 0` exactly.
//! - Errors: a row with `error = name` must give an error that names that input.

use std::collections::HashMap;

use ricemath_orthopoly::{Error, Float, MAX_ORDER};

use super::{Table, eps, expect_error, finish, num, opt, within};

/// One data row of an eval fixture file.
#[derive(Clone, Debug)]
pub(crate) struct Row {
    pub function: String,
    pub n: usize,
    pub a: Option<f64>,
    pub b: Option<f64>,
    pub x: f64,
    pub o: Option<f64>,
    pub d: Option<f64>,
    pub mag: f64,
    pub dmag: f64,
    pub k: f64,
    pub x_ref: Option<f64>,
    pub parity: String,
    pub error: Option<String>,
}

/// The cell of `row` in the column `name`, or an empty text when the column is missing.
fn cell<'a>(row: &'a [String], columns: &HashMap<String, usize>, name: &str) -> &'a str {
    columns
        .get(name)
        .and_then(|&i| row.get(i))
        .map_or("", String::as_str)
}

/// The rows of `function` in the eval file of `T`.
pub(crate) fn rows<T: Float>(function: &str) -> (String, Vec<Row>) {
    let t = Table::read::<T>("eval");
    let c = t.index();
    let rows: Vec<Row> = t
        .rows
        .iter()
        .filter(|r| cell(r, &c, "function") == function)
        .map(|r| {
            let f = |name: &str| cell(r, &c, name);
            Row {
                function: f("function").to_string(),
                n: f("n").parse().unwrap_or_default(),
                a: opt(f("a")),
                b: opt(f("b")),
                x: num(f("x")),
                o: opt(f("o")),
                d: opt(f("d")),
                mag: opt(f("mag")).unwrap_or(0.0),
                dmag: opt(f("dmag")).unwrap_or(0.0),
                k: num(f("k")),
                x_ref: opt(f("x_ref")),
                parity: f("parity").to_string(),
                error: (f("error") != "-").then(|| f("error").to_string()),
            }
        })
        .collect();
    assert!(!rows.is_empty(), "{}: no rows for {function}", t.name);
    (t.name, rows)
}

/// The result of a replay.
#[derive(Debug, Default)]
pub(crate) struct Report {
    /// Rows with a value (error rows not counted).
    pub rows: usize,
    /// Error rows.
    pub error_rows: usize,
    /// Rows where the value is an infinity.
    pub infinite_rows: usize,
    /// The largest route O error of the value, in units of `eps * mag`.
    pub max_o_err: f64,
    /// The largest route O error of the derivative, in units of `eps * dmag`.
    pub max_d_err: f64,
}

fn t<T: Float>(v: Option<f64>) -> T {
    T::from_f64(v.unwrap_or(0.0))
}

fn check_value(
    at: &str,
    y: f64,
    want: f64,
    scale: f64,
    k: f64,
    e: f64,
    f: &mut Vec<String>,
) -> f64 {
    if want.is_infinite() {
        if y.to_bits() != want.to_bits() {
            f.push(format!("{at}: O: expected {want}, got {y:e}"));
        }
        return 0.0;
    }
    let err = (y - want).abs();
    let bound = k * e * scale;
    if !within(err, bound) {
        f.push(format!(
            "{at}: O: {y:e} vs oracle {want:e} (error {err:e}, bound {bound:e})"
        ));
    }
    if scale > 0.0 { err / (e * scale) } else { 0.0 }
}

fn common_checks<T: Float>(
    row: &Row,
    y: f64,
    at: &str,
    report: &mut Report,
    failures: &mut Vec<String>,
    parity_value: Option<Result<T, Error>>,
) {
    let e = eps::<T>();
    let Some(o) = row.o else {
        failures.push(format!("{at}: the row has no o column value"));
        return;
    };
    report.rows += 1;
    if o.is_infinite() {
        report.infinite_rows += 1;
    }
    let err = check_value(at, y, o, row.mag, row.k, e, failures);
    report.max_o_err = report.max_o_err.max(err);
    if let Some(xr) = row.x_ref {
        let bound = row.k * e * row.mag + (xr - o).abs();
        if !within((y - xr).abs(), bound) {
            failures.push(format!("{at}: X: {y:e} vs scipy {xr:e} (bound {bound:e})"));
        }
    }
    if let (Some(r), true) = (parity_value, o.is_finite()) {
        let sign = if row.n % 2 == 0 { 1.0 } else { -1.0 };
        match r {
            Ok(v) => {
                let v = v.to_f64();
                if !within((v - sign * o).abs(), 2.0 * row.k * e * row.mag) {
                    failures.push(format!(
                        "{at}: P: parity: value at -x is {v:e}, want {:e}",
                        sign * o
                    ));
                }
            }
            Err(err) => failures.push(format!("{at}: P: parity call gives {err}")),
        }
    }
}

fn parity_args(row: &Row) -> Option<(Option<f64>, Option<f64>, f64)> {
    match row.parity.as_str() {
        "sym" => Some((row.a, row.b, -row.x)),
        "swap" => Some((row.b, row.a, -row.x)),
        _ => None,
    }
}

/// Replays every row of `function` through the value form `f(n, a, b, x)`.
pub(crate) fn replay<T: Float, F: Fn(usize, T, T, T) -> Result<T, Error>>(
    function: &str,
    f: F,
) -> Report {
    let (file, rows) = rows::<T>(function);
    let mut report = Report::default();
    let mut failures = Vec::new();
    for row in &rows {
        let at = format!(
            "{function} n={} a={:?} b={:?} x={}",
            row.n, row.a, row.b, row.x
        );
        let r = f(row.n, t(row.a), t(row.b), T::from_f64(row.x));
        if let Some(name) = &row.error {
            report.error_rows += 1;
            expect_error(&at, r, name, &mut failures);
            continue;
        }
        let y = match r {
            Ok(y) => y.to_f64(),
            Err(err) => {
                failures.push(format!("{at}: error {err}"));
                continue;
            }
        };
        let pv = parity_args(row).map(|(a, b, x)| f(row.n, t(a), t(b), T::from_f64(x)));
        common_checks::<T>(row, y, &at, &mut report, &mut failures, pv);
    }
    finish(&file, &failures);
    report
}

/// Replays every row of `function` through the derivative form `f(n, a, b, x) -> (p, p')`.
pub(crate) fn replay_with_derivative<T: Float, F: Fn(usize, T, T, T) -> Result<(T, T), Error>>(
    function: &str,
    f: F,
) -> Report {
    let (file, rows) = rows::<T>(function);
    let e = eps::<T>();
    let mut report = Report::default();
    let mut failures = Vec::new();
    for row in &rows {
        let at = format!(
            "{function} (derivative form) n={} a={:?} b={:?} x={}",
            row.n, row.a, row.b, row.x
        );
        let r = f(row.n, t(row.a), t(row.b), T::from_f64(row.x));
        if let Some(name) = &row.error {
            report.error_rows += 1;
            expect_error(&at, r, name, &mut failures);
            continue;
        }
        let (y, dy) = match r {
            Ok((y, dy)) => (y.to_f64(), dy.to_f64()),
            Err(err) => {
                failures.push(format!("{at}: error {err}"));
                continue;
            }
        };
        let pv =
            parity_args(row).map(|(a, b, x)| f(row.n, t(a), t(b), T::from_f64(x)).map(|v| v.0));
        common_checks::<T>(row, y, &at, &mut report, &mut failures, pv);
        let Some(d) = row.d else {
            failures.push(format!("{at}: the row has no d column value"));
            continue;
        };
        if row.n == 0 && dy != 0.0 {
            failures.push(format!("{at}: P: p_0' = {dy:e}, not 0"));
        }
        let err = check_value(
            &format!("{at} derivative"),
            dy,
            d,
            row.dmag,
            row.k,
            e,
            &mut failures,
        );
        report.max_d_err = report.max_d_err.max(err);
    }
    finish(&file, &failures);
    report
}

/// Replays every row of `function` through the fill form `f(a, b, x, out)`: for each
/// `(a, b, x)` it fills `out` of length `N + 1` (`N` the largest order of the rows there)
/// and checks `out[n]` against each row. It also checks the errors: an empty `out`
/// (`EmptySlice` "out"), `out.len() - 1 > MAX_ORDER` (`OrderTooLarge` "out"), a bad `x`
/// and a bad parameter (the error rows of the function).
pub(crate) fn replay_all<T: Float, F: Fn(T, T, T, &mut [T]) -> Result<(), Error>>(
    function: &str,
    f: F,
) -> Report {
    let (file, rows) = rows::<T>(function);
    let mut report = Report::default();
    let mut failures = Vec::new();
    let mut groups: Vec<(Option<f64>, Option<f64>, f64, usize)> = Vec::new();
    for row in rows.iter().filter(|r| r.error.is_none()) {
        let key = (row.a, row.b, row.x);
        match groups.iter_mut().find(|g| (g.0, g.1, g.2) == key) {
            Some(g) => g.3 = g.3.max(row.n),
            None => groups.push((row.a, row.b, row.x, row.n)),
        }
    }
    for (a, b, x, nmax) in groups {
        let at = format!("{function} (fill form) a={a:?} b={b:?} x={x}");
        let mut out = vec![T::from_f64(f64::NAN); nmax + 1];
        if let Err(err) = f(t(a), t(b), T::from_f64(x), &mut out) {
            failures.push(format!("{at}: error {err}"));
            continue;
        }
        for row in rows
            .iter()
            .filter(|r| r.error.is_none() && (r.a, r.b, r.x) == (a, b, x))
        {
            let at = format!("{at} n={}", row.n);
            let Some(got) = out.get(row.n) else {
                failures.push(format!("{at}: order beyond the filled slice"));
                continue;
            };
            common_checks::<T>(
                row,
                got.to_f64(),
                &at,
                &mut report,
                &mut failures,
                None,
            );
        }
    }
    let Some(good) = rows.iter().find(|r| r.error.is_none()) else {
        failures.push(format!("{function}: no row without an error"));
        finish(&file, &failures);
        return report;
    };
    let (ga, gb) = (t(good.a), t(good.b));
    let at = format!("{function} (fill form)");
    expect_error(&at, f(ga, gb, T::HALF, &mut []), "out", &mut failures);
    let mut big = vec![T::ZERO; MAX_ORDER + 2];
    expect_error(&at, f(ga, gb, T::HALF, &mut big), "out", &mut failures);
    for row in rows.iter().filter(|r| r.error.is_some()) {
        let Some(name) = row.error.as_deref() else {
            continue;
        };
        if name == "n" {
            continue;
        }
        report.error_rows += 1;
        let mut out = [T::ZERO; 4];
        let r = f(t(row.a), t(row.b), T::from_f64(row.x), &mut out);
        expect_error(
            &format!("{at} a={:?} b={:?} x={}", row.a, row.b, row.x),
            r,
            name,
            &mut failures,
        );
    }
    finish(&file, &failures);
    report
}
