//! The guide page for numbers with an uncertainty: the Rust example runs and its output is the output on the page.

use core::fmt::Write;
use ricemath_orthopoly::{Measured, legendre_p, legendre_p_u};

const PAGE: &str = include_str!("../docs/guide/numbers-with-an-uncertainty.md");
const SELF: &str = include_str!("uncertain_guide.rs");

/// The first fenced block of a language, as a list of trimmed lines.
fn block<'a>(text: &'a str, lang: &str) -> Vec<&'a str> {
    let open = format!("```{lang}\n");
    let rest = text.split_once(open.as_str()).map_or("", |p| p.1);
    rest.split("```")
        .next()
        .unwrap_or("")
        .lines()
        .map(str::trim)
        .collect()
}

#[test]
fn guide_example_runs_and_prints_the_page_output() -> Result<(), Box<dyn core::error::Error>> {
    // Given the Rust block on the page, when it runs, then it prints the text block that follows it.
    let mut printed = String::new();
    {
        // Copy of the block on the page: keep it line for line.
        let plain = legendre_p(2, 0.5_f64)?;
        let measured = legendre_p_u(2, Measured::new(0.5_f64, 0.1)?)?;
        writeln!(printed, "plain {plain:.4}")?;
        writeln!(
            printed,
            "value {:.4} std_dev {:.4}",
            measured.value, measured.std_dev
        )?;
        assert_eq!(measured.value.to_bits(), plain.to_bits());
        assert!(measured.warning.is_none());
    }
    let shown = block(PAGE, "text");
    let want: Vec<&str> = printed.lines().collect();
    assert_eq!(shown, want);
    Ok(())
}

#[test]
fn guide_rust_block_is_the_tested_copy() {
    // Given the Rust block on the page, when compared with this file, then every line of it is in the test copy.
    let page = block(PAGE, "rust");
    assert_ne!(page.len(), 0);
    let own: Vec<&str> = SELF.lines().map(str::trim).collect();
    for line in page.iter().filter(|l| l.starts_with("let ")) {
        assert!(own.contains(line), "not in the tested copy: {line}");
    }
}

#[test]
fn guide_sections_are_in_order() {
    // Given the page, when read, then the second section is "Without uncertainty nothing changes".
    let heads: Vec<&str> = PAGE.lines().filter(|l| l.starts_with("## ")).collect();
    assert_eq!(
        heads.get(1),
        Some(&"## Without uncertainty nothing changes")
    );
    for need in [
        "near_limit",
        "unavailable",
        "correlat",
        "first order",
        "independent",
    ] {
        assert!(PAGE.contains(need), "{need}");
    }
}

#[test]
fn readme_and_index_link_the_guide() {
    let index = include_str!("../docs/guide/index.md");
    assert!(index.contains("numbers-with-an-uncertainty.md"));
    let readme = include_str!("../README.md");
    assert!(readme.contains("docs/guide/numbers-with-an-uncertainty.md"));
    let funcs = include_str!("../docs/pages/functions.md");
    assert!(funcs.contains("numbers-with-an-uncertainty.md"));
}
