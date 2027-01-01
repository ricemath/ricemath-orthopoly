//! Replay of `recurrence.tsv`, `series.tsv` and `discrete.tsv` (and their `_f32` twins).
//!
//! - Recurrence coefficients: a row holds `family a b k`, the oracle `alpha_k`, `beta_k`, a
//!   `scale` and `k_tol`. Check: `|y_alpha - alpha| <= k_tol * eps * scale`,
//!   `|y_beta - beta| <= k_tol * eps * beta`. Route P: a symmetric family gives `alpha_k = 0`
//!   exactly; `beta_k > 0`. Error rows name the bad input (`"k"`, `"alpha"`, ...).
//! - Series: a row holds the coefficients `c_0..c_{N-1}`, `x`, the oracle sum `o`, `mag` and
//!   `k`. Check `|y - o| <= k * eps * mag`. Route P: the direct sum `sum_k c_k p_k(x)` with the
//!   crate's evaluation of the family (a different algorithm) agrees within `2 * k * eps * mag`.
//! - Discrete measures: the input is the oracle Gauss rule of `gauss.tsv` rounded to the type;
//!   the output `alpha_0..alpha_{n-1}`, `beta_0..beta_{n-1}` must meet the rows of the method
//!   with `|y_alpha - alpha| <= k_tol * eps * scale`, `|y_beta - beta| <= k_tol * eps * beta`.
#![cfg_attr(
    not(test),
    expect(
        clippy::panic,
        reason = "the infallible fixture replay interface must stop the report on a malformed fixture or poisoned cache"
    )
)]

use ricemath_orthopoly::chebyshev::chebyshev_t;
use ricemath_orthopoly::legendre::legendre_p;
use ricemath_orthopoly::{Error, Family, Float};

use super::{eps, expect_error, family, finish, gauss, less, num, opt, within, Table};

/// One row of a recurrence fixture file.
#[derive(Clone, Debug)]
pub(crate) struct RecRow {
    pub family: String,
    pub a: Option<f64>,
    pub b: Option<f64>,
    pub k: usize,
    pub alpha: Option<f64>,
    pub beta: Option<f64>,
    pub scale: f64,
    pub k_tol: f64,
    pub error: Option<String>,
}

/// Every row of the recurrence file of `T`.
/// The file is parsed once per precision in a test process; later calls get a copy.
pub(crate) fn rec_rows<T: Float>() -> (String, Vec<RecRow>) {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    type Cache = Mutex<HashMap<u32, (String, Vec<RecRow>)>>;
    static CACHE: OnceLock<Cache> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(hit) = cache
        .lock()
        .unwrap_or_else(|e| panic!("recurrence fixture cache: {e}"))
        .get(&T::MANTISSA_DIGITS)
    {
        return hit.clone();
    }
    let parsed = parse_rec_rows::<T>().unwrap_or_else(|e| panic!("recurrence fixtures: {e}"));
    cache
        .lock()
        .unwrap_or_else(|e| panic!("recurrence fixture cache: {e}"))
        .insert(T::MANTISSA_DIGITS, parsed.clone());
    parsed
}

fn parse_rec_rows<T: Float>() -> Result<(String, Vec<RecRow>), String> {
    let t = Table::read::<T>("recurrence");
    let rows = t
        .rows
        .iter()
        .map(|r| {
            let f = |name: &str| t.field(r, name);
            Ok(RecRow {
                family: f("family")?.to_string(),
                a: opt(f("a")?),
                b: opt(f("b")?),
                k: f("k")?
                    .parse()
                    .map_err(|e: core::num::ParseIntError| e.to_string())?,
                alpha: opt(f("alpha")?),
                beta: opt(f("beta")?),
                scale: opt(f("scale")?).unwrap_or(0.0),
                k_tol: num(f("k_tol")?),
                error: (f("error")? != "-").then_some(f("error")?.to_string()),
            })
        })
        .collect::<Result<_, String>>()?;
    Ok((t.name, rows))
}

fn fam<T: Float>(r: &RecRow) -> Family<T> {
    family::<T>(&r.family, r.a.unwrap_or(f64::NAN), r.b.unwrap_or(f64::NAN))
}

fn check_ab(at: &str, ya: f64, yb: f64, r: &RecRow, sym: bool, e: f64, failures: &mut Vec<String>) {
    let (Some(al), Some(be)) = (r.alpha, r.beta) else {
        failures.push(format!("{at}: missing oracle recurrence coefficients"));
        return;
    };
    if !within((ya - al).abs(), r.k_tol * e * r.scale) {
        failures.push(format!("{at}: O: alpha {ya:e} vs oracle {al:e}"));
    }
    if !within((yb - be).abs(), r.k_tol * e * be) {
        failures.push(format!("{at}: O: beta {yb:e} vs oracle {be:e}"));
    }
    if sym && ya != 0.0 {
        failures.push(format!(
            "{at}: P: alpha {ya:e} of a symmetric family is not 0"
        ));
    }
    if !less(0.0, yb) {
        failures.push(format!("{at}: P: beta {yb:e} is not greater than 0"));
    }
}

