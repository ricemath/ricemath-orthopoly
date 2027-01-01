//! Shared read-only inventory used by the pin test and explicit snapshot command.
use ricemath_orthopoly::{Error, Family, Float};
use std::{collections::BTreeMap, fs, path::Path};

type Fallible<T> = Result<T, Box<dyn core::error::Error>>;
pub(crate) type Rows = BTreeMap<String, String>;

fn compact(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

fn uncomment(text: &str) -> String {
    // Source declarations contain no comment delimiters in string literals.
    let mut out = String::new();
    let mut block = false;
    for line in text.lines() {
        let mut tail = line;
        loop {
            if block {
                let Some((_, rest)) = tail.split_once("*/") else {
                    break;
                };
                tail = rest;
                block = false;
            } else {
                let end = tail.find("//").unwrap_or(tail.len());
                tail = &tail[..end];
                if let Some((before, rest)) = tail.split_once("/*") {
                    out.push_str(before);
                    tail = rest;
                    block = true;
                } else {
                    out.push_str(tail);
                    break;
                }
            }
        }
        out.push('\n');
    }
    out
}

pub(crate) fn signatures(root: &Path) -> Fallible<Rows> {
    let lib = uncomment(&fs::read_to_string(root.join("src/lib.rs"))?);
    let mut modules = Vec::new();
    let mut source_path = None;
    for line in lib.lines().map(str::trim) {
        if let Some(path) = line
            .strip_prefix("#[path = \"")
            .and_then(|s| s.strip_suffix("\"]"))
        {
            source_path = Some(path.to_owned());
        } else if let Some(module) = line
            .strip_prefix("pub mod ")
            .and_then(|s| s.strip_suffix(';'))
        {
            let path = source_path.take().unwrap_or_else(|| format!("{module}.rs"));
            modules.push((module.to_owned(), path));
        } else if line.starts_with("mod ") {
            source_path = None;
        }
    }
    modules.push(("family".into(), "family.rs".into()));
    let mut rows = Rows::new();
    for declaration in lib.split("pub use ").skip(1) {
        let statement = declaration.split(';').next().ok_or("export statement")?;
        let (module, names) = statement.split_once("::").ok_or("export module")?;
        for name in names
            .trim()
            .trim_matches(['{', '}'])
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            rows.insert(format!("export|{name}"), format!("{module}::{name}"));
        }
    }
    for (module, path) in modules {
        let source = uncomment(&fs::read_to_string(root.join("src").join(path))?);
        for declaration in source.split("pub fn ").skip(1) {
            let (signature, _) = declaration.split_once('{').ok_or("missing function body")?;
            let name = signature.split(['<', '(']).next().ok_or("missing name")?;
            rows.insert(
                format!("rust|{module}::{name}"),
                compact(&format!("pub fn {signature}")),
            );
        }
    }
    let float = fs::read_to_string(root.join("src/float.rs"))?;
    let trait_body = float.split_once("pub trait Float:").ok_or("Float trait")?.1;
    let trait_body = trait_body.split_once("\n}").ok_or("Float end")?.0;
    let trait_body = uncomment(trait_body);
    for declaration in trait_body.split("fn ").skip(1) {
        let signature = declaration.split(';').next().ok_or("trait method")?;
        let name = signature.split('(').next().ok_or("trait method name")?;
        rows.insert(
            format!("rust|Float::{name}"),
            compact(&format!("fn {signature};")),
        );
    }
    let header = uncomment(&fs::read_to_string(
        root.join("capi/include/ricemath_orthopoly.h"),
    )?);
    for declaration in header
        .lines()
        .filter(|line| line.contains("rm_orthopoly_") && line.contains('('))
    {
        let start = declaration.find("rm_orthopoly_").ok_or("C name")?;
        let name = declaration[start..].split('(').next().ok_or("C function")?;
        rows.insert(format!("c|{name}"), compact(declaration));
    }
    Ok(rows)
}

