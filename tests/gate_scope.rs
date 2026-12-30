//! Runs the self-test of the scoped review gate (tools/gate_scope.py). Skips with a message when the
//! checkout has no tools/ folder (the crate package) or no python3 is on the PATH.
use std::path::Path;
use std::process::Command;

#[test]
fn gate_scope_self_test_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/gate_scope.py");
    if !script.is_file() {
        eprintln!("skipped: tools/gate_scope.py is not in this checkout");
        return;
    }
    let python = Command::new("python3").arg("--version").output();
    if python.map(|out| !out.status.success()).unwrap_or(true) {
        eprintln!("skipped: python3 is not on the PATH");
        return;
    }
    let out = Command::new("python3")
        .current_dir(root)
        .args(["-I", "tools/gate_scope.py", "--self-test"])
        .output()
        .expect("python3 starts");
    assert!(
        out.status.success(),
        "gate_scope self-test failed:\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}