/// Replays every row through `f(family, k) -> (alpha_k, beta_k)`. Returns the rows replayed.
pub(crate) fn replay_recurrence<T: Float, F: Fn(Family<T>, usize) -> Result<(T, T), Error>>(
    f: F,
) -> usize {
    let (file, rows) = rec_rows::<T>();
    let e = eps::<T>();
    let mut failures = Vec::new();
    for r in &rows {
        let at = format!("{} a={:?} b={:?} k={}", r.family, r.a, r.b, r.k);
        let fam = fam::<T>(r);
        let res = f(fam, r.k);
        if let Some(name) = &r.error {
            expect_error(&at, res, name, &mut failures);
            continue;
        }
        match res {
            Ok((a, b)) => check_ab(
                &at,
                a.to_f64(),
                b.to_f64(),
                r,
                fam.is_symmetric(),
                e,
                &mut failures,
            ),
            Err(err) => failures.push(format!("{at}: error {err}")),
        }
    }
    finish(&file, &failures);
    rows.len()
}

/// Replays the rows with `k <= 64` through the table form `f(family, alpha, beta)` (slices of
/// length 65 for each family and parameter set), and checks the errors: empty slices
/// (`EmptySlice` "alpha"), `beta.len() != alpha.len()` (`LengthMismatch` "beta"), a length
/// above `MAX_ORDER + 1` (`OrderTooLarge` "alpha") and bad parameters. Returns the rows checked.
pub(crate) fn replay_recurrence_table<
    T: Float,
    F: Fn(Family<T>, &mut [T], &mut [T]) -> Result<(), Error>,
>(
    f: F,
) -> usize {
    let (file, rows) = rec_rows::<T>();
    let e = eps::<T>();
    let mut failures = Vec::new();
    let mut checked = 0;
    let mut keys: Vec<(String, Option<f64>, Option<f64>)> = Vec::new();
    for r in rows.iter().filter(|r| r.error.is_none()) {
        let key = (r.family.clone(), r.a, r.b);
        if !keys.contains(&key) {
            keys.push(key);
        }
    }
    for (name, a, b) in &keys {
        let group: Vec<&RecRow> = rows
            .iter()
            .filter(|r| {
                r.error.is_none() && &r.family == name && r.a == *a && r.b == *b && r.k <= 64
            })
            .collect();
        let Some(first) = group.first() else {
            failures.push(format!("{name} a={a:?} b={b:?}: no recurrence rows"));
            continue;
        };
        let fam = fam::<T>(first);
        let (mut al, mut be) = (
            vec![T::from_f64(f64::NAN); 65],
            vec![T::from_f64(f64::NAN); 65],
        );
        let at = format!("{name} a={a:?} b={b:?} (table form)");
        if let Err(err) = f(fam, &mut al, &mut be) {
            failures.push(format!("{at}: error {err}"));
            continue;
        }
        for r in group {
            let at = format!("{at} k={}", r.k);
            check_ab(
                &at,
                al.get(r.k).map_or(f64::NAN, |v| v.to_f64()),
                be.get(r.k).map_or(f64::NAN, |v| v.to_f64()),
                r,
                fam.is_symmetric(),
                e,
                &mut failures,
            );
            checked += 1;
        }
    }
    for (r, error) in rows.iter().filter_map(|r| {
        r.error
            .as_deref()
            .filter(|&n| n != "k")
            .map(|error| (r, error))
    }) {
        let (mut al, mut be) = ([T::ZERO; 3], [T::ZERO; 3]);
        let at = format!("{} a={:?} b={:?} (table form)", r.family, r.a, r.b);
        expect_error(&at, f(fam::<T>(r), &mut al, &mut be), error, &mut failures);
    }
    let at = "recurrence table form errors";
    expect_error(
        at,
        f(Family::Legendre, &mut [], &mut []),
        "alpha",
        &mut failures,
    );
    let (mut a, mut b) = ([T::ZERO; 3], [T::ZERO; 2]);
    expect_error(
        at,
        f(Family::Legendre, &mut a, &mut b),
        "beta",
        &mut failures,
    );
    let n = ricemath_orthopoly::MAX_ORDER + 2;
    let (mut a, mut b) = (vec![T::ZERO; n], vec![T::ZERO; n]);
    expect_error(
        at,
        f(Family::Legendre, &mut a, &mut b),
        "alpha",
        &mut failures,
    );
    finish(&file, &failures);
    checked
}

