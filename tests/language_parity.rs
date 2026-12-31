//! Per-language gap lists shrink independently and retain strict coverage checks.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const HEADER: &str =
    "# Functions of the C header that this language does not have yet. Write them; add no line.\n";

fn tree(name: &str) -> Option<PathBuf> {
    let tool = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/check_language_functions.py");
    assert!(tool.is_file() || !Path::new(env!("CARGO_MANIFEST_DIR")).join(".git").exists());
    if !tool.is_file() {
        return None;
    }
    let root = std::env::temp_dir().join(format!("rm_language_gaps_{name}_{}", std::process::id()));
    fs::create_dir_all(root.join("tools")).unwrap();
    fs::copy(tool, root.join("tools/check_language_functions.py")).unwrap();
    put(
        &root,
        "capi/include/sample.h",
        "void rm_alpha(void); void rm_beta(void); void rm_gamma(void);",
    );
    put(&root, "python/library.py", "gamma");
    put(&root, "go/library.go", "gamma");
    Some(root)
}

fn put(root: &Path, name: &str, text: &str) {
    let path = root.join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn run(root: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/check_language_functions.py"))
        .args(args)
        .output()
        .unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&[out.stdout, out.stderr].concat()).into_owned(),
    )
}

#[test]
fn shared_functions_get_separate_sorted_files() {
    let Some(root) = tree("separate") else {
        return;
    };
    assert!(run(&root, &["--write"]).0);
    for language in ["python", "go"] {
        assert_eq!(
            fs::read_to_string(root.join(format!("tools/language_gaps/{language}.txt"))).unwrap(),
            format!("{HEADER}alpha\nbeta\n")
        );
    }
    assert!(run(&root, &[]).0);
    put(&root, "tools/language_gaps/ada.txt", HEADER);
    assert!(run(&root, &["--write"]).0);
    assert!(!root.join("tools/language_gaps/ada.txt").exists());
    assert!(!root.join("tools/language_gaps.txt").exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn implemented_function_changes_only_its_language_and_empty_files_disappear() {
    let Some(root) = tree("shrink") else {
        return;
    };
    assert!(run(&root, &["--write"]).0);
    let other = root.join("tools/language_gaps/go.txt");
    let bytes = fs::read(&other).unwrap();
    let modified = fs::metadata(&other).unwrap().modified().unwrap();
    put(&root, "python/library.py", "alpha gamma");
    let (ok, text) = run(&root, &[]);
    assert!(
        !ok && text.contains("python: alpha is there: run --write"),
        "{text}"
    );
    assert!(run(&root, &["--write"]).0);
    assert_eq!(
        fs::read_to_string(root.join("tools/language_gaps/python.txt")).unwrap(),
        format!("{HEADER}beta\n")
    );
    assert_eq!(fs::read(&other).unwrap(), bytes);
    assert_eq!(fs::metadata(&other).unwrap().modified().unwrap(), modified);
    put(&root, "python/library.py", "alpha beta gamma");
    assert!(run(&root, &["--write"]).0);
    assert!(!root.join("tools/language_gaps/python.txt").exists());
    assert_eq!(fs::read(&other).unwrap(), bytes);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn write_never_adds_a_gap_or_recreates_a_completed_language() {
    let Some(root) = tree("no_add") else {
        return;
    };
    assert!(run(&root, &["--write"]).0);
    put(&root, "python/library.py", "alpha beta gamma");
    assert!(run(&root, &["--write"]).0);
    put(&root, "python/library.py", "gamma");
    put(&root, "go/library.go", "");
    let other = fs::read(root.join("tools/language_gaps/go.txt")).unwrap();
    let (ok, text) = run(&root, &["--write"]);
    assert!(
        !ok && text.contains("python: alpha is absent") && text.contains("go: gamma is absent"),
        "{text}"
    );
    assert!(!root.join("tools/language_gaps/python.txt").exists());
    assert_eq!(
        fs::read(root.join("tools/language_gaps/go.txt")).unwrap(),
        other
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn rejects_unknown_filenames_and_legacy_list_before_writing() {
    let Some(root) = tree("invalid") else {
        return;
    };
    assert!(run(&root, &["--write"]).0);
    let original = fs::read(root.join("tools/language_gaps/python.txt")).unwrap();
    for name in ["unknown.txt", "python.csv"] {
        put(&root, &format!("tools/language_gaps/{name}"), "alpha\n");
        let (ok, text) = run(&root, &["--write"]);
        assert!(!ok && text.contains(name), "{text}");
        fs::remove_file(root.join(format!("tools/language_gaps/{name}"))).unwrap();
    }
    put(&root, "tools/language_gaps.txt", "alpha: python\n");
    for args in [&[][..], &["--write"][..]] {
        let (ok, text) = run(&root, args);
        assert!(
            !ok && text.contains("git rm tools/language_gaps.txt")
                && text.contains("python3 -I tools/check_language_functions.py --write"),
            "{text}"
        );
    }
    assert_eq!(
        fs::read(root.join("tools/language_gaps/python.txt")).unwrap(),
        original
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn exception_checks_stay_strict() {
    let Some(root) = tree("exceptions") else {
        return;
    };
    assert!(run(&root, &["--write"]).0);
    put(
        &root,
        "docs/language-coverage.md",
        "| python | alpha | later |\n| go | gamma | unsupported type |\n",
    );
    let (ok, text) = run(&root, &[]);
    assert!(
        !ok && text.contains("this is no reason: later")
            && text.contains("the exception is not necessary"),
        "{text}"
    );
    fs::remove_dir_all(root).unwrap();
}

fn git(root: &Path, args: &[&str]) {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args([
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.hooksPath=/dev/null",
        ])
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn different_languages_remove_same_function_and_merge_without_conflict() {
    let Some(root) = tree("merge") else {
        return;
    };
    if Command::new("git").arg("--version").output().is_err() {
        fs::remove_dir_all(root).unwrap();
        return;
    }
    assert!(run(&root, &["--write"]).0);
    git(&root, &["init", "-q"]);
    git(&root, &["add", "."]);
    git(&root, &["commit", "-qm", "Initial gaps"]);
    git(&root, &["checkout", "-qb", "first"]);
    put(&root, "python/library.py", "alpha gamma");
    assert!(run(&root, &["--write"]).0);
    git(&root, &["add", "."]);
    git(&root, &["commit", "-qm", "Complete first language"]);
    git(&root, &["checkout", "-qb", "second", "HEAD~1"]);
    put(&root, "go/library.go", "alpha gamma");
    assert!(run(&root, &["--write"]).0);
    git(&root, &["add", "."]);
    git(&root, &["commit", "-qm", "Complete second language"]);
    git(&root, &["merge", "--no-edit", "first"]);
    assert!(run(&root, &[]).0);
    for language in ["python", "go"] {
        assert_eq!(
            fs::read_to_string(root.join(format!("tools/language_gaps/{language}.txt"))).unwrap(),
            format!("{HEADER}beta\n")
        );
    }
    fs::remove_dir_all(root).unwrap();
}
