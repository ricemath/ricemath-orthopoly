//! The coverage check compares COBOL, Fortran and R with the C header function list.
//! It reads only source files of the repository, no logfile.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

#[cfg(unix)]
mod tool_present;
#[cfg(unix)]
use tool_present::tool_present;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

#[cfg(unix)]
fn run_tool(arg: Option<&str>) -> std::process::Output {
    let mut c = Command::new("python3");
    c.current_dir(root())
        .args(["-I", "tools/check_function_coverage.py"]);
    if let Some(a) = arg {
        c.arg(a);
    }
    c.output().expect("python3 runs")
}

#[cfg(unix)]
#[test]
fn complete_coverage_passes_and_is_fast() {
    // Given each language has each C function or a reason, when the check runs, then it passes in under 1 minute.
    if !tool_present("python3", "--version") {
        return;
    }
    let t = Instant::now();
    let out = run_tool(None);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(t.elapsed().as_secs() < 60);
}

#[cfg(unix)]
#[test]
fn missing_stale_and_unknown_reason_rules_hold() {
    // Given a made-up tree, when the self-test runs, then missing, stale and unknown-name cases are asserted.
    let src = fs::read_to_string(root().join("tools/check_function_coverage.py")).unwrap();
    for msg in [
        "has no reason entry",
        "stale reason for",
        "is not in the C header",
    ] {
        assert!(src.contains(msg), "{msg}");
    }
    if !tool_present("python3", "--version") {
        return;
    }
    let out = run_tool(Some("--self-test"));
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn gate_runs_the_check_and_docs_mention_it() {
    // Given tools/gate.sh, when read, then it runs the check without `|| true`; docs and CHANGELOG name it.
    let gate = fs::read_to_string(root().join("tools/gate.sh")).unwrap();
    let line = gate
        .lines()
        .find(|l| l.trim() == "python3 -I tools/check_function_coverage.py")
        .expect("gate step");
    assert!(!line.contains("||"));
    assert!(gate.contains("set -e") || gate.contains("set -eu") || gate.contains("set -euo"));
    let log = Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", "CHANGELOG.md"])
        .current_dir(root())
        .output()
        .unwrap();
    assert!(log.status.success());
    let docs = fs::read_to_string(root().join("docs/contributing.md")).unwrap();
    assert!(
        docs.contains("check_function_coverage"),
        "docs/contributing.md"
    );
    assert!(
        String::from_utf8_lossy(&log.stdout).contains("check_function_coverage"),
        "CHANGELOG.md"
    );
}

#[test]
fn check_reads_no_logfile() {
    // Given the tool source, when read, then it opens no .log file.
    let src = fs::read_to_string(root().join("tools/check_function_coverage.py")).unwrap();
    assert!(!src.contains(".log"));
}
