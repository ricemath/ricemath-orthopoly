//! Checks `.github/workflows/c-release.yml` and the prebuilt-archive docs.

use std::fs;
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn read(rel: &str) -> String {
    fs::read_to_string(root().join(rel)).unwrap_or_default()
}

/// The text of a joined file, made at run time from its parts (it is not in git).
fn shown(name: &str) -> String {
    let out = std::process::Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", name])
        .current_dir(root())
        .output()
        .expect("python3 runs");
    assert!(out.status.success(), "parts.py --show {name} failed");
    String::from_utf8_lossy(&out.stdout).into_owned()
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

fn matrix_entries(w: &str) -> Vec<(String, String)> {
    let start = w.split("        include:\n").nth(1).unwrap_or("");
    let block = start.split("    runs-on:").next().unwrap_or("");
    let mut out = Vec::new();
    let mut target = String::new();
    for line in block.lines() {
        let t = line.trim_start().trim_start_matches("- ");
        if let Some(v) = t.strip_prefix("target: ") {
            target = v.to_string();
        } else if let Some(v) = t.strip_prefix("level: ") {
            out.push((target.clone(), v.to_string()));
        }
    }
    out
}

#[test]
fn matrix_has_ten_entries_with_levels() {
    let e = matrix_entries(&read(".github/workflows/c-release.yml"));
    assert_eq!(e.len(), 10);
    let baseline = e.iter().filter(|(_, l)| l == "baseline").count();
    assert_eq!(baseline, 6);
    assert!(e.contains(&("aarch64-pc-windows-msvc".into(), "baseline".into())));
    for t in ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"] {
        for l in ["x86-64-v3", "x86-64-v4"] {
            assert!(e.contains(&(t.into(), l.into())), "{t} {l}");
        }
    }
}

#[test]
fn level_builds_disable_fma_replay_and_count_ten() {
    let w = read(".github/workflows/c-release.yml");
    assert!(w.contains("RUSTFLAGS=-C target-cpu=$LEVEL -C target-feature=-fma"));
    assert!(!w.contains("target-cpu=native"));
    assert!(w.contains("python/tests/test_replay.py"));
    assert!(w.contains("RICEMATH_ORTHOPOLY_LIB"));
    assert!(w.contains("RICEMATH_ORTHOPOLY_TRANSCRIPT"));
    assert!(w.contains("built and not run"));
    assert!(w.contains("-arch=$arch -host_arch=$arch"));
    assert!(w.contains("Microsoft.VisualStudio.Component.VC.Tools.ARM64"));
    assert!(w.contains("-eq 10"));
    assert!(!w.contains("-eq 5"));
}

#[test]
fn docs_have_archive_table_normal_first() {
    let d = read("docs/c-api.md");
    let sec = d.split("## Prebuilt archives").nth(1).unwrap_or("");
    let sec = sec.split("\n## Functions").next().unwrap_or("");
    let normal = sec.find("| normal").expect("normal row");
    let v3 = sec.find("x86-64-v3").expect("v3 row");
    assert!(normal < v3);
    assert!(sec.contains("x86-64-v4"));
    assert!(sec.contains("aarch64-pc-windows-msvc"));
    assert!(sec.contains("/lib64/ld-linux-x86-64.so.2 --help"));
    assert!(shown("CHANGELOG.md").contains("x86-64-v3"));
}
