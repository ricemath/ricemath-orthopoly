//! Run README, worked page, and guide examples and check documentation contracts.

use std::collections::BTreeSet;

#[test]
fn readme_sections_and_root_function_index() {
    // Given the root exports, when the README is read, then every function has one row.
    let readme = include_str!("../README.md");
    let expected = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Uncertain numbers",
        "## Numbers with an uncertainty",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    let headings: Vec<_> = readme
        .lines()
        .filter(|line| line.starts_with("## "))
        .collect();
    assert_eq!(headings, expected);
    let exports = root_functions();
    assert!(!exports.is_empty());
    assert_eq!(check_function_index(readme, &exports), Ok(()));
    assert_eq!(check_variant_list(readme), Ok(()));
    assert!(readme.contains("dimensionless"));
}

/// Root exports of `src/lib.rs` that are functions.
fn root_functions() -> BTreeSet<&'static str> {
    let mut exports = BTreeSet::new();
    for item in include_str!("../src/lib.rs").split("pub use ").skip(1) {
        let statement = item.split(';').next().unwrap_or_default();
        let (_, names) = statement.split_once("::").unwrap_or_default();
        for name in names.trim_matches(['{', '}']).split(',').map(str::trim) {
            // The uncertain forms have their own README section, not an index row.
            let uncertain = (name.ends_with("_u")
                && !matches!(name, "chebyshev_u" | "gauss_chebyshev_u"))
                || name.ends_with("_propagate");
            if name.starts_with(char::is_lowercase) && !uncertain {
                assert!(exports.insert(name));
            }
        }
    }
    exports
}

/// Each index item is `- [`name`](#anchor): returns R; inputs I. Note.` and the items
/// name each root function and each `Family` method once.
fn check_function_index(readme: &str, exports: &BTreeSet<&str>) -> Result<(), String> {
    let mut expected = exports.clone();
    expected.extend(["Family::check", "Family::support", "Family::is_symmetric"]);
    let mut indexed = BTreeSet::new();
    for line in readme.lines().filter(|line| line.starts_with("- [`")) {
        let name = line.split('`').nth(1).unwrap_or_default();
        let anchor = name.replace("::", "").to_lowercase();
        let parts = line
            .strip_prefix(&format!("- [`{name}`](#{anchor}): returns "))
            .and_then(|rest| rest.split_once("; inputs "))
            .and_then(|(returns, rest)| Some((returns, rest.split_once(". ")?)));
        let Some((returns, (inputs, note))) = parts else {
            return Err(format!("list form: {name}"));
        };
        if returns.is_empty() || inputs.is_empty() || note.len() < 2 || !note.ends_with('.') {
            return Err(format!("empty or cut part: {name}"));
        }
        if !indexed.insert(name) {
            return Err(format!("duplicate function: {name}"));
        }
    }
    if indexed == expected {
        Ok(())
    } else {
        Err(format!("index differs: {indexed:?}"))
    }
}

/// The `Family` list has one item for the variants with no field and one for each other
/// variant of `src/family.rs`; each item gives the field, type, meaning and limits.
fn check_variant_list(readme: &str) -> Result<(), String> {
    let source = include_str!("../src/family.rs");
    let body = source.split_once("pub enum Family<T> {").map(|p| p.1);
    let body = body.and_then(|rest| rest.split_once("\n}")).map(|p| p.0);
    let (mut unit, mut shaped) = (Vec::new(), Vec::<(&str, Vec<&str>)>::new());
    for line in body.ok_or("no Family enum")?.lines() {
        let code = line.trim();
        if let Some(name) = code.strip_suffix(" {") {
            shaped.push((name, Vec::new()));
        } else if let Some(field) = code.strip_suffix(": T,") {
            shaped.last_mut().ok_or("field first")?.1.push(field);
        } else if code.starts_with(char::is_uppercase) {
            unit.push(format!("`{}`", code.trim_end_matches(',')));
        }
    }
    let mut expected = vec![(unit.join(", "), "none".to_owned(), "none")];
    for (name, fields) in shaped {
        let head = format!("`{name} {{ {} }}`", fields.join(", "));
        expected.push((head, format!("`{}`", fields.join("`, `")), "`T`"));
    }
    let section = readme.split_once("`Family<T>` is a non-exhaustive enum.");
    let items: Vec<_> = section
        .ok_or("no Family section")?
        .1
        .lines()
        .skip(1)
        .skip_while(|line| !line.starts_with("- "))
        .take_while(|line| line.starts_with("- "))
        .collect();
    if items.len() != expected.len() {
        return Err(format!("variant items: {}", items.len()));
    }
    for (item, (head, field, kind)) in items.iter().zip(expected) {
        let start = format!("- {head}: field {field}; type {kind}; ");
        let parts = item.strip_prefix(&start).and_then(|rest| {
            let (meaning, limits) = rest.split_once("; limits ")?;
            Some((meaning, limits.strip_suffix('.')?))
        });
        if parts.is_none_or(|(meaning, limits)| meaning.is_empty() || limits.is_empty()) {
            return Err(format!("variant item: {head}"));
        }
    }
    Ok(())
}

