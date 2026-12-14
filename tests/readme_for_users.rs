//! Check that README.md is a page for users of the crate.

const README: &str = include_str!("../README.md");

fn line_of(heading: &str) -> Option<usize> {
    README.lines().position(|line| line == heading)
}

#[test]
fn starts_with_the_crate_name_languages_and_a_description() {
    // Given the README, when it is read, then the name, the Languages line and a description come first.
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-orthopoly"));
    assert_eq!(lines.next(), Some(""));
    assert!(
        lines
            .next()
            .unwrap_or_default()
            .starts_with("**Languages:**")
    );
    assert_eq!(lines.next(), Some(""));
    let description = lines.next().unwrap_or_default();
    assert!(description.contains("orthogonal polynomials"));
    assert!(line_of("## Install") > Some(4));
}

#[test]
fn sections_are_in_the_order_for_a_user() {
    // Given the README, when its headings are read, then they are in the order for a user.
    let order = [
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
    let mut previous = None;
    for heading in order {
        let at = line_of(heading);
        assert!(at.is_some(), "{heading}");
        assert!(at > previous, "{heading}");
        previous = at;
    }
    let command = README
        .lines()
        .position(|line| line == "cargo add ricemath-orthopoly");
    assert!(line_of("## Install") < command && command < line_of("## Quick start"));
    assert!(line_of("## Other languages").is_none());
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