/// The oracle `alpha_0..alpha_{n-1}`, `beta_0..beta_{n-1}` of a family (fixture family name),
/// rounded to `T` (the input of the Golub-Welsch tests).
pub(crate) fn coefficients<T: Float>(
    family: &str,
    a: Option<f64>,
    b: Option<f64>,
    n: usize,
) -> (Vec<T>, Vec<T>) {
    try_coefficients::<T>(family, a, b, n).unwrap_or_else(|e| panic!("coefficients fixtures: {e}"))
}

fn try_coefficients<T: Float>(
    family: &str,
    a: Option<f64>,
    b: Option<f64>,
    n: usize,
) -> Result<(Vec<T>, Vec<T>), String> {
    let (file, rows) = rec_rows::<T>();
    let mut al = vec![T::ZERO; n];
    let mut be = vec![T::ZERO; n];
    let mut found = 0;
    for r in rows
        .iter()
        .filter(|r| r.family == family && r.a == a && r.b == b && r.error.is_none() && r.k < n)
    {
        *al.get_mut(r.k).ok_or("alpha index outside output")? =
            T::from_f64(r.alpha.ok_or("missing alpha")?);
        *be.get_mut(r.k).ok_or("beta index outside output")? =
            T::from_f64(r.beta.ok_or("missing beta")?);
        found += 1;
    }
    assert_eq!(
        found, n,
        "{file}: {family} a={a:?} b={b:?}: fewer than {n} rows"
    );
    Ok((al, be))
}

/// Replays every row of `function` (`chebyshev_series` or `legendre_series`) through
/// `f(coeffs, x)`, and checks the errors: empty coefficients (`EmptySlice` "coeffs"), a NaN
/// coefficient (`InvalidInput` "coeffs") and a NaN `x` (`InvalidInput` "x"). Returns the rows.
pub(crate) fn replay_series<T: Float, F: Fn(&[T], T) -> Result<T, Error>>(
    function: &str,
    f: F,
) -> usize {
    try_replay_series::<T, F>(function, f).unwrap_or_else(|e| panic!("replay_series fixtures: {e}"))
}

fn try_replay_series<T: Float, F: Fn(&[T], T) -> Result<T, Error>>(
    function: &str,
    f: F,
) -> Result<usize, String> {
    let t = Table::read::<T>("series");
    let e = eps::<T>();
    let mut failures = Vec::new();
    let mut n = 0;
    for r in &t.rows {
        if t.field(r, "function")? != function {
            continue;
        }
        n += 1;
        let coeffs: Vec<T> = t
            .field(r, "coeffs")?
            .split(',')
            .map(|v| T::from_f64(num(v)))
            .collect();
        let x = T::from_f64(num(t.field(r, "x")?));
        let (o, mag, k) = (
            num(t.field(r, "o")?),
            num(t.field(r, "mag")?),
            num(t.field(r, "k")?),
        );
        let at = format!(
            "{function} set={} x={}",
            t.field(r, "set")?,
            t.field(r, "x")?
        );
        let y = match f(&coeffs, x) {
            Ok(y) => y.to_f64(),
            Err(err) => {
                failures.push(format!("{at}: error {err}"));
                continue;
            }
        };
        if !within((y - o).abs(), k * e * mag) {
            failures.push(format!("{at}: O: {y:e} vs oracle {o:e}"));
        }
        let mut direct = 0.0_f64;
        for (i, &ci) in coeffs.iter().enumerate() {
            let p = if function == "chebyshev_series" {
                chebyshev_t(i, x)
            } else {
                legendre_p(i, x)
            };
            direct += ci.to_f64() * p.map_err(|e| e.to_string())?.to_f64();
        }
        if !within((y - direct).abs(), 2.0 * k * e * mag) {
            failures.push(format!("{at}: P: {y:e} vs the direct sum {direct:e}"));
        }
    }
    assert!(n > 0, "{}: no rows for {function}", t.name);
    let at = format!("{function} errors");
    expect_error(&at, f(&[], T::HALF), "coeffs", &mut failures);
    expect_error(
        &at,
        f(&[T::ONE, T::from_f64(f64::NAN)], T::HALF),
        "coeffs",
        &mut failures,
    );
    expect_error(
        &at,
        f(&[T::ONE, T::ONE], T::from_f64(f64::NAN)),
        "x",
        &mut failures,
    );
    finish(&t.name, &failures);
    Ok(n)
}