#[test]
fn readme_list_checks_reject_a_removed_or_changed_item() {
    // Given a README with one list item removed or changed, when checked, then it fails.
    let readme = include_str!("../README.md");
    let exports = root_functions();
    let check =
        |text: &str| check_function_index(text, &exports).and_then(|()| check_variant_list(text));
    assert_eq!(check(readme), Ok(()));
    let items: Vec<_> = readme
        .lines()
        .filter(|line| line.starts_with("- [`") || line.contains(": field "))
        .collect();
    assert_eq!(items.len(), exports.len() + 3 + 4);
    for item in items {
        let mut mutants = vec![String::new(), item.trim_end_matches('.').to_owned()];
        for label in ["returns ", "inputs ", "field ", "type ", "limits "] {
            if item.contains(label) {
                mutants.push(item.replacen(label, "", 1));
            }
        }
        for mutant in mutants {
            let changed = readme.replacen(&format!("{item}\n"), &format!("{mutant}\n"), 1);
            assert_ne!(changed, readme);
            assert!(check(&changed).is_err(), "accepted: {mutant:?} for {item}");
        }
    }
}

/// Tested copies of the README examples. Each copy has the lines of its README block.
/// `println!` writes to a buffer, and the test compares it with the printed result in the README.
mod readme_examples {
    use core::cell::RefCell;

    thread_local! {
        static PRINTED: RefCell<String> = const { RefCell::new(String::new()) };
    }

    pub(crate) fn push_line(line: &str) {
        PRINTED.with(|printed| {
            let mut printed = printed.borrow_mut();
            printed.push_str(line);
            printed.push('\n');
        });
    }

    macro_rules! println {
        ($($arg:tt)*) => {
            crate::readme_examples::push_line(&format!($($arg)*))
        };
    }

    pub(crate) fn take_printed() -> String {
        PRINTED.with(|printed| core::mem::take(&mut *printed.borrow_mut()))
    }

    mod m0 {
        use ricemath_orthopoly::{gauss_legendre, legendre_p_with_derivative};

        pub(crate) fn example_0() -> Result<(), ricemath_orthopoly::Error> {
            let (value, slope) = legendre_p_with_derivative(2, 1.0_f64)?;
            println!("P2(1) = {value}, slope = {slope}");
            let mut nodes = [0.0_f64; 4];
            let mut weights = [0.0_f64; 4];
            gauss_legendre(&mut nodes, &mut weights)?;
            let integral: f64 = nodes.iter().zip(weights).map(|(x, w)| w * x * x).sum();
            println!("integral of x^2 on [-1, 1] = {integral:.6}");
            Ok(())
        }
    }

    mod m1 {
        use ricemath_orthopoly::legendre_p;

        pub(crate) fn example_1() {
            match legendre_p(2, f64::NAN) {
                Ok(value) => println!("value = {value}"),
                Err(error) => println!("error: {error}"),
            }
        }
    }

