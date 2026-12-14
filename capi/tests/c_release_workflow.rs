//! Checks `.github/workflows/c-release.yml` and the prebuilt-archive docs.

use std::fs;
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn read(rel: &str) -> String {
    match fs::read_to_string(root().join(rel)) {
        Ok(s) => s,
        Err(e) => panic!("{rel}: {e}"),
    }
}

/// Returns the first problem found in the workflow text, or None.
fn check_workflow(w: &str) -> Option<String> {
    for t in ["'v*'", "'c-v*'", "workflow_dispatch"] {
        if !w.contains(t) {
            return Some(format!("missing trigger {t}"));
        }
    }
    for line in w.lines() {
        if let Some(rest) = line
            .trim_start()
            .trim_start_matches("- ")
            .strip_prefix("uses:")
        {
            let spec = rest.split_whitespace().next().unwrap_or("");
            let sha = spec.split('@').nth(1).unwrap_or("");
            if sha.len() != 40 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Some(format!("unpinned action: {line}"));
            }
        }
    }
    for t in [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
    ] {
        if !w.contains(t) {
            return Some(format!("missing target {t}"));
        }
    }
    if !w.contains("SHA256SUMS.txt") {
        return Some("no SHA256SUMS.txt".into());
    }
    let release = w.split("\n  release:").nth(1).unwrap_or("");
    let cond = release
        .lines()
        .find(|l| l.trim_start().starts_with("if:"))
        .unwrap_or("");
    if !cond.contains("github.event_name == 'push'") {
        return Some("release job not gated on push".into());
    }
    None
}

#[test]
fn workflow_is_valid() {
    assert_eq!(
        check_workflow(&read(".github/workflows/c-release.yml")),
        None
    );
}

#[test]
fn check_fails_when_release_not_gated() {
    let w = read(".github/workflows/c-release.yml").replace("github.event_name == 'push'", "true");
    assert!(check_workflow(&w).is_some());
}

#[test]
fn check_fails_when_pin_removed() {
    let w = read(".github/workflows/c-release.yml")
        .replace("@3d3c42e5aac5ba805825da76410c181273ba90b1", "@v7");
    assert!(check_workflow(&w).is_some());
}

#[test]
fn docs_have_prebuilt_section() {
    let d = read("docs/c-api.md");
    assert!(d.contains("## Prebuilt archives"));
    assert!(d.contains("https://github.com/ricemath/ricemath-orthopoly/releases"));
    assert!(d.contains("ricemath-orthopoly-capi-<version>-<target>"));
    assert!(d.contains("sha256sum -c SHA256SUMS.txt"));
}
