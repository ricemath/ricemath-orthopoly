//! Print fixture inputs and direct Rust core results as exact-bit replay calls.
#[path = "../../tests/common/mod.rs"]
mod common;
use core::fmt::Write as _;
use ricemath_orthopoly::{self as rust, Error, Float};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Write as _;
type ReplayResult<T> = Result<T, Box<dyn core::error::Error>>;
type Rules<T> = BTreeMap<Vec<String>, (Vec<T>, Vec<T>)>;

struct Fixture {
    columns: Vec<String>,
    rows: Vec<Vec<String>>,
}
impl Fixture {
    fn read<T: Float>(base: &str) -> ReplayResult<Self> {
        let ending = if T::MANTISSA_DIGITS == 53 { "" } else { "_f32" };
        let text = std::fs::read_to_string(format!(
            "{}{base}{ending}.tsv",
            concat!(env!("CARGO_MANIFEST_DIR"), "/../tests/fixtures/")
        ))?;
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let fields = |line: &str| line.split('\t').map(str::to_owned).collect::<Vec<_>>();
        let columns = fields(lines.next().ok_or("missing fixture columns")?);
        let rows: Vec<_> = lines.map(fields).collect();
        assert!(rows.iter().all(|row| row.len() == columns.len()));
        Ok(Self { columns, rows })
    }
    fn field<'a>(&self, row: &'a [String], name: &str) -> ReplayResult<&'a str> {
        let index = self
            .columns
            .iter()
            .position(|c| c == name)
            .ok_or_else(|| format!("missing column {name}"))?;
        Ok(row.get(index).ok_or("missing row field")?.as_str())
    }
    fn key(&self, row: &[String], names: &[&str]) -> ReplayResult<Vec<String>> {
        names
            .iter()
            .map(|name| self.field(row, name).map(str::to_owned))
            .collect()
    }
}
fn bits<T: Float>(v: T) -> String {
    if v.is_nan() {
        "nan".to_owned()
    } else if T::MANTISSA_DIGITS == 53 {
        format!("{:016x}", v.to_f64().to_bits())
    } else {
        format!("{:08x}", <f32 as Float>::from_f64(v.to_f64()).to_bits())
    }
}
fn scalar<T: Float>(v: T) -> String {
    format!("x{}", bits(v))
}
fn array<T: Float>(v: &[T]) -> String {
    format!(
        "a{}",
        v.iter().map(|&v| bits(v)).collect::<Vec<_>>().join(",")
    )
}
fn pair<T: Float>((a, b): (T, T)) -> String {
    format!("{} {}", scalar(a), scalar(b))
}
fn arrays<T: Float>(a: &[T], b: &[T]) -> String {
    format!("{} {}", array(a), array(b))
}
fn emit<T: Float>(
    count: &mut usize,
    routine: &str,
    args: impl core::fmt::Display,
    result: Result<String, Error>,
) -> ReplayResult<()> {
    let (status, output) = match result {
        Ok(s) => (0, s),
        Err(e) => (
            match e {
                Error::InvalidInput { .. } => 1,
                Error::OrderTooLarge { .. } => 2,
                Error::LengthMismatch { .. } => 3,
                Error::EmptySlice { .. } => 4,
                Error::NoConvergence { .. } => 5,
                _ => return Err(format!("unmapped error: {e:?}").into()),
            },
            "-".to_owned(),
        ),
    };
    let precision = core::any::type_name::<T>();
    writeln!(
        std::io::stdout().lock(),
        "CALL\t{precision}\t{routine}\t{args}\t{status}\t{output}"
    )?;
    *count += 1;
    Ok(())
}
macro_rules! evaluate {
    ($t:ty, $count:ident, $n:ident, $x:ident; $p:ident, $der:ident, $all:ident $(, $param:expr)*) => {{
        let tail = vec![$(scalar($param),)* scalar($x)].join(" ");
        emit::<$t>($count, stringify!($p), format!("i{} {}", $n, tail), rust::$p($n, $($param,)* $x).map(scalar))?;
        if $n <= 1048576 {
            emit::<$t>($count, stringify!($der), format!("i{} {}", $n, tail), rust::$der($n, $($param,)* $x).map(pair))?;
        }
        if $n <= 100 {
            let mut out = vec![<$t>::ZERO; $n + 1];
            let result = rust::$all($($param,)* $x, &mut out);
            emit::<$t>($count, stringify!($all), format!("{} i{}", tail, $n + 1), result.map(|()| array(&out)))?;
        }
    }};
}
macro_rules! evaluations {
    ($name:expr, $t:ty, $count:ident, $n:ident, $x:ident; $($p:ident, $der:ident, $all:ident $(, $param:expr)*;)*) => {
        match $name {
            $(stringify!($p) => evaluate!($t, $count, $n, $x; $p, $der, $all $(, $param)*),)*
            name => return Err(format!("unknown evaluation {name}").into()),
        }
    };
}
fn replay_eval<T: Float>(count: &mut usize) -> ReplayResult<()> {
    let table = Fixture::read::<T>("eval")?;
    for row in &table.rows {
        let n = table.field(row, "n")?.parse::<usize>()?;
        let a = T::from_f64(common::opt(table.field(row, "a")?).unwrap_or(0.0));
        let b = T::from_f64(common::opt(table.field(row, "b")?).unwrap_or(0.0));
        let x = T::from_f64(common::num(table.field(row, "x")?));
        evaluations!(table.field(row, "function")?, T, count, n, x;
            legendre_p, legendre_p_with_derivative, legendre_p_all;
            chebyshev_t, chebyshev_t_with_derivative, chebyshev_t_all;
            chebyshev_u, chebyshev_u_with_derivative, chebyshev_u_all;
            hermite_h, hermite_h_with_derivative, hermite_h_all;
            hermite_he, hermite_he_with_derivative, hermite_he_all;
            laguerre_l, laguerre_l_with_derivative, laguerre_l_all;
            gen_laguerre_l, gen_laguerre_l_with_derivative, gen_laguerre_l_all, a;
            gegenbauer_c, gegenbauer_c_with_derivative, gegenbauer_c_all, a;
            jacobi_p, jacobi_p_with_derivative, jacobi_p_all, a, b;
        );
    }
    Ok(())
}
fn replay_recurrence<T: Float>(count: &mut usize) -> ReplayResult<()> {
    let table = Fixture::read::<T>("recurrence")?;
    let mut seen = BTreeSet::new();
    for row in &table.rows {
        let name = table.field(row, "family")?;
        let a = common::opt(table.field(row, "a")?).unwrap_or(0.0);
        let b = common::opt(table.field(row, "b")?).unwrap_or(0.0);
        let family = common::family::<T>(name, a, b);
        let mut f = format!("F{name}");
        if matches!(name, "laguerre" | "gegenbauer" | "jacobi") {
            write!(f, ":{}", bits(T::from_f64(a)))?;
        }
        if name == "jacobi" {
            write!(f, ":{}", bits(T::from_f64(b)))?;
        }
        let k = table.field(row, "k")?.parse::<usize>()?;
        emit::<T>(
            count,
            "recurrence_coefficients",
            format!("{f} i{k}"),
            rust::recurrence_coefficients(family, k).map(pair),
        )?;
        if seen.insert(table.key(row, &["family", "a", "b"])?) {
            let (mut alpha, mut beta) = (vec![T::ZERO; 65], vec![T::ZERO; 65]);
            let result = rust::recurrence_table(family, &mut alpha, &mut beta);
            emit::<T>(
                count,
                "recurrence_table",
                format!("{f} i65"),
                result.map(|()| arrays(&alpha, &beta)),
            )?;
            emit::<T>(
                count,
                "family_check",
                f.clone(),
                family.check().map(|()| String::new()),
            )?;
            emit::<T>(
                count,
                "family_support",
                f.clone(),
                Ok(pair(family.support())),
            )?;
            emit::<T>(
                count,
                "family_is_symmetric",
                f,
                Ok(format!("i{}", u8::from(family.is_symmetric()))),
            )?;
        }
    }
    Ok(())
}
fn replay_series<T: Float>(count: &mut usize) -> ReplayResult<()> {
    let table = Fixture::read::<T>("series")?;
    for row in &table.rows {
        let x = T::from_f64(common::num(table.field(row, "x")?));
        let coeffs: Vec<_> = table
            .field(row, "coeffs")?
            .split(',')
            .map(|s| T::from_f64(common::num(s)))
            .collect();
        let name = table.field(row, "function")?;
        let result = match name {
            "chebyshev_series" => rust::chebyshev_series(&coeffs, x),
            "legendre_series" => rust::legendre_series(&coeffs, x),
            _ => return Err(format!("unknown series {name}").into()),
        };
        emit::<T>(
            count,
            name,
            format!("{} {}", array(&coeffs), scalar(x)),
            result.map(scalar),
        )?;
    }
    Ok(())
}
fn replay_gauss<T: Float>(count: &mut usize) -> ReplayResult<Rules<T>> {
    let table = Fixture::read::<T>("gauss")?;
    let mut rules = BTreeMap::new();
    for row in &table.rows {
        let entry = rules
            .entry(table.key(row, &["rule", "a", "b", "n"])?)
            .or_insert_with(|| (Vec::new(), Vec::new()));
        entry
            .0
            .push(T::from_f64(common::num(table.field(row, "x")?)));
        entry
            .1
            .push(T::from_f64(common::num(table.field(row, "w")?)));
    }
    for (key, (nodes, weights)) in &rules {
        let rule = key.first().ok_or("missing rule key field")?.as_str();
        let a =
            T::from_f64(common::opt(key.get(1).ok_or("missing rule key field")?).unwrap_or(0.0));
        let b =
            T::from_f64(common::opt(key.get(2).ok_or("missing rule key field")?).unwrap_or(0.0));
        let n = key
            .get(3)
            .ok_or("missing rule key field")?
            .parse::<usize>()?;
        assert_eq!((nodes.len(), weights.len()), (n, n));
        let (mut x, mut w, mut work) = (vec![T::ZERO; n], vec![T::ZERO; n], vec![T::ZERO; n]);
        let mut args = Vec::new();
        if matches!(
            rule,
            "gauss_gen_laguerre" | "gauss_gegenbauer" | "gauss_jacobi"
        ) {
            args.push(scalar(a));
        }
        if rule == "gauss_jacobi" {
            args.push(scalar(b));
        }
        args.push(format!("i{n}"));
        let result = match rule {
            "gauss_legendre" => rust::gauss_legendre(&mut x, &mut w),
            "gauss_chebyshev_t" => rust::gauss_chebyshev_t(&mut x, &mut w),
            "gauss_chebyshev_u" => rust::gauss_chebyshev_u(&mut x, &mut w),
            "gauss_lobatto_legendre" => rust::gauss_lobatto_legendre(&mut x, &mut w),
            "gauss_radau_legendre" => rust::gauss_radau_legendre(&mut x, &mut w),
            "gauss_hermite" => rust::gauss_hermite(&mut x, &mut w, &mut work),
            "gauss_hermite_e" => rust::gauss_hermite_e(&mut x, &mut w, &mut work),
            "gauss_laguerre" => rust::gauss_laguerre(&mut x, &mut w, &mut work),
            "gauss_gen_laguerre" => rust::gauss_gen_laguerre(a, &mut x, &mut w, &mut work),
            "gauss_gegenbauer" => rust::gauss_gegenbauer(a, &mut x, &mut w, &mut work),
            "gauss_jacobi" => rust::gauss_jacobi(a, b, &mut x, &mut w, &mut work),
            _ => return Err(format!("unknown rule {rule}").into()),
        };
        emit::<T>(count, rule, args.join(" "), result.map(|()| arrays(&x, &w)))?;
        if !matches!(rule, "gauss_lobatto_legendre" | "gauss_radau_legendre") {
            let (mut alpha, mut beta) = (vec![T::ZERO; n], vec![T::ZERO; n]);
            rust::recurrence_table(
                common::family(common::rule_family(rule), a.to_f64(), b.to_f64()),
                &mut alpha,
                &mut beta,
            )?;
            x.fill(T::ZERO);
            w.fill(T::ZERO);
            work.fill(T::ZERO);
            let result = rust::gauss_from_recurrence(&alpha, &beta, &mut x, &mut w, &mut work);
            emit::<T>(
                count,
                "gauss_from_recurrence",
                arrays(&alpha, &beta),
                result.map(|()| arrays(&x, &w)),
            )?;
        }
    }
    Ok(rules)
}
fn replay_discrete<T: Float>(count: &mut usize, rules: &Rules<T>) -> ReplayResult<()> {
    let table = Fixture::read::<T>("discrete")?;
    let mut seen = BTreeSet::new();
    for row in &table.rows {
        if !seen.insert(table.key(row, &["method", "rule", "a", "b", "n"])?) {
            continue;
        }
        let key = table.key(row, &["rule", "a", "b", "n"])?;
        let (nodes, weights) = rules.get(&key).ok_or("missing discrete rule")?;
        let n = key
            .get(3)
            .ok_or("missing rule key field")?
            .parse::<usize>()?;
        let (mut alpha, mut beta, mut work) =
            (vec![T::ZERO; n], vec![T::ZERO; n], vec![T::ZERO; 2 * n]);
        let method = table.field(row, "method")?;
        let result = match method {
            "stieltjes" => rust::stieltjes(nodes, weights, &mut alpha, &mut beta, &mut work),
            "lanczos" => rust::lanczos(nodes, weights, &mut alpha, &mut beta, &mut work),
            _ => return Err(format!("unknown method {method}").into()),
        };
        emit::<T>(
            count,
            method,
            format!("{} i{n}", arrays(nodes, weights)),
            result.map(|()| arrays(&alpha, &beta)),
        )?;
    }
    Ok(())
}
fn replay<T: Float>(count: &mut usize) -> ReplayResult<()> {
    replay_eval::<T>(count)?;
    replay_recurrence::<T>(count)?;
    replay_series::<T>(count)?;
    let rules = replay_gauss::<T>(count)?;
    replay_discrete(count, &rules)
}
fn main() -> ReplayResult<()> {
    let mut count = 0;
    replay::<f64>(&mut count)?;
    replay::<f32>(&mut count)?;
    writeln!(std::io::stdout().lock(), "END\t{count}")?;
    Ok(())
}
