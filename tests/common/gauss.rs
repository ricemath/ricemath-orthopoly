//! Replay of `tests/fixtures/gauss.tsv` and `moments.tsv` (and their `_f32` twins).
//!
//! A rule is a group of rows with the same `rule a b n`, one row per node in rising order. A
//! test passes a closure `|a, b, nodes, weights| ...` that fills the two slices (length `n`);
//! a rule without parameters ignores `a` and `b`, and a closure of a routine with a `work`
//! slice makes that slice itself. Checks (`eps` the machine epsilon of the type):
//!
//! - Route O: `|y_x[i] - x[i]| <= kx * eps * s` and `|y_w[i] - w[i]| <= kw * eps * w[i]`.
//! - Route X: the same with the scipy values, plus `|x_ref - x|` (or `|w_ref - w|`).
//! - Route P: the nodes rise strictly and are inside `(lo, hi)` (Lobatto and Radau: ends
//!   included); the weights are greater than 0; parity `sym`: `y_x[i] = -y_x[n-1-i]` within
//!   `kx * eps * s`; every moment row of the rule: `|sum_i y_w[i] y_x[i]^j - mu| <= t * eps`
//!   (sum in f64; `j = 0` is the sum of the weights, `beta_0`). This is exactness for the
//!   polynomials of the degree of the rule.
//! - Errors ([`check_errors`], called by [`replay`]): empty slices (`EmptySlice` "nodes"),
//!   `weights.len() != nodes.len()` (`LengthMismatch` "weights"), `nodes.len() > MAX_ORDER`
//!   (`OrderTooLarge` "nodes"), a bad parameter (`InvalidInput` with its name), and for
//!   Gauss-Lobatto one node (`InvalidInput` "nodes").
#![cfg_attr(
    not(test),
    expect(
        clippy::panic,
        reason = "the infallible fixture replay interface must stop the report on a malformed fixture or poisoned cache"
    )
)]

use ricemath_orthopoly::{Error, Float, MAX_ORDER};

use super::{eps, expect_error, finish, less, num, opt, within, Table};

/// One Gauss rule of a fixture file.
#[derive(Clone, Debug)]
pub(crate) struct Rule {
    pub name: String,
    pub a: Option<f64>,
    pub b: Option<f64>,
    pub x: Vec<f64>,
    pub w: Vec<f64>,
    pub s: f64,
    pub kx: Vec<f64>,
    pub kw: Vec<f64>,
    pub lo: f64,
    pub hi: f64,
    pub symmetric: bool,
    pub x_ref: Vec<Option<f64>>,
    pub w_ref: Vec<Option<f64>>,
    /// `(j, mu, t)` of `moments.tsv`.
    pub moments: Vec<(i32, f64, f64)>,
}

impl Rule {
    /// The number of nodes.
    pub(crate) fn n(&self) -> usize {
        self.x.len()
    }
}

/// Every rule named `rule` in the gauss file of `T`, with its moment rows.
/// The files are parsed once per (rule, precision) in a test process; later calls get a copy.
pub(crate) fn rules<T: Float>(rule: &str) -> (String, Vec<Rule>) {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    type Cache = Mutex<HashMap<(String, u32), (String, Vec<Rule>)>>;
    static CACHE: OnceLock<Cache> = OnceLock::new();
    let key = (rule.to_owned(), T::MANTISSA_DIGITS);
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(hit) = cache
        .lock()
        .unwrap_or_else(|e| panic!("Gauss fixture cache: {e}"))
        .get(&key)
    {
        return hit.clone();
    }
    let parsed = parse_rules::<T>(rule).unwrap_or_else(|e| panic!("Gauss fixtures: {e}"));
    cache
        .lock()
        .unwrap_or_else(|e| panic!("Gauss fixture cache: {e}"))
        .insert(key, parsed.clone());
    parsed
}

fn parse_rules<T: Float>(rule: &str) -> Result<(String, Vec<Rule>), String> {
    let t = Table::read::<T>("gauss");
    let mut out: Vec<Rule> = Vec::new();
    for r in &t.rows {
        if t.field(r, "rule")? != rule {
            continue;
        }
        let f = |name: &str| t.field(r, name);
        let (a, b, i) = (
            opt(f("a")?),
            opt(f("b")?),
            f("i")?.parse::<usize>().map_err(|e| e.to_string())?,
        );
        if i == 0 {
            out.push(Rule {
                name: rule.to_string(),
                a,
                b,
                x: Vec::new(),
                w: Vec::new(),
                s: num(f("s")?),
                kx: Vec::new(),
                kw: Vec::new(),
                lo: num(f("lo")?),
                hi: num(f("hi")?),
                symmetric: f("parity")? == "sym",
                x_ref: Vec::new(),
                w_ref: Vec::new(),
                moments: Vec::new(),
            });
        }
        let g = out.last_mut().ok_or("node row before index zero")?;
        assert_eq!(g.x.len(), i, "{}: node rows out of order", t.name);
        g.x.push(num(f("x")?));
        g.w.push(num(f("w")?));
        g.kx.push(num(f("kx")?));
        g.kw.push(num(f("kw")?));
        g.x_ref.push(opt(f("x_ref")?));
        g.w_ref.push(opt(f("w_ref")?));
    }
    assert!(!out.is_empty(), "{}: no rows for {rule}", t.name);
    let m = Table::read::<T>("moments");
    for r in &m.rows {
        if m.field(r, "rule")? != rule {
            continue;
        }
        let f = |name: &str| m.field(r, name);
        let (a, b, n) = (
            opt(f("a")?),
            opt(f("b")?),
            f("n")?.parse::<usize>().map_err(|e| e.to_string())?,
        );
        let g = out
            .iter_mut()
            .find(|g| g.a == a && g.b == b && g.n() == n)
            .ok_or_else(|| format!("{}: moment row without a rule: {r:?}", m.name))?;
        g.moments.push((
            f("j")?
                .parse()
                .map_err(|e: core::num::ParseIntError| e.to_string())?,
            num(f("mu")?),
            num(f("t")?),
        ));
    }
    Ok((t.name, out))
}