fn record<T: Float>(rows: &mut Rows, name: &str, point: usize, values: &[T]) {
    let bits = values
        .iter()
        .map(|value| {
            if T::MANTISSA_DIGITS == 24 {
                format!("{:08x}", <f32 as Float>::from_f64(value.to_f64()).to_bits())
            } else {
                format!("{:016x}", value.to_f64().to_bits())
            }
        })
        .collect::<Vec<_>>()
        .join(",");
    rows.insert(
        format!("bits|{name}/{}{point}", core::any::type_name::<T>()),
        bits,
    );
}

fn scalar_results<T: Float>(rows: &mut Rows) -> Result<(), Error> {
    use ricemath_orthopoly as o;
    for (point, (n, x, a, b)) in [
        (2, -0.375, 0.25, -0.25),
        (5, 0.25, 0.75, 0.125),
        (9, 0.625, 1.25, 0.5),
    ]
    .into_iter()
    .enumerate()
    {
        let (x, a, b) = (T::from_f64(x), T::from_f64(a), T::from_f64(b));
        macro_rules! pin {
            ($name:ident, $pair:ident $(, $arg:expr)*) => {{
                record(rows, stringify!($name), point, &[o::$name(n, $($arg,)* x)?]);
                let (p, d) = o::$pair(n, $($arg,)* x)?;
                record(rows, stringify!($pair), point, &[p, d]);
            }};
        }
        pin!(legendre_p, legendre_p_with_derivative);
        pin!(chebyshev_t, chebyshev_t_with_derivative);
        pin!(chebyshev_u, chebyshev_u_with_derivative);
        pin!(hermite_h, hermite_h_with_derivative);
        pin!(hermite_he, hermite_he_with_derivative);
        pin!(laguerre_l, laguerre_l_with_derivative);
        pin!(gen_laguerre_l, gen_laguerre_l_with_derivative, a);
        pin!(gegenbauer_c, gegenbauer_c_with_derivative, a);
        pin!(jacobi_p, jacobi_p_with_derivative, a, b);
        for (tag, family) in [
            ("legendre", Family::Legendre),
            ("chebyshev_t", Family::ChebyshevT),
            ("chebyshev_u", Family::ChebyshevU),
            ("hermite_h", Family::HermiteH),
            ("hermite_he", Family::HermiteHe),
            ("laguerre", Family::Laguerre { alpha: a }),
            ("gegenbauer", Family::Gegenbauer { lambda: a }),
            ("jacobi", Family::Jacobi { alpha: a, beta: b }),
        ] {
            // Three indices include every discrete formula regime (0, 1, general).
            for k in [0, 1, n] {
                let (al, be) = o::recurrence_coefficients(family, k)?;
                record(
                    rows,
                    &format!("recurrence_coefficients/{tag}/k{k}"),
                    point,
                    &[al, be],
                );
            }
            let (lo, hi) = family.support();
            record(rows, &format!("Family::support/{tag}"), point, &[lo, hi]);
        }
        for (name, value) in [
            ("abs", x.abs()),
            ("copysign", a.copysign(x)),
            ("min", x.min(a)),
            ("max", x.max(a)),
            ("sqrt", a.sqrt()),
            ("hypot", a.hypot(x)),
            ("ln", a.ln()),
            ("exp", x.exp()),
            ("powf", a.powf(b)),
            ("sin", x.sin()),
            ("cos", x.cos()),
            ("ln_gamma", a.ln_gamma()),
            ("from_f64", x),
            ("from_usize", T::from_usize(n)),
        ] {
            record(rows, &format!("Float::{name}"), point, &[value]);
        }
        record(
            rows,
            &format!("Float::to_f64/from_{}", core::any::type_name::<T>()),
            point,
            &[x.to_f64()],
        );
    }
    Ok(())
}

pub(crate) fn snapshot(root: &Path) -> Fallible<Rows> {
    let mut rows = signatures(root)?;
    scalar_results::<f64>(&mut rows)?;
    scalar_results::<f32>(&mut rows)?;
    Ok(rows)
}

pub(crate) fn differences(pinned: &Rows, actual: &Rows) -> Vec<String> {
    pinned
        .iter()
        .filter(|(key, value)| actual.get(*key) != Some(*value))
        .map(|(key, _)| key.clone())
        .collect()
}
