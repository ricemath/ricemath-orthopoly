//! Check that README.md is a page for users of the crate.

const README: &str = include_str!("../README.md");

fn line_of(heading: &str) -> Option<usize> {
    README.lines().position(|line| line == heading)
}

#[test]
fn starts_with_the_crate_name_and_a_description() {
    // Given the README, when it is read, then the name comes first and a description follows.
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-orthopoly"));
    assert_eq!(lines.next(), Some(""));
    let languages = lines.next().unwrap_or_default();
    assert!(languages.starts_with("**Languages:** [Rust](https://"));
    let install = README.split("## Install").next().unwrap_or_default();
    assert!(install.contains("This library does two jobs"));
}

#[test]
fn install_example_and_licence_are_in_order() {
    // Given the README, when its headings are read, then they are in the order for a user.
    let headings = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    let actual: Vec<_> = README
        .lines()
        .filter(|line| line.starts_with("## "))
        .collect();
    assert_eq!(actual, headings);
    let positions: Vec<_> = headings.iter().map(|heading| line_of(heading)).collect();
    assert!(positions.iter().all(Option::is_some));
    assert!(positions.windows(2).all(|pair| pair.first() < pair.get(1)));
    assert!(README.contains("cargo add ricemath-orthopoly"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
    for text in [
        "justanyone.com",
        "Copyright (c) 2026 Kevin J. Rice",
        "MIT licence",
        "Apache Licence 2.0",
        "0.1.1 (2026-12-08)",
        "0.1.0 (2026-12-08)",
    ] {
        assert!(README.contains(text), "{text}");
    }
}

#[test]
fn has_no_text_about_repository_work() {
    // Given the README, when it is searched, then it has no work or publish-state text.
    for text in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(text), "{text}");
    }
}

#[test]
fn each_function_has_a_complete_section() {
    // Given the public exports, when the page is read, then each function has a usable section.
    let lib = include_str!("../src/lib.rs");
    for item in lib.split("pub use ").skip(1) {
        let statement = item.split(';').next().unwrap_or_default();
        let (_, names) = statement.split_once("::").unwrap_or_default();
        for name in names.trim_matches(['{', '}']).split(',').map(str::trim) {
            if !name.starts_with(char::is_lowercase) {
                continue;
            }
            let heading = format!("### {name}\n");
            assert_eq!(
                README.matches(&heading).count(),
                1,
                "{name}: unique section"
            );
            let section = README
                .split_once(&heading)
                .unwrap_or_default()
                .1
                .split("\n### ")
                .next()
                .unwrap_or_default();
            assert!(!section.is_empty(), "{name}");
            for label in [
                "In plain words",
                "Call",
                "Inputs",
                "Result",
                "Errors",
                "Example",
                "Method",
            ] {
                assert!(
                    section.contains(&format!("**{label}:**")),
                    "{name}: {label}"
                );
            }
            assert!(
                section.contains("| Name | Type | Unit | Meaning | Limits |"),
                "{name}"
            );
            assert!(
                README.contains(&format!("[`{name}`](#{name})")),
                "{name}: index link"
            );
        }
    }
}

#[test]
fn family_methods_have_complete_sections() {
    // Given the Family methods, when read, then each has the same contract as a free function.
    for name in ["check", "support", "is_symmetric"] {
        let heading = format!("### Family::{name}\n");
        let section = README
            .split_once(&heading)
            .unwrap_or_default()
            .1
            .split("\n### ")
            .next()
            .unwrap_or_default();
        for label in [
            "In plain words",
            "Call",
            "Inputs",
            "Result",
            "Errors",
            "Example",
            "Method",
        ] {
            assert!(
                section.contains(&format!("**{label}:**")),
                "Family::{name}: {label}"
            );
        }
        assert!(section.contains("| Name | Type | Unit | Meaning | Limits |"));
    }
}

#[test]
fn links_are_absolute_or_internal() {
    // Given the page links, when used on crates.io, then they keep their targets.
    for part in README.split("](").skip(1) {
        let target = part.split(')').next().unwrap_or_default();
        assert!(
            target.starts_with("https://") || target.starts_with('#'),
            "{target}"
        );
    }
}