/// The result of a replay.
#[derive(Debug, Default)]
pub(crate) struct Report {
    /// Rules replayed.
    pub rules: usize,
    /// Nodes checked.
    pub nodes: usize,
    /// Moment rows checked.
    pub moments: usize,
    /// The largest node error, in units of `eps * s`.
    pub max_x_err: f64,
    /// The largest relative weight error, in units of `eps`.
    pub max_w_err: f64,
}

fn t<T: Float>(v: Option<f64>) -> T {
    T::from_f64(v.unwrap_or(0.0))
}

/// Checks the nodes `y_x` and weights `y_w` computed for `g` (routes O, X and P).
pub(crate) fn check_rule(
    g: &Rule,
    y_x: &[f64],
    y_w: &[f64],
    e: f64,
    report: &mut Report,
    failures: &mut Vec<String>,
) {
    let at = format!("{} a={:?} b={:?} n={}", g.name, g.a, g.b, g.n());
    let n = g.n();
    report.rules += 1;
    if !check_lengths(g, y_x, y_w, &at, failures) {
        return;
    }
    let ends = g.name.contains("lobatto") || g.name.contains("radau");
    for i in 0..n {
        report.nodes += 1;
        let (Some(&x), Some(&w), Some(&ox), Some(&ow), Some(&kx), Some(&kw), Some(&xr), Some(&wr)) = (
            y_x.get(i),
            y_w.get(i),
            g.x.get(i),
            g.w.get(i),
            g.kx.get(i),
            g.kw.get(i),
            g.x_ref.get(i),
            g.w_ref.get(i),
        ) else {
            failures.push(format!("{at} i={i}: missing node data"));
            return;
        };
        let ex = (x - ox).abs();
        let ew = (w - ow).abs();
        report.max_x_err = report.max_x_err.max(ex / (e * g.s));
        report.max_w_err = report.max_w_err.max(ew / (e * ow));
        if !within(ex, kx * e * g.s) {
            failures.push(format!(
                "{at} i={i}: O: node {x:e} vs oracle {ox:e} (kx = {kx})"
            ));
        }
        if !within(ew, kw * e * ow) {
            failures.push(format!(
                "{at} i={i}: O: weight {w:e} vs oracle {ow:e} (kw = {kw})"
            ));
        }
        if let Some(xr) = xr {
            if !within((x - xr).abs(), kx * e * g.s + (xr - ox).abs()) {
                failures.push(format!("{at} i={i}: X: node {x:e} vs scipy {xr:e}"));
            }
        }
        if let Some(wr) = wr {
            if !within((w - wr).abs(), kw * e * ow + (wr - ow).abs()) {
                failures.push(format!("{at} i={i}: X: weight {w:e} vs scipy {wr:e}"));
            }
        }
        if !less(0.0, w) {
            failures.push(format!("{at} i={i}: P: weight {w:e} is not greater than 0"));
        }
        let inside = if ends {
            g.lo <= x && x <= g.hi
        } else {
            g.lo < x && x < g.hi
        };
        if !inside {
            failures.push(format!("{at} i={i}: P: node {x:e} is outside the support"));
        }
        if y_x
            .get(i.wrapping_sub(1))
            .is_some_and(|&previous| !less(previous, x))
        {
            failures.push(format!("{at} i={i}: P: nodes do not rise"));
        }
        if g.symmetric
            && y_x
                .get(n - 1 - i)
                .is_some_and(|&opposite| !within((x + opposite).abs(), kx * e * g.s))
        {
            failures.push(format!("{at} i={i}: P: nodes are not symmetric"));
        }
    }
    check_moments(g, y_x, y_w, e, &at, report, failures);
}

fn check_lengths(g: &Rule, y_x: &[f64], y_w: &[f64], at: &str, failures: &mut Vec<String>) -> bool {
    let n = g.n();
    let lengths = [
        y_x.len(),
        y_w.len(),
        g.w.len(),
        g.kx.len(),
        g.kw.len(),
        g.x_ref.len(),
        g.w_ref.len(),
    ];
    if lengths.iter().any(|&len| len != n) {
        failures.push(format!(
            "{at}: node and weight arrays must all have length {n}: {lengths:?}"
        ));
        return false;
    }
    true
}

