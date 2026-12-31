//! Tests of `tools/lint.sh` in a temporary git repository with two language folders and a small
//! PATH of false linters, so that no real tool is needed.
//! The crate file has no `tools/`: then each test prints a message and passes.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const UTILITIES: [&str; 9] = [
    "git", "sort", "grep", "cut", "mktemp", "dirname", "cat", "rm", "touch",
];

fn find_tool(name: &str) -> PathBuf {
    for dir in ["/usr/bin", "/bin", "/usr/local/bin"] {
        let path = Path::new(dir).join(name);
        if path.exists() {
            return path;
        }
    }
    panic!("the test needs the tool {name}");
}

struct Sandbox {
    root: PathBuf,
    bin: PathBuf,
}

impl Sandbox {
    fn run(&self, args: &[&str]) -> (i32, String) {
        let out = Command::new("/bin/sh")
            .arg("tools/lint.sh")
            .args(args)
            .current_dir(&self.root)
            .env_clear()
            .env("PATH", &self.bin)
            .env("HOME", &self.root)
            .output()
            .expect("run tools/lint.sh");
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        (out.status.code().unwrap_or(-1), text)
    }

    fn git(&self, args: &[&str]) {
        let status = Command::new("git")
            .args(args)
            .current_dir(&self.root)
            .env("GIT_AUTHOR_NAME", "t")
            .env("GIT_AUTHOR_EMAIL", "t@example.invalid")
            .env("GIT_COMMITTER_NAME", "t")
            .env("GIT_COMMITTER_EMAIL", "t@example.invalid")
            .status()
            .expect("run git");
        assert!(status.success(), "git {args:?} failed");
    }
}

/// A sandbox with `tools/lint.sh`, the folders `cobol` and `java`, one commit, and a shared branch
/// that has this commit. `with_cobc` puts a false `cobc` on the PATH; it fails on a file with BAD.
fn sandbox(name: &str, with_cobc: bool) -> Option<Sandbox> {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = repo.join("tools/lint.sh");
    if !repo.join("tools").is_dir() {
        println!("no tools/ folder (crate file): test {name} skipped");
        return None;
    }
    let text = fs::read_to_string(&script).expect("tools/lint.sh is missing");
    let root = std::env::temp_dir().join(format!("lint-script-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let bin = root.join("fakebin");
    fs::create_dir_all(&bin).unwrap();
    fs::create_dir_all(root.join("tools")).unwrap();
    fs::write(root.join("tools/lint.sh"), text).unwrap();
    for folder in ["cobol/copy", "java/src/main"] {
        fs::create_dir_all(root.join(folder)).unwrap();
    }
    fs::write(root.join("cobol/a.cob"), "GOOD\n").unwrap();
    fs::write(root.join("java/src/main/A.java"), "class A {}\n").unwrap();
    for tool in UTILITIES {
        std::os::unix::fs::symlink(find_tool(tool), bin.join(tool)).unwrap();
    }
    let fake = |tool: &str, body: &str| {
        let path = bin.join(tool);
        fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
        let mut mode = fs::metadata(&path).unwrap().permissions();
        std::os::unix::fs::PermissionsExt::set_mode(&mut mode, 0o755);
        fs::set_permissions(&path, mode).unwrap();
    };
    fake("javac", "exit 0");
    if with_cobc {
        fake(
            "cobc",
            "for f; do if grep -q BAD \"$f\" 2>/dev/null; then echo \"finding in $f\"; exit 1; fi; done; exit 0",
        );
    }
    let sb = Sandbox { root, bin };
    sb.git(&["init", "-q"]);
    sb.git(&["add", "-A"]);
    sb.git(&["commit", "-q", "-m", "start"]);
    sb.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    Some(sb)
}

#[test]
fn a_clean_branch_lints_no_language() {
    let Some(sb) = sandbox("clean", true) else {
        return;
    };
    let (code, text) = sb.run(&[]);
    assert_eq!(code, 0, "{text}");
    assert!(
        !text.contains("lint: cobol") && !text.contains("lint: java"),
        "{text}"
    );
}

#[test]
fn a_new_file_lints_only_its_language() {
    let Some(sb) = sandbox("new-file", true) else {
        return;
    };
    fs::write(sb.root.join("cobol/b.cob"), "GOOD\n").unwrap();
    let (code, text) = sb.run(&[]);
    assert_eq!(code, 0, "{text}");
    assert!(text.contains("lint: cobol is done"), "{text}");
    assert!(!text.contains("lint: java"), "{text}");
}

#[test]
fn a_finding_exits_1_and_names_the_language() {
    let Some(sb) = sandbox("finding", true) else {
        return;
    };
    fs::write(sb.root.join("cobol/b.cob"), "BAD\n").unwrap();
    let (code, text) = sb.run(&[]);
    assert_eq!(code, 1, "{text}");
    assert!(text.contains("lint: cobol has findings"), "{text}");
}

#[test]
fn a_missing_tool_is_an_error() {
    let Some(sb) = sandbox("missing-tool", false) else {
        return;
    };
    let (code, text) = sb.run(&["cobol"]);
    assert_eq!(code, 1, "{text}");
    assert!(
        text.contains("required tool cobc is not installed"),
        "{text}"
    );
}

#[test]
fn the_excel_gate_keeps_its_strict_eslint_check() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !repo.join("tools").is_dir() {
        println!("no tools/ folder (crate file): Excel gate check skipped");
        return;
    }
    let gate = fs::read_to_string(repo.join("tools/gate.sh")).expect("tools/gate.sh is missing");
    assert!(
        gate.lines().any(|line| {
            line == "eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests"
        }),
        "the Excel gate must retain its strict ESLint command"
    );
}
