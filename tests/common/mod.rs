//! The fixture reader and the replay helpers, shared by every test file (`mod common;`).
//!
//! - [`eval`]: polynomial values, derivatives and the fill forms (`tests/fixtures/eval.tsv`).
//! - [`gauss`]: Gauss rules and their moments (`gauss.tsv`, `moments.tsv`).
//! - [`tables`]: recurrence coefficients, Clenshaw series and discrete measures
//!   (`recurrence.tsv`, `series.tsv`, `discrete.tsv`).
//!
//! Each file has an `_f32` twin; a helper reads the file of the type `T`. The rules of the
//! routes O, X and P are written in the header of each fixture file and in the doc of each
//! helper. A helper collects every failed check and panics at the end with the text
//! `failed rows` and the list. `tests/replay_guard.rs` proves that the helpers reject wrong
//! results.
//!
//! Each integration target compiles its own copy of these helpers.
#![cfg_attr(
    not(test),
    expect(
        clippy::panic,
        reason = "test helper module: it reports a broken fixture row or a failed check by panic, as a test does; the integration-test crates include it as a plain module, so clippy does not see a test cfg"
    )
)]

pub(crate) mod eval;
pub(crate) mod gauss;
pub(crate) mod tables;

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use ricemath_orthopoly::{Error, Family, Float};

/// Each integration target uses a different subset of the shared helpers. This names every
/// helper once, so none of them is dead code in a target that does not call it.
const _: () = {
    type Value = fn(usize, f64, f64, f64) -> Result<f64, Error>;
    type Pair = fn(usize, f64, f64, f64) -> Result<(f64, f64), Error>;
    type Fill = fn(f64, f64, f64, &mut [f64]) -> Result<(), Error>;
    type Gauss = fn(f64, f64, &mut [f64], &mut [f64]) -> Result<(), Error>;
    type Rec = fn(Family<f64>, usize) -> Result<(f64, f64), Error>;
    type RecTable = fn(Family<f64>, &mut [f64], &mut [f64]) -> Result<(), Error>;
    type Series = fn(&[f64], f64) -> Result<f64, Error>;
    type Discrete = fn(&[f64], &[f64], &mut [f64], &mut [f64]) -> Result<(), Error>;

    let _ = (Table::read::<f64>, Table::col, Table::index);
    let _ = (
        num,
        opt,
        within,
        less,
        eps::<f64>,
        error_name,
        expect_error::<f64>,
    );
    let _ = (finish, family::<f64>, rule_family);
    let _ = (eval::rows::<f64>, eval::replay::<f64, Value>);
    let _ = (
        eval::replay_with_derivative::<f64, Pair>,
        eval::replay_all::<f64, Fill>,
    );
    let _ = (gauss::Rule::n, gauss::rules::<f64>, gauss::check_rule);
    let _ = (
        gauss::replay::<f64, Gauss>,
        gauss::replay_values::<f64, Gauss>,
    );
    let _ = (gauss::check_errors::<f64, Gauss>, gauss::oracle::<f64>);
    let _ = (tables::rec_rows::<f64>, tables::coefficients::<f64>);
    let _ = tables::replay_recurrence::<f64, Rec>;
    let _ = tables::replay_recurrence_table::<f64, RecTable>;
    let _ = tables::replay_series::<f64, Series>;
    let _ = tables::replay_discrete::<f64, Discrete>;
    let _ = |r: &eval::Row| r.function.len();
};

/// One fixture file: the column names and the data rows (the header lines `#` are skipped).
pub(crate) struct Table {
    pub name: String,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

impl Table {
    /// Reads `tests/fixtures/<base>.tsv` (f64) or `<base>_f32.tsv` (f32).
    pub(crate) fn read<T: Float>(base: &str) -> Self {
        let name = if T::MANTISSA_DIGITS == 53 {
            format!("{base}.tsv")
        } else {
            format!("{base}_f32.tsv")
        };
        let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", &name]
            .iter()
            .collect();
        let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let columns: Vec<String> = lines
            .next()
            .unwrap_or_else(|| panic!("{name}: no column line"))
            .split('\t')
            .map(str::to_string)
            .collect();
        let rows: Vec<Vec<String>> = lines
            .map(|l| {
                let f: Vec<String> = l.split('\t').map(str::to_string).collect();
                assert_eq!(f.len(), columns.len(), "{name}: bad row {l:?}");
                f
            })
            .collect();
        Self {
            name,
            columns,
            rows,
        }
    }