fn check_moments(
    g: &Rule,
    y_x: &[f64],
    y_w: &[f64],
    e: f64,
    at: &str,
    report: &mut Report,
    failures: &mut Vec<String>,
) {
    for &(j, mu, tol) in &g.moments {
        report.moments += 1;
        let sum: f64 = y_w.iter().zip(y_x).map(|(&w, &x)| w * x.powi(j)).sum();
        if !within((sum - mu).abs(), tol * e) {
            failures.push(format!(
                "{at}: P: moment j={j}: {sum:e} vs {mu:e} (bound {:e})",
                tol * e
            ));
        }
    }
}

/// Replays every rule named `rule` through `f(a, b, nodes, weights)`, then [`check_errors`].
pub(crate) fn replay<T: Float, F: Fn(T, T, &mut [T], &mut [T]) -> Result<(), Error>>(
    rule: &str,
    f: F,
) -> Report {
    let report = replay_values::<T, _>(rule, &f);
    let (file, _) = rules::<T>(rule);
    let mut failures = Vec::new();
    check_errors::<T, _>(rule, &f, &mut failures);
    finish(&file, &failures);
    report
}

/// The value part of [`replay`] (routes O, X and P), without the error checks.
pub(crate) fn replay_values<T: Float, F: Fn(T, T, &mut [T], &mut [T]) -> Result<(), Error>>(
    rule: &str,
    f: F,
) -> Report {
    let (file, groups) = rules::<T>(rule);
    let e = eps::<T>();
    let mut report = Report::default();
    let mut failures = Vec::new();
    for g in &groups {
        let n = g.n();
        let mut nodes = vec![T::from_f64(f64::NAN); n];
        let mut weights = vec![T::from_f64(f64::NAN); n];
        if let Err(err) = f(t(g.a), t(g.b), &mut nodes, &mut weights) {
            failures.push(format!("{rule} a={:?} b={:?} n={n}: error {err}", g.a, g.b));
            continue;
        }
        let y_x: Vec<f64> = nodes.iter().map(|v| v.to_f64()).collect();
        let y_w: Vec<f64> = weights.iter().map(|v| v.to_f64()).collect();
        check_rule(g, &y_x, &y_w, e, &mut report, &mut failures);
    }
    finish(&file, &failures);
    report
}

/// The error checks of a rule routine (see the module doc).
pub(crate) fn check_errors<T: Float, F: Fn(T, T, &mut [T], &mut [T]) -> Result<(), Error>>(
    rule: &str,
    f: F,
    failures: &mut Vec<String>,
) {
    let (good_a, good_b) = (T::from_f64(0.5), T::from_f64(0.25));
    let at = format!("{rule} errors");
    expect_error(&at, f(good_a, good_b, &mut [], &mut []), "nodes", failures);
    let (mut x, mut w) = ([T::ZERO; 3], [T::ZERO; 2]);
    expect_error(&at, f(good_a, good_b, &mut x, &mut w), "weights", failures);
    let (mut bx, mut bw) = (vec![T::ZERO; MAX_ORDER + 1], vec![T::ZERO; MAX_ORDER + 1]);
    expect_error(&at, f(good_a, good_b, &mut bx, &mut bw), "nodes", failures);
    let bad: &[(f64, f64, &str)] = match rule {
        "gauss_gen_laguerre" => &[(-1.0, 0.0, "alpha"), (f64::NAN, 0.0, "alpha")],
        "gauss_gegenbauer" => &[(0.0, 0.0, "lambda"), (-0.5, 0.0, "lambda")],
        "gauss_jacobi" => &[
            (-1.0, 0.0, "alpha"),
            (0.0, -1.0, "beta"),
            (0.0, f64::INFINITY, "beta"),
        ],
        _ => &[],
    };
    for &(a, b, name) in bad {
        let (mut x, mut w) = ([T::ZERO; 3], [T::ZERO; 3]);
        let r = f(T::from_f64(a), T::from_f64(b), &mut x, &mut w);
        expect_error(&format!("{at} a={a} b={b}"), r, name, failures);
    }
    if rule == "gauss_lobatto_legendre" {
        let (mut x, mut w) = ([T::ZERO; 1], [T::ZERO; 1]);
        expect_error(&at, f(good_a, good_b, &mut x, &mut w), "nodes", failures);
    }
}

/// The oracle rule `(x, w)` of `rule a b n`, rounded to `T` (the input of the discrete-measure
/// tests).
pub(crate) fn oracle<T: Float>(
    rule: &str,
    a: Option<f64>,
    b: Option<f64>,
    n: usize,
) -> Option<(Vec<T>, Vec<T>)> {
    let (_, groups) = rules::<T>(rule);
    groups
        .into_iter()
        .find(|g| g.a == a && g.b == b && g.n() == n)
        .map(|g| {
            (
                g.x.iter().map(|&v| T::from_f64(v)).collect(),
                g.w.iter().map(|&v| T::from_f64(v)).collect(),
            )
        })
}