    fn example_2() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::legendre_p;
        let value = legendre_p(3, 0.5_f64)?;
        println!("{value:.6}");
        Ok(())
    }

    fn example_3() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::legendre_p_with_derivative;
        let (value, slope) = legendre_p_with_derivative(3, 0.5_f64)?;
        println!("{value:.6} {slope:.6}");
        Ok(())
    }

    fn example_4() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::legendre_p_all;
        let mut out = [0.0_f64; 4];
        legendre_p_all(0.5_f64, &mut out)?;
        println!("{out:.6?}");
        Ok(())
    }

    fn example_5() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::chebyshev_t;
        let value = chebyshev_t(3, 0.5_f64)?;
        println!("{value:.6}");
        Ok(())
    }

    fn example_6() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::chebyshev_t_with_derivative;
        let (value, slope) = chebyshev_t_with_derivative(3, 0.5_f64)?;
        println!("{value:.6} {slope:.6}");
        Ok(())
    }

    fn example_7() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::chebyshev_t_all;
        let mut out = [0.0_f64; 4];
        chebyshev_t_all(0.5_f64, &mut out)?;
        println!("{out:.6?}");
        Ok(())
    }

    fn example_8() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::chebyshev_u;
        let value = chebyshev_u(3, 0.5_f64)?;
        println!("{value:.6}");
        Ok(())
    }

    fn example_9() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::chebyshev_u_with_derivative;
        let (value, slope) = chebyshev_u_with_derivative(3, 0.5_f64)?;
        println!("{value:.6} {slope:.6}");
        Ok(())
    }

    fn example_10() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::chebyshev_u_all;
        let mut out = [0.0_f64; 4];
        chebyshev_u_all(0.5_f64, &mut out)?;
        println!("{out:.6?}");
        Ok(())
    }

    fn example_11() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::hermite_h;
        let value = hermite_h(3, 1.5_f64)?;
        println!("{value:.6}");
        Ok(())
    }

    fn example_12() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::hermite_h_with_derivative;
        let (value, slope) = hermite_h_with_derivative(3, 1.5_f64)?;
        println!("{value:.6} {slope:.6}");
        Ok(())
    }

    fn example_13() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::hermite_h_all;
        let mut out = [0.0_f64; 4];
        hermite_h_all(1.5_f64, &mut out)?;
        println!("{out:.6?}");
        Ok(())
    }

    fn example_14() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::hermite_he;
        let value = hermite_he(3, 1.5_f64)?;
        println!("{value:.6}");
        Ok(())
    }

    fn example_15() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::hermite_he_with_derivative;
        let (value, slope) = hermite_he_with_derivative(3, 1.5_f64)?;
        println!("{value:.6} {slope:.6}");
        Ok(())
    }

    fn example_16() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::hermite_he_all;
        let mut out = [0.0_f64; 4];
        hermite_he_all(1.5_f64, &mut out)?;
        println!("{out:.6?}");
        Ok(())
    }

    fn example_17() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::laguerre_l;
        let value = laguerre_l(3, 1.5_f64)?;
        println!("{value:.6}");
        Ok(())
    }

    fn example_18() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::laguerre_l_with_derivative;
        let (value, slope) = laguerre_l_with_derivative(3, 1.5_f64)?;
        println!("{value:.6} {slope:.6}");
        Ok(())
    }

    fn example_19() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::laguerre_l_all;
        let mut out = [0.0_f64; 4];
        laguerre_l_all(1.5_f64, &mut out)?;
        println!("{out:.6?}");
        Ok(())
    }

    fn example_20() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::gen_laguerre_l;
        let value = gen_laguerre_l(3, 0.5_f64, 1.5_f64)?;
        println!("{value:.6}");
        Ok(())
    }

    fn example_21() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::gen_laguerre_l_with_derivative;
        let (value, slope) = gen_laguerre_l_with_derivative(3, 0.5_f64, 1.5_f64)?;
        println!("{value:.6} {slope:.6}");
        Ok(())
    }

    fn example_22() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::gen_laguerre_l_all;
        let mut out = [0.0_f64; 4];
        gen_laguerre_l_all(0.5_f64, 1.5_f64, &mut out)?;
        println!("{out:.6?}");
        Ok(())
    }

    fn example_23() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::gegenbauer_c;
        let value = gegenbauer_c(3, 1.5_f64, 0.5_f64)?;
        println!("{value:.6}");
        Ok(())
    }

    fn example_24() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::gegenbauer_c_with_derivative;
        let (value, slope) = gegenbauer_c_with_derivative(3, 1.5_f64, 0.5_f64)?;
        println!("{value:.6} {slope:.6}");
        Ok(())
    }

    fn example_25() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::gegenbauer_c_all;
        let mut out = [0.0_f64; 4];
        gegenbauer_c_all(1.5_f64, 0.5_f64, &mut out)?;
        println!("{out:.6?}");
        Ok(())
    }

    fn example_26() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::jacobi_p;
        let value = jacobi_p(3, 0.5_f64, 1.0_f64, 0.5_f64)?;
        println!("{value:.6}");
        Ok(())
    }

    fn example_27() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::jacobi_p_with_derivative;
        let (value, slope) = jacobi_p_with_derivative(3, 0.5_f64, 1.0_f64, 0.5_f64)?;
        println!("{value:.6} {slope:.6}");
        Ok(())
    }

    fn example_28() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::jacobi_p_all;
        let mut out = [0.0_f64; 4];
        jacobi_p_all(0.5_f64, 1.0_f64, 0.5_f64, &mut out)?;
        println!("{out:.6?}");
        Ok(())
    }

    fn example_29() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::{Family, recurrence_coefficients};
        let (alpha, beta) = recurrence_coefficients(Family::<f64>::Legendre, 3)?;
        println!("{alpha:.6} {beta:.6}");
        Ok(())
    }

    fn example_30() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::{Family, recurrence_table};
        let mut alpha = [0.0_f64; 4];
        let mut beta = [0.0_f64; 4];
        recurrence_table(Family::<f64>::Legendre, &mut alpha, &mut beta)?;
        println!("{alpha:.6?}");
        println!("{beta:.6?}");
        Ok(())
    }

    fn example_31() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::gauss_legendre;
        let mut nodes = [0.0_f64; 3];
        let mut weights = [0.0_f64; 3];
        gauss_legendre(&mut nodes, &mut weights)?;
        println!("{nodes:.6?}");
        println!("{weights:.6?}");
        Ok(())
    }

    fn example_32() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::gauss_chebyshev_t;
        let mut nodes = [0.0_f64; 3];
        let mut weights = [0.0_f64; 3];
        gauss_chebyshev_t(&mut nodes, &mut weights)?;
        println!("{nodes:.6?}");
        println!("{weights:.6?}");
        Ok(())
    }

    fn example_33() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::gauss_chebyshev_u;
        let mut nodes = [0.0_f64; 3];
        let mut weights = [0.0_f64; 3];
        gauss_chebyshev_u(&mut nodes, &mut weights)?;
        println!("{nodes:.6?}");
        println!("{weights:.6?}");
        Ok(())
    }

    fn example_34() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::gauss_lobatto_legendre;
        let mut nodes = [0.0_f64; 4];
        let mut weights = [0.0_f64; 4];
        gauss_lobatto_legendre(&mut nodes, &mut weights)?;
        println!("{nodes:.6?}");
        println!("{weights:.6?}");
        Ok(())
    }

    fn example_35() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::gauss_radau_legendre;
        let mut nodes = [0.0_f64; 3];
        let mut weights = [0.0_f64; 3];
        gauss_radau_legendre(&mut nodes, &mut weights)?;
        println!("{nodes:.6?}");
        println!("{weights:.6?}");
        Ok(())
    }

    fn example_36() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::gauss_hermite;
        let mut nodes = [0.0_f64; 3];
        let mut weights = [0.0_f64; 3];
        let mut work = [0.0_f64; 3];
        gauss_hermite(&mut nodes, &mut weights, &mut work)?;
        println!("{nodes:.6?}");
        println!("{weights:.6?}");
        Ok(())
    }

    fn example_37() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::gauss_hermite_e;
        let mut nodes = [0.0_f64; 3];
        let mut weights = [0.0_f64; 3];
        let mut work = [0.0_f64; 3];
        gauss_hermite_e(&mut nodes, &mut weights, &mut work)?;
        println!("{nodes:.6?}");
        println!("{weights:.6?}");
        Ok(())
    }

    fn example_38() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::gauss_laguerre;
        let mut nodes = [0.0_f64; 3];
        let mut weights = [0.0_f64; 3];
        let mut work = [0.0_f64; 3];
        gauss_laguerre(&mut nodes, &mut weights, &mut work)?;
        println!("{nodes:.6?}");
        println!("{weights:.6?}");
        Ok(())
    }

    fn example_39() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::gauss_gen_laguerre;
        let mut nodes = [0.0_f64; 3];
        let mut weights = [0.0_f64; 3];
        let mut work = [0.0_f64; 3];
        gauss_gen_laguerre(0.5_f64, &mut nodes, &mut weights, &mut work)?;
        println!("{nodes:.6?}");
        println!("{weights:.6?}");
        Ok(())
    }

    fn example_40() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::gauss_gegenbauer;
        let mut nodes = [0.0_f64; 3];
        let mut weights = [0.0_f64; 3];
        let mut work = [0.0_f64; 3];
        gauss_gegenbauer(1.5_f64, &mut nodes, &mut weights, &mut work)?;
        println!("{nodes:.6?}");
        println!("{weights:.6?}");
        Ok(())
    }

    fn example_41() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::gauss_jacobi;
        let mut nodes = [0.0_f64; 3];
        let mut weights = [0.0_f64; 3];
        let mut work = [0.0_f64; 3];
        gauss_jacobi(0.5_f64, 1.0_f64, &mut nodes, &mut weights, &mut work)?;
        println!("{nodes:.6?}");
        println!("{weights:.6?}");
        Ok(())
    }

    fn example_42() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::{Family, gauss_from_recurrence, recurrence_table};
        let mut alpha = [0.0_f64; 3];
        let mut beta = [0.0_f64; 3];
        recurrence_table(Family::<f64>::Legendre, &mut alpha, &mut beta)?;
        let mut nodes = [0.0_f64; 3];
        let mut weights = [0.0_f64; 3];
        let mut work = [0.0_f64; 3];
        gauss_from_recurrence(&alpha, &beta, &mut nodes, &mut weights, &mut work)?;
        println!("{nodes:.6?}");
        println!("{weights:.6?}");
        Ok(())
    }

    fn example_43() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::chebyshev_series;
        let coeffs = [1.0_f64, 2.0, 3.0];
        let value = chebyshev_series(&coeffs, 0.5_f64)?;
        println!("{value:.6}");
        Ok(())
    }

    fn example_44() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::legendre_series;
        let coeffs = [1.0_f64, 2.0, 3.0];
        let value = legendre_series(&coeffs, 0.5_f64)?;
        println!("{value:.6}");
        Ok(())
    }

    fn example_45() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::stieltjes;
        let nodes = [0.0_f64, 1.0, 2.0, 3.0];
        let weights = [1.0_f64; 4];
        let mut alpha = [0.0_f64; 3];
        let mut beta = [0.0_f64; 3];
        let mut work = [0.0_f64; 8];
        stieltjes(&nodes, &weights, &mut alpha, &mut beta, &mut work)?;
        println!("{alpha:.6?}");
        println!("{beta:.6?}");
        Ok(())
    }

    fn example_46() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::lanczos;
        let nodes = [0.0_f64, 1.0, 2.0, 3.0];
        let weights = [1.0_f64; 4];
        let mut alpha = [0.0_f64; 3];
        let mut beta = [0.0_f64; 3];
        let mut work = [0.0_f64; 8];
        lanczos(&nodes, &weights, &mut alpha, &mut beta, &mut work)?;
        println!("{alpha:.6?}");
        println!("{beta:.6?}");
        Ok(())
    }

    fn example_47() -> Result<(), ricemath_orthopoly::Error> {
        use ricemath_orthopoly::Family;
        let family = Family::Jacobi {
            alpha: 0.5_f64,
            beta: 1.0,
        };
        family.check()?;
        println!("the family is allowed");
        Ok(())
    }

    fn example_48() {
        use ricemath_orthopoly::Family;
        let (low, high) = Family::<f64>::Laguerre { alpha: 0.5 }.support();
        println!("{low} {high}");
    }

    fn example_49() {
        use ricemath_orthopoly::Family;
        println!("{}", Family::<f64>::HermiteH.is_symmetric());
        println!("{}", Family::<f64>::Laguerre { alpha: 0.5 }.is_symmetric());
    }

    pub(crate) fn run_all() -> Vec<String> {
        let mut out = Vec::new();
        m0::example_0().unwrap();
        out.push(take_printed());
        m1::example_1();
        out.push(take_printed());
        example_2().unwrap();
        out.push(take_printed());
        example_3().unwrap();
        out.push(take_printed());
        example_4().unwrap();
        out.push(take_printed());
        example_5().unwrap();
        out.push(take_printed());
        example_6().unwrap();
        out.push(take_printed());
        example_7().unwrap();
        out.push(take_printed());
        example_8().unwrap();
        out.push(take_printed());
        example_9().unwrap();
        out.push(take_printed());
        example_10().unwrap();
        out.push(take_printed());
        example_11().unwrap();
        out.push(take_printed());
        example_12().unwrap();
        out.push(take_printed());
        example_13().unwrap();
        out.push(take_printed());
        example_14().unwrap();
        out.push(take_printed());
        example_15().unwrap();
        out.push(take_printed());
        example_16().unwrap();
        out.push(take_printed());
        example_17().unwrap();
        out.push(take_printed());
        example_18().unwrap();
        out.push(take_printed());
        example_19().unwrap();
        out.push(take_printed());
        example_20().unwrap();
        out.push(take_printed());
        example_21().unwrap();
        out.push(take_printed());
        example_22().unwrap();
        out.push(take_printed());
        example_23().unwrap();
        out.push(take_printed());
        example_24().unwrap();
        out.push(take_printed());
        run_rest(&mut out);
        out
    }

    fn run_rest(out: &mut Vec<String>) {
        example_25().unwrap();
        out.push(take_printed());
        example_26().unwrap();
        out.push(take_printed());
        example_27().unwrap();
        out.push(take_printed());
        example_28().unwrap();
        out.push(take_printed());
        example_29().unwrap();
        out.push(take_printed());
        example_30().unwrap();
        out.push(take_printed());
        example_31().unwrap();
        out.push(take_printed());
        example_32().unwrap();
        out.push(take_printed());
        example_33().unwrap();
        out.push(take_printed());
        example_34().unwrap();
        out.push(take_printed());
        example_35().unwrap();
        out.push(take_printed());
        example_36().unwrap();
        out.push(take_printed());
        example_37().unwrap();
        out.push(take_printed());
        example_38().unwrap();
        out.push(take_printed());
        example_39().unwrap();
        out.push(take_printed());
        example_40().unwrap();
        out.push(take_printed());
        example_41().unwrap();
        out.push(take_printed());
        example_42().unwrap();
        out.push(take_printed());
        example_43().unwrap();
        out.push(take_printed());
        example_44().unwrap();
        out.push(take_printed());
        example_45().unwrap();
        out.push(take_printed());
        example_46().unwrap();
        out.push(take_printed());
        example_47().unwrap();
        out.push(take_printed());
        example_48();
        out.push(take_printed());
        example_49();
        out.push(take_printed());
    }
}

