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
fn polar<T: Float>(x: T, y: T) -> (T, T) {
    let (a, b) = (x.to_f64(), y.to_f64());
    (T::from_f64(a.hypot(b)), T::from_f64(b.atan2(a)))
}
fn index_text((a, b): (usize, isize)) -> String {
    format!("i{a} i{b}")
}
fn fixture_rows(base: &str, kind: &str) -> ReplayResult<Vec<Vec<String>>> {
    let text = std::fs::read_to_string(format!(
        "{}{base}.tsv",
        concat!(env!("CARGO_MANIFEST_DIR"), "/../tests/fixtures/")
    ))?;
    Ok(text
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').map(str::to_owned).collect::<Vec<_>>())
        .filter(|f| f.first().is_some_and(|k| k == kind))
        .collect())
}
fn replay_assoc_legendre<T: Float>(count: &mut usize) -> ReplayResult<()> {
    use rust::assoc_legendre as al;
    type Plain<T> = fn(usize, usize, T, al::Phase) -> Result<T, Error>;
    type Slope<T> = fn(usize, usize, T, al::Phase) -> Result<(T, T), Error>;
    type Table<T> = fn(usize, T, al::Phase, &mut [T]) -> Result<(), Error>;
    let kinds: [(&str, Plain<T>, Slope<T>, Table<T>); 3] = [
        ("assoc_legendre_p", al::assoc_legendre_p, al::assoc_legendre_p_with_dtheta, al::assoc_legendre_p_all),
        ("assoc_legendre_p_orthonormal", al::assoc_legendre_p_orthonormal, al::assoc_legendre_p_orthonormal_with_dtheta, al::assoc_legendre_p_orthonormal_all),
        ("assoc_legendre_p_schmidt", al::assoc_legendre_p_schmidt, al::assoc_legendre_p_schmidt_with_dtheta, al::assoc_legendre_p_schmidt_all),
    ];
    let cs = al::Phase::CondonShortley;
    for (rows, slope) in [("val", false), ("dth", true)] {
        for f in fixture_rows("assoc_legendre", rows)? {
            let (l, m) = (f[1].parse::<usize>()?, f[2].parse::<usize>()?);
            let x = T::from_f64(if f[3] == "pi" { core::f64::consts::PI } else { common::num(&f[3]) });
            for (name, plain, with_slope, _) in kinds {
                let args = format!("i{l} i{m} {}", scalar(x));
                if slope {
                    emit::<T>(count, &format!("{name}_with_dtheta"), &args, with_slope(l, m, x, cs).map(pair))?;
                } else {
                    emit::<T>(count, name, &args, plain(l, m, x, cs).map(scalar))?;
                    if l <= 3 {
                        let omitted = plain(l, m, x, al::Phase::Omitted).map(scalar);
                        emit::<T>(count, name, format!("{args} ophase=omitted"), omitted)?;
                    }
                }
            }
            if !slope && l <= 12 && m == 0 {
                for (name, _, _, table) in kinds {
                    let mut out = vec![T::ZERO; (l + 1) * (l + 2) / 2];
                    let result = table(l, x, cs, &mut out);
                    emit::<T>(count, &format!("{name}_all"), format!("i{l} {}", scalar(x)), result.map(|()| array(&out)))?;
                }
            }
            if !slope && l <= 10 {
                let phi = T::from_f64(0.7 * x.to_f64() + 0.3);
                for sign in [1_isize, -1] {
                    let mm = sign * isize::try_from(m)?;
                    let args = format!("i{l} i{mm} {} {}", scalar(x), scalar(phi));
                    let complex = al::complex_spherical_harmonic(l, mm, x, phi, cs);
                    emit::<T>(count, "complex_spherical_harmonic", &args, complex.map(pair))?;
                    let real = al::real_spherical_harmonic(l, mm, x, phi, cs);
                    emit::<T>(count, "real_spherical_harmonic", &args, real.map(scalar))?;
                }
            }
        }
    }
    let one = T::ONE;
    emit::<T>(count, "assoc_legendre_p", format!("i2 i3 {}", scalar(one)), al::assoc_legendre_p(2, 3, one, al::Phase::CondonShortley).map(scalar))?;
    emit::<T>(count, "assoc_legendre_p", format!("i2 i1 {}", scalar(one + one)), al::assoc_legendre_p(2, 1, one + one, al::Phase::CondonShortley).map(scalar))?;
    Ok(())
}
fn replay_zernike<T: Float>(count: &mut usize) -> ReplayResult<()> {
    use rust::zernike as zk;
    let (unit, ortho) = (zk::Normalisation::Unit, zk::Normalisation::Orthonormal);
    for f in fixture_rows("zernike", "rad")? {
        let (n, m) = (f[1].parse::<usize>()?, f[2].parse::<isize>()?);
        let rho = T::from_f64(common::num(&f[3]));
        let args = format!("i{n} i{m} {}", scalar(rho));
        emit::<T>(count, "zernike_radial", &args, zk::zernike_radial(n, m, rho).map(scalar))?;
        emit::<T>(count, "zernike_radial_with_derivative", &args, zk::zernike_radial_with_derivative(n, m, rho).map(pair))?;
    }
    for f in fixture_rows("zernike", "xy")? {
        let (n, m) = (f[1].parse::<usize>()?, f[2].parse::<isize>()?);
        let (x, y) = (T::from_f64(common::num(&f[3])), T::from_f64(common::num(&f[4])));
        let (rho, theta) = polar(x, y);
        for (norm, option) in [(unit, " onorm=unit"), (ortho, "")] {
            let args = format!("i{n} i{m} {} {}{option}", scalar(x), scalar(y));
            let g = zk::zernike_with_gradient(n, m, x, y, norm);
            emit::<T>(count, "zernike_with_gradient", &args, g.map(|(a, b, c)| format!("{} {} {}", scalar(a), scalar(b), scalar(c))))?;
            let args = format!("i{n} i{m} {} {}{option}", scalar(rho), scalar(theta));
            emit::<T>(count, "zernike", &args, zk::zernike(n, m, rho, theta, norm).map(scalar))?;
        }
    }
    let points = [(0.3, 0.4), (-0.5, 0.2), (0.0, 0.0), (0.9, 0.1), (0.6, -0.7)];
    for (order, ord_name) in [(zk::IndexOrder::Osa, "osa"), (zk::IndexOrder::Noll, "noll")] {
        for (norm, norm_name) in [(unit, "unit"), (ortho, "orthonormal")] {
            let option = format!("oorder={ord_name};norm={norm_name}");
            for ncoeffs in [1_usize, 3, 6, 10, 15] {
                let coeffs: Vec<T> = (0..ncoeffs).map(|i| T::from_f64(((i * 7) % 11) as f64 / 4.0 - 1.25)).collect();
                let tail = format!("{option}");
                emit::<T>(count, "zernike_rms", format!("{} {tail}", array(&coeffs)), zk::zernike_rms(&coeffs, order, norm).map(scalar))?;
                emit::<T>(count, "zernike_rms_total", format!("{} {tail}", array(&coeffs)), zk::zernike_rms_total(&coeffs, order, norm).map(scalar))?;
                for (px, py) in points {
                    let (x, y) = (T::from_f64(px), T::from_f64(py));
                    let args = format!("{} {} {} {tail}", array(&coeffs), scalar(polar(x, y).0), scalar(polar(x, y).1));
                    emit::<T>(count, "zernike_wavefront", args, zk::zernike_wavefront(&coeffs, order, norm, polar(x, y).0, polar(x, y).1).map(scalar))?;
                    let args = format!("{} {} {} {tail}", array(&coeffs), scalar(x), scalar(y));
                    let g = zk::zernike_wavefront_with_gradient(&coeffs, order, norm, x, y);
                    emit::<T>(count, "zernike_wavefront_with_gradient", args, g.map(|(a, b, c)| format!("{} {} {}", scalar(a), scalar(b), scalar(c))))?;
                }
                let (mut xs, mut ys, mut values) = (Vec::new(), Vec::new(), Vec::new());
                for i in 0..12 {
                    for j in 0..12 {
                        let (px, py) = ((f64::from(i) - 5.5) / 6.0, (f64::from(j) - 5.5) / 6.0);
                        if px.hypot(py) <= 0.97 {
                            let (x, y) = (T::from_f64(px), T::from_f64(py));
                            values.push(zk::zernike_wavefront_with_gradient(&coeffs, order, norm, x, y)?.0);
                            xs.push(x);
                            ys.push(y);
                        }
                    }
                }
                let mut fitted = vec![T::ZERO; ncoeffs];
                let mut work = vec![T::ZERO; zk::zernike_fit_work_len(ncoeffs)];
                let result = zk::zernike_fit(order, norm, &xs, &ys, &values, &mut fitted, &mut work);
                let args = format!("{} {} {} i{ncoeffs} {tail}", array(&xs), array(&ys), array(&values));
                emit::<T>(count, "zernike_fit", args, result.map(|()| array(&fitted)))?;
            }
        }
    }
    emit::<T>(count, "zernike_rms", "a ".trim_end(), zk::zernike_rms::<T>(&[], zk::IndexOrder::Osa, ortho).map(scalar))?;
    for ncoeffs in [0_usize, 1, 6, 28] {
        emit::<T>(count, "zernike_fit_work_len", format!("i{ncoeffs}"), Ok(format!("i{}", zk::zernike_fit_work_len(ncoeffs))))?;
    }
    for j in 0..40_usize {
        emit::<T>(count, "zernike_osa_to_nm", format!("i{j}"), zk::osa_to_nm(j).map(|(n, m)| index_text((n, m))))?;
        emit::<T>(count, "zernike_noll_to_nm", format!("i{}", j + 1), zk::noll_to_nm(j + 1).map(index_text))?;
    }
    emit::<T>(count, "zernike_noll_to_nm", "i0", zk::noll_to_nm(0).map(index_text))?;
    for n in 0..8_usize {
        for m in -9..=9_isize {
            emit::<T>(count, "zernike_nm_to_osa", format!("i{n} i{m}"), zk::nm_to_osa(n, m).map(|j| format!("i{j}")))?;
            emit::<T>(count, "zernike_nm_to_noll", format!("i{n} i{m}"), zk::nm_to_noll(n, m).map(|j| format!("i{j}")))?;
        }
    }
    emit::<T>(count, "zernike_radial", format!("i2 i0 {}", scalar(T::from_f64(1.5))), zk::zernike_radial(2, 0, T::from_f64(1.5)).map(scalar))?;
    emit::<T>(count, "zernike_radial", "i1 i0 x0000000000000000", zk::zernike_radial(1, 0, T::ZERO).map(scalar))?;
    Ok(())
}
fn replay<T: Float>(count: &mut usize) -> ReplayResult<()> {
    replay_assoc_legendre::<T>(count)?;
    replay_zernike::<T>(count)?;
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
