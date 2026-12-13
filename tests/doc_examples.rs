//! Run README and guide examples and check documentation contracts.

use core::fmt::Write as _;
use std::collections::BTreeSet;

#[test]
fn readme_examples_print_the_documented_results() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README examples, when compiled and run, then each prints its adjacent output block.
    let readme = include_str!("../README.md");
    let mut program = String::new();
    let mut calls = String::new();
    let mut expected = String::new();
    let mut count = 0;
    for (index, block) in readme.split("```rust\n").skip(1).enumerate() {
        let (body, rest) = block.split_once("```").ok_or("unclosed Rust block")?;
        let rest = rest.trim_start();
        let output = rest
            .strip_prefix("```text\n")
            .ok_or("missing example output")?
            .split_once("```")
            .ok_or("unclosed output block")?
            .0;
        assert!(
            body.contains("fn main()"),
            "example {index}: complete program"
        );
        writeln!(
            program,
            "mod example_{index} {{ {} }}",
            body.replacen("fn main()", "pub fn main()", 1)
        )?;
        writeln!(
            calls,
            "println!(\"example {index}\"); example_{index}::main()?;"
        )?;
        write!(expected, "example {index}\n{output}")?;
        count += 1;
    }
    assert_eq!(
        count, 50,
        "two quick starts, 45 functions and three Family methods"
    );
    write!(
        program,
        "fn main() -> Result<(), Box<dyn core::error::Error>> {{ {calls} Ok(()) }}"
    )?;
    let output = run_readme_program(&program)?;
    assert_eq!(
        String::from_utf8(output.stdout)?.replace("\r\n", "\n"),
        expected
    );
    Ok(())
}

fn run_readme_program(program: &str) -> Result<std::process::Output, Box<dyn core::error::Error>> {
    let executable = std::env::current_exe()?;
    let profile = executable
        .ancestors()
        .find(|path| path.join("deps").is_dir() || path.join("build").is_dir())
        .ok_or("Cargo profile directory not found")?;
    let mut pending = vec![profile.to_path_buf()];
    let mut libraries = Vec::new();
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(dir)? {
            let path = entry?.path();
            if path.is_dir() && path.file_name().is_some_and(|name| name != "incremental") {
                pending.push(path);
            } else if path
                .extension()
                .is_some_and(|extension| extension == "rlib")
            {
                libraries.push(path);
            }
        }
    }
    let library = libraries
        .iter()
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("libricemath_orthopoly-"))
        })
        .max_by_key(|path| path.metadata().and_then(|meta| meta.modified()).ok())
        .ok_or("crate library not found")?;
    let dir = std::env::temp_dir().join(format!("orthopoly-readme-{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    let source = dir.join("examples.rs");
    let binary = dir.join(format!("examples{}", std::env::consts::EXE_SUFFIX));
    std::fs::write(&source, program)?;
    let mut compiler = std::process::Command::new("rustc");
    compiler
        .arg("--edition=2024")
        .arg(&source)
        .arg("--extern")
        .arg(format!("ricemath_orthopoly={}", library.display()))
        .arg("-o")
        .arg(&binary);
    for dir in libraries
        .iter()
        .filter_map(|path| path.parent())
        .collect::<BTreeSet<_>>()
    {
        compiler
            .arg("-L")
            .arg(format!("dependency={}", dir.display()));
    }
    let build_output = compiler.output()?;
    assert!(
        build_output.status.success(),
        "{}",
        String::from_utf8_lossy(&build_output.stderr)
    );
    let output = std::process::Command::new(&binary).output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    std::fs::remove_dir_all(dir)?;
    Ok(output)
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