#[test]
fn readme_examples_print_the_documented_result() {
    // Given each README example, when its tested copy runs, then it prints the README result.
    let readme = include_str!("../README.md");
    let mut expected = Vec::new();
    for part in readme.split("Printed result:").skip(1) {
        let text = part.split("```text\n").nth(1).unwrap_or_default();
        let text = text.split("```").next().unwrap_or_default();
        expected.push(text.lines().map(str::trim).collect::<Vec<_>>().join("\n"));
    }
    let printed: Vec<String> = readme_examples::run_all()
        .iter()
        .map(|text| text.lines().map(str::trim).collect::<Vec<_>>().join("\n"))
        .collect();
    assert_eq!(printed.len(), expected.len());
    for (index, (got, want)) in printed.iter().zip(&expected).enumerate() {
        assert_eq!(got.trim(), want.trim(), "example {index}");
    }
}

#[test]
fn worked_examples_print_the_documented_result() -> Result<(), Box<dyn core::error::Error>> {
    // Given each worked example, when its Rust body runs, then its printed result matches.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let page = root.join("docs/pages/examples.md");
    if !page.parent().is_some_and(std::path::Path::exists) {
        eprintln!("docs/pages is absent in this packaged crate; skipping page check");
        return Ok(());
    }
    let text = std::fs::read_to_string(&page)?;
    assert!(text.contains("# Worked examples"));
    let results: Vec<_> = text
        .split("Printed result:")
        .skip(1)
        .map(|part| {
            part.split("```text\n")
                .nth(1)
                .and_then(|block| block.split("```").next())
                .unwrap_or_default()
                .trim()
                .to_owned()
        })
        .collect();
    let rust_blocks: Vec<_> = text
        .split("```rust\n")
        .skip(1)
        .map(|part| part.split("```").next().unwrap_or_default())
        .collect();
    assert_eq!(results.len(), 3);
    assert_eq!(rust_blocks.len(), results.len());
    let printed = [worked_example_1()?, worked_example_2()?, worked_example_3()?];
    for (index, (actual, expected)) in printed.iter().zip(&results).enumerate() {
        assert_eq!(actual.trim(), expected.trim(), "worked example {index}");
        let body: Vec<_> = rust_blocks[index].lines().map(str::trim).collect();
        let source = include_str!("doc_examples.rs");
        let source_lines: Vec<_> = source.lines().map(str::trim).collect();
        assert!(source_lines.windows(body.len()).any(|lines| lines == body));
    }
    assert_eq!(text.matches("```python\n").count(), 3);
    assert!(text.contains("## Find a polynomial value and slope"));
    assert!(text.contains("## Build coefficients for a symmetric interval"));
    assert!(text.contains("## Estimate an area with four points"));
    Ok(())
}

