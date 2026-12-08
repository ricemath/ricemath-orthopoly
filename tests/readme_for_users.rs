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
    let description = lines.next().unwrap_or_default();
    assert!(description.contains("calculates classical orthogonal polynomials"));
}

#[test]
fn install_example_and_licence_are_in_order() {
    // Given the README, when its headings are read, then they are in the order for a user.
    let install = line_of("## Install");
    let example = line_of("## Example");
    let licence = line_of("## Citations and licence");
    assert!(install.is_some());
    assert!(install < example && example < licence);
    let command = README
        .lines()
        .position(|line| line == "cargo add ricemath-orthopoly");
    assert!(install < command && command < example);
    if let Some(other) = line_of("## Other languages") {
        assert!(example < Some(other));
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
fn each_language_has_a_status_and_a_document_link() {
    // Given the README, when the language sections are read, then each has status and link.
    let section = README
        .split_once("\n## Other languages\n")
        .and_then(|(_, rest)| rest.split_once("\n## "))
        .map_or("", |(section, _)| section);
    let expected = [
        ("Python", "docs/python.md"),
        ("C", "docs/c-api.md"),
        ("WebAssembly and JavaScript", "docs/wasm.md"),
        ("Go", "docs/go.md"),
        ("Perl", "docs/perl.md"),
        ("Excel (Office add-in)", "docs/excel.md"),
        ("Excel (XLL add-in)", "docs/excel-xll.md"),
        ("MATLAB and Octave", "docs/matlab.md"),
    ];
    let parts: Vec<_> = section.split("\n### ").skip(1).collect();
    assert_eq!(parts.len(), expected.len());
    for (part, (name, document)) in parts.iter().zip(expected) {
        assert_eq!(part.lines().next(), Some(name));
        assert!(
            part.lines().any(|line| {
                line == "Status: complete, not yet published." || line == "Status: partial."
            }),
            "{name}"
        );
        assert!(
            part.contains(&format!("[{document}]({document})")),
            "{name}"
        );
    }
}