    /// The index of a column.
    pub(crate) fn col(&self, column: &str) -> usize {
        self.columns
            .iter()
            .position(|c| c == column)
            .unwrap_or_else(|| panic!("{}: no column {column}", self.name))
    }

    /// A checked fixture cell, with the file and column in the error.
    pub(crate) fn field<'a>(&self, row: &'a [String], column: &str) -> Result<&'a str, String> {
        self.columns
            .iter()
            .position(|c| c == column)
            .and_then(|i| row.get(i))
            .map(String::as_str)
            .ok_or_else(|| format!("{}: missing column or cell {column}", self.name))
    }

    /// A map from the column name to its index.
    pub(crate) fn index(&self) -> HashMap<String, usize> {
        self.columns
            .iter()
            .enumerate()
            .map(|(i, c)| (c.clone(), i))
            .collect()
    }
}

/// A number field (`inf`, `-inf` and shortest round-trip decimal text).
pub(crate) fn num(field: &str) -> f64 {
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad number {field:?}: {e}"))
}

/// An optional number field (`-` is none).
pub(crate) fn opt(field: &str) -> Option<f64> {
    (field != "-").then(|| num(field))
}

/// `err <= bound` (false for NaN): the form of every bound check of the helpers.
pub(crate) fn within(err: f64, bound: f64) -> bool {
    err <= bound
}

/// `a < b` (false for NaN).
pub(crate) fn less(a: f64, b: f64) -> bool {
    a < b
}

/// The machine epsilon of `T` as `f64`.
pub(crate) fn eps<T: Float>() -> f64 {
    T::EPSILON.to_f64()
}

/// The name in an error (`InvalidInput`, `OrderTooLarge`, `LengthMismatch`, `EmptySlice`).
pub(crate) fn error_name(e: &Error) -> Option<&'static str> {
    match e {
        Error::InvalidInput { name, .. }
        | Error::OrderTooLarge { name, .. }
        | Error::LengthMismatch { name, .. }
        | Error::EmptySlice { name } => Some(name),
        _ => None,
    }
}

/// Checks that `r` is an error that names `name`.
pub(crate) fn expect_error<V: core::fmt::Debug>(
    at: &str,
    r: Result<V, Error>,
    name: &str,
    failures: &mut Vec<String>,
) {
    match r {
        Err(e) if error_name(&e) == Some(name) => {}
        other => failures.push(format!(
            "{at}: expected an error that names {name}, got {other:?}"
        )),
    }
}

/// Panics with the list of failures, if there is one.
pub(crate) fn finish(file: &str, failures: &[String]) {
    assert!(
        failures.is_empty(),
        "{file}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// The family of a fixture family name (`legendre`, `chebyshev_t`, `chebyshev_u`,
/// `hermite_h`, `hermite_he`, `laguerre`, `gegenbauer`, `jacobi`) with the parameters `a`, `b`.
pub(crate) fn family<T: Float>(name: &str, a: f64, b: f64) -> Family<T> {
    let (a, b) = (T::from_f64(a), T::from_f64(b));
    match name {
        "legendre" => Family::Legendre,
        "chebyshev_t" => Family::ChebyshevT,
        "chebyshev_u" => Family::ChebyshevU,
        "hermite_h" => Family::HermiteH,
        "hermite_he" => Family::HermiteHe,
        "laguerre" => Family::Laguerre { alpha: a },
        "gegenbauer" => Family::Gegenbauer { lambda: a },
        "jacobi" => Family::Jacobi { alpha: a, beta: b },
        _ => panic!("unknown family {name}"),
    }
}

/// The family of a Gauss rule name of `gauss.tsv`.
pub(crate) fn rule_family(rule: &str) -> &'static str {
    match rule {
        "gauss_legendre" | "gauss_lobatto_legendre" | "gauss_radau_legendre" => "legendre",
        "gauss_chebyshev_t" => "chebyshev_t",
        "gauss_chebyshev_u" => "chebyshev_u",
        "gauss_hermite" => "hermite_h",
        "gauss_hermite_e" => "hermite_he",
        "gauss_laguerre" | "gauss_gen_laguerre" => "laguerre",
        "gauss_gegenbauer" => "gegenbauer",
        "gauss_jacobi" => "jacobi",
        _ => panic!("unknown rule {rule}"),
    }
}