fn worked_example_1() -> Result<String, ricemath_orthopoly::Error> {
    use ricemath_orthopoly::legendre_p_with_derivative;
    let (value, slope) = legendre_p_with_derivative(3, 0.5_f64)?;
    Ok(format!("value = {value:.6}, slope = {slope:.6}\n"))
}

fn worked_example_2() -> Result<String, ricemath_orthopoly::Error> {
    use ricemath_orthopoly::{Family, recurrence_table};
    let (mut alpha, mut beta) = ([0.0_f64; 3], [0.0_f64; 3]);
    recurrence_table(Family::Legendre, &mut alpha, &mut beta)?;
    Ok(format!("alpha = {alpha:.6?}\nbeta = {beta:.6?}\n"))
}

fn worked_example_3() -> Result<String, ricemath_orthopoly::Error> {
    use ricemath_orthopoly::gauss_legendre;
    let (mut nodes, mut weights) = ([0.0_f64; 4], [0.0_f64; 4]);
    gauss_legendre(&mut nodes, &mut weights)?;
    let integral: f64 = nodes.iter().zip(weights).map(|(x, w)| w * x * x).sum();
    Ok(format!("integral = {integral:.6}\n"))
}

#[test]
fn readme_rust_lines_are_at_most_72_characters() {
    // Given each Rust block of the README, when its lines are measured, then none is over 72.
    let mut rust = false;
    let mut checked = 0;
    for (number, line) in include_str!("../README.md").lines().enumerate() {
        if let Some(info) = line.trim_start().strip_prefix("```") {
            rust = info == "rust";
        } else if rust {
            checked += 1;
            let length = line.chars().count();
            assert!(length <= 72, "README.md line {}: {length}", number + 1);
        }
    }
    assert!(checked > 0);
}