/// Replays every row of `method` (`stieltjes` or `lanczos`) through
/// `f(nodes, weights, alpha, beta)` (the closure makes its own `work` slice), and checks the
/// errors: empty nodes (`EmptySlice` "nodes"), `weights.len() != nodes.len()`
/// (`LengthMismatch` "weights"), `beta.len() != alpha.len()` (`LengthMismatch` "beta"),
/// `alpha.len() > nodes.len()` (`LengthMismatch` "alpha"), a weight that is not greater than
/// 0 (`InvalidInput` "weights") and a NaN node (`InvalidInput` "nodes"). Returns the rows.
pub(crate) fn replay_discrete<
    T: Float,
    F: Fn(&[T], &[T], &mut [T], &mut [T]) -> Result<(), Error>,
>(
    method: &str,
    f: F,
) -> usize {
    try_replay_discrete::<T, F>(method, f)
        .unwrap_or_else(|e| panic!("replay_discrete fixtures: {e}"))
}

fn try_replay_discrete<T: Float, F: Fn(&[T], &[T], &mut [T], &mut [T]) -> Result<(), Error>>(
    method: &str,
    f: F,
) -> Result<usize, String> {
    let t = Table::read::<T>("discrete");
    let e = eps::<T>();
    let mut failures = Vec::new();
    let mut rows = Vec::new();
    for r in &t.rows {
        if t.field(r, "method")? == method {
            rows.push(r);
        }
    }
    assert!(!rows.is_empty(), "{}: no rows for {method}", t.name);
    let mut i = 0;
    while i < rows.len() {
        let r = *rows.get(i).ok_or("missing discrete group")?;
        let (rule, a, b) = (
            t.field(r, "rule")?.to_string(),
            opt(t.field(r, "a")?),
            opt(t.field(r, "b")?),
        );
        let n: usize = t
            .field(r, "n")?
            .parse()
            .map_err(|e: core::num::ParseIntError| e.to_string())?;
        let at = format!("{method} {rule} a={a:?} b={b:?} n={n}");
        let (x, w) =
            gauss::oracle::<T>(&rule, a, b, n).unwrap_or_else(|| panic!("{at}: no oracle rule"));
        let (mut al, mut be) = (
            vec![T::from_f64(f64::NAN); n],
            vec![T::from_f64(f64::NAN); n],
        );
        let res = f(&x, &w, &mut al, &mut be);
        for k in 0..n {
            let r = *rows.get(i + k).ok_or("short discrete group")?;
            assert_eq!(
                t.field(r, "k")?
                    .parse::<usize>()
                    .map_err(|e| e.to_string())?,
                k,
                "{}: rows out of order",
                t.name
            );
            if res.is_err() {
                continue;
            }
            let row = RecRow {
                family: String::new(),
                a,
                b,
                k,
                alpha: opt(t.field(r, "alpha")?),
                beta: opt(t.field(r, "beta")?),
                scale: num(t.field(r, "scale")?),
                k_tol: num(t.field(r, "k_tol")?),
                error: None,
            };
            check_ab(
                &format!("{at} k={k}"),
                al.get(k).ok_or("missing alpha output")?.to_f64(),
                be.get(k).ok_or("missing beta output")?.to_f64(),
                &row,
                false,
                e,
                &mut failures,
            );
        }
        if let Err(err) = res {
            failures.push(format!("{at}: error {err}"));
        }
        i += n;
    }
    check_discrete_errors(method, &f, &mut failures);
    finish(&t.name, &failures);
    Ok(rows.len())
}

fn check_discrete_errors<T: Float, F: Fn(&[T], &[T], &mut [T], &mut [T]) -> Result<(), Error>>(
    method: &str,
    f: &F,
    failures: &mut Vec<String>,
) {
    let at = format!("{method} errors");
    let (x, w) = ([-T::HALF, T::ZERO, T::HALF], [T::ONE; 3]);
    let (mut a2, mut b2) = ([T::ZERO; 2], [T::ZERO; 2]);
    expect_error(&at, f(&[], &[], &mut a2, &mut b2), "nodes", failures);
    expect_error(
        &at,
        f(&x, &[T::ONE; 2], &mut a2, &mut b2),
        "weights",
        failures,
    );
    expect_error(&at, f(&x, &w, &mut a2, &mut [T::ZERO; 1]), "beta", failures);
    expect_error(
        &at,
        f(&x, &w, &mut [T::ZERO; 4], &mut [T::ZERO; 4]),
        "alpha",
        failures,
    );
    expect_error(
        &at,
        f(&x, &[T::ONE, T::ZERO, T::ONE], &mut a2, &mut b2),
        "weights",
        failures,
    );
    let bad = [-T::HALF, T::from_f64(f64::NAN), T::HALF];
    expect_error(&at, f(&bad, &w, &mut a2, &mut b2), "nodes", failures);
}