fn string_list<'a>(text: &'a str, key: &str) -> Vec<&'a str> {
    let value = text.split_once(&format!("{key} = [")).unwrap_or_default().1;
    value
        .split(']')
        .next()
        .unwrap_or_default()
        .split(',')
        .map(|item| item.trim().trim_matches('"'))
        .filter(|item| !item.is_empty())
        .collect()
}

#[test]
fn search_metadata_limits_and_terms() -> Result<(), Box<dyn core::error::Error>> {
    // Given package metadata, when inspected, then descriptions and search terms fit limits.
    let cargo = include_str!("../Cargo.toml");
    assert!(env!("CARGO_PKG_DESCRIPTION").chars().count() <= 200);
    let keywords = string_list(cargo, "keywords");
    assert!(!keywords.is_empty() && keywords.len() <= 5);
    assert!(keywords.iter().all(|word| word.len() <= 20));
    assert!(
        keywords
            .iter()
            .all(|word| word.chars().all(|c| c.is_ascii_lowercase() || c == '-'))
    );
    let categories = string_list(cargo, "categories");
    assert_ne!(categories.len(), 0);
    assert!(
        categories
            .iter()
            .all(|category| ["science", "mathematics", "no-std"].contains(category))
    );
    let metadata =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/metadata.toml"))?;
    let description = metadata
        .lines()
        .find(|line| line.starts_with("description = "))
        .unwrap_or_default();
    let description = description
        .strip_prefix("description = ")
        .unwrap_or_default()
        .trim_matches('"');
    assert!(!description.is_empty() && description.chars().count() <= 350);
    let topics = string_list(&metadata, "topics");
    assert!(!topics.is_empty() && topics.len() <= 20);
    assert!(
        topics
            .iter()
            .all(|topic| topic.chars().all(|c| c.is_ascii_lowercase() || c == '-'))
    );
    let phrases = string_list(&metadata, "search_phrases");
    assert!((10..=20).contains(&phrases.len()));
    assert_eq!(phrases.iter().collect::<BTreeSet<_>>().len(), phrases.len());
    Ok(())
}

#[test]
fn guide_pages_have_sections_and_executed_blocks() -> Result<(), Box<dyn core::error::Error>> {
    // Given each guide, when read, then its sections and Rust body match an example test.
    let source = include_str!("doc_examples.rs");
    let test_lines: Vec<_> = source.lines().map(str::trim).collect();
    for page in [
        "evaluate-orthogonal-polynomials",
        "compute-monic-recurrence-coefficients",
        "compute-gaussian-quadrature",
        "sum-chebyshev-and-legendre-series",
        "compute-discrete-measure-recurrence",
    ] {
        let text = std::fs::read_to_string(format!(
            "{}/docs/guide/{page}.md",
            env!("CARGO_MANIFEST_DIR")
        ))?;
        assert!(text.lines().count() <= 70, "{page}");
        for heading in [
            "## Compute",
            "## Inputs",
            "## Handle errors",
            "## Accuracy",
            "## Pitfalls",
            "## Related",
        ] {
            assert!(text.contains(heading), "{page}: {heading}");
        }
        let blocks: Vec<_> = text.split("```rust\n").skip(1).collect();
        assert_eq!(blocks.len(), 1, "{page}");
        let block = blocks.first().copied().unwrap_or_default();
        let body = block.split("```").next().unwrap_or_default();
        let body_lines: Vec<_> = body.lines().map(str::trim).collect();
        assert_ne!(body_lines.len(), 0);
        assert!(
            test_lines
                .windows(body_lines.len())
                .any(|lines| lines == body_lines),
            "{page}"
        );
        let name = format!("fn {}_block_1()", page.replace('-', "_"));
        assert!(source.contains(&name), "{page}: named example test");
    }
    Ok(())
}

#[test]
fn evaluate_orthogonal_polynomials_block_1() -> Result<(), ricemath_orthopoly::Error> {
    use ricemath_orthopoly::{legendre_p_all, legendre_p_with_derivative};
    let x = 1.0_f64; // Dimensionless coordinate.
    let (value, derivative) = legendre_p_with_derivative(2, x)?;
    let mut values = [0.0_f64; 3];
    legendre_p_all(x, &mut values)?;
    println!("P_2({x}) = {value}, dP_2/dx = {derivative}; P_0..P_2 = {values:?}");
    assert_eq!((value, derivative), (1.0, 3.0));
    assert_eq!(values, [1.0; 3]);
    Ok(())
}

#[test]
fn compute_monic_recurrence_coefficients_block_1() -> Result<(), ricemath_orthopoly::Error> {
    use ricemath_orthopoly::{Family, recurrence_coefficients, recurrence_table};
    let family = Family::<f64>::Legendre;
    let pair = recurrence_coefficients(family, 0)?;
    let (mut alpha, mut beta) = ([0.0_f64; 3], [0.0_f64; 3]);
    recurrence_table(family, &mut alpha, &mut beta)?;
    println!("(alpha_0, beta_0) = {pair:?}; alpha = {alpha:?}, beta = {beta:?}");
    assert_eq!(pair, (0.0, 2.0));
    assert_eq!(alpha, [0.0; 3]);
    assert_eq!(beta[0], pair.1);
    Ok(())
}

#[test]
fn compute_gaussian_quadrature_block_1() -> Result<(), ricemath_orthopoly::Error> {
    use ricemath_orthopoly::gauss_legendre;
    let (mut nodes, mut weights) = ([0.0_f64; 4], [0.0_f64; 4]);
    gauss_legendre(&mut nodes, &mut weights)?;
    let integral: f64 = nodes.iter().zip(weights).map(|(x, w)| w * x * x).sum();
    println!("Integral of x^2 over [-1, 1] = {integral}; nodes = {nodes:?}");
    assert!((integral - 2.0 / 3.0).abs() < 16.0 * f64::EPSILON);
    Ok(())
}

#[test]
fn sum_chebyshev_and_legendre_series_block_1() -> Result<(), ricemath_orthopoly::Error> {
    use ricemath_orthopoly::{chebyshev_series, legendre_series};
    let coefficients = [1.0_f64, 2.0, 3.0]; // Dimensionless in this example.
    let x = 0.5_f64; // Dimensionless coordinate.
    let chebyshev = chebyshev_series(&coefficients, x)?;
    let legendre = legendre_series(&coefficients, x)?;
    println!("Chebyshev sum = {chebyshev}; Legendre sum = {legendre}");
    assert_eq!(chebyshev, 0.5);
    assert_eq!(legendre, 1.625);
    Ok(())
}

#[test]
fn compute_discrete_measure_recurrence_block_1() -> Result<(), ricemath_orthopoly::Error> {
    use ricemath_orthopoly::{lanczos, stieltjes};
    let nodes = [-1.0_f64, 1.0]; // Node units.
    let weights = [1.0_f64, 1.0]; // Measure units.
    let (mut alpha, mut beta, mut work) = ([0.0_f64; 2], [0.0_f64; 2], [0.0_f64; 4]);
    stieltjes(&nodes, &weights, &mut alpha, &mut beta, &mut work)?;
    let (mut alpha_l, mut beta_l) = ([0.0_f64; 2], [0.0_f64; 2]);
    lanczos(&nodes, &weights, &mut alpha_l, &mut beta_l, &mut work)?;
    println!("alpha = {alpha:?}, beta = {beta:?}; Lanczos beta = {beta_l:?}");
    assert!(alpha.iter().chain(&alpha_l).all(|a| a.abs() < 1e-14));
    assert!((beta[0] - 2.0).abs() < 1e-14 && (beta[1] - 1.0).abs() < 1e-14);
    assert!((beta_l[0] - 2.0).abs() < 1e-14 && (beta_l[1] - 1.0).abs() < 1e-14);
    Ok(())
}

#[test]
fn readme_and_guide_links_resolve() -> Result<(), Box<dyn core::error::Error>> {
    // Given README and guide pages, when links are read, then each local target exists.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide"))? {
        pages.push(entry?.path());
    }
    for page in pages {
        let text = std::fs::read_to_string(&page)?;
        let dir = page.parent().unwrap_or(root);
        for part in text.split("](").skip(1) {
            let target = part.split(')').next().unwrap_or_default();
            if target.starts_with("http") || target.is_empty() {
                continue;
            }
            let path = target.split('#').next().unwrap_or_default();
            if !path.is_empty() {
                assert!(dir.join(path).exists(), "{}: {target}", page.display());
            }
        }
    }
    Ok(())
}

#[test]
fn guide_documented_edge_inputs() -> Result<(), ricemath_orthopoly::Error> {
    // Given edge inputs, when guide APIs run, then documented errors and constants hold.
    use ricemath_orthopoly::{Error, Family, chebyshev_series, gauss_lobatto_legendre};
    use ricemath_orthopoly::{legendre_p, legendre_series, recurrence_coefficients};
    assert!(matches!(
        legendre_p(0, f64::NAN),
        Err(Error::InvalidInput { .. })
    ));
    assert_eq!(legendre_p(0, 1.0_f32)?, 1.0);
    assert_eq!(chebyshev_series(&[2.0_f32], -1.0)?, 2.0);
    assert_eq!(legendre_series(&[2.0_f64], 1.0)?, 2.0);
    assert!(matches!(
        chebyshev_series::<f64>(&[], 0.0),
        Err(Error::EmptySlice { .. })
    ));
    assert!(matches!(
        recurrence_coefficients(Family::Gegenbauer { lambda: 0.0_f64 }, 0),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        gauss_lobatto_legendre(&mut [0.0_f64], &mut [0.0]),
        Err(Error::InvalidInput { .. })
    ));
    Ok(())
}
