//! Each failure of `tools/bibliography.py --check` is proved on the small tree in
//! `tests/bibliography/sample/`. Each test copies the tree to a scratch folder under `target/`,
//! makes the tree right with `--write`, changes one thing and reads the answer of the check.

use core::sync::atomic::{AtomicUsize, Ordering};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for item in fs::read_dir(from).unwrap() {
        let item = item.unwrap();
        let target = to.join(item.file_name());
        if item.file_type().unwrap().is_dir() {
            copy(&item.path(), &target);
        } else {
            fs::copy(item.path(), target).unwrap();
        }
    }
}

fn tool(root: &Path, flag: &str) -> (bool, String) {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/bibliography.py");
    let out = Command::new("python3")
        .arg("-I")
        .arg(script)
        .arg(flag)
        .arg("--root")
        .arg(root)
        .output()
        .expect("python3 runs");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// A right sample tree in its own folder.
fn sample() -> PathBuf {
    let id = COUNTER.fetch_add(1, Ordering::SeqCst);
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(format!("bibliography-sample-{}-{id}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    copy(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/bibliography/sample"),
        &root,
    );
    let (ok, err) = tool(&root, "--write");
    assert!(ok, "write failed: {err}");
    let (ok, err) = tool(&root, "--check");
    assert!(ok, "the right sample must pass: {err}");
    root
}

fn edit(root: &Path, file: &str, change: impl Fn(&str) -> String) {
    let path = root.join(file);
    let text = fs::read_to_string(&path).unwrap();
    fs::write(path, change(&text)).unwrap();
}

/// The check fails and its message holds `needle`.
fn fails_with(root: &Path, needle: &str) {
    let (ok, err) = tool(root, "--check");
    assert!(!ok, "the check must fail; it said: {err}");
    assert!(err.contains(needle), "message must hold `{needle}`: {err}");
    let _ = fs::remove_dir_all(root);
}

#[test]
fn right_sample_passes() {
    let root = sample();
    let _ = fs::remove_dir_all(root);
}

#[test]
fn new_public_function_without_entry_fails_and_is_named() {
    let root = sample();
    edit(&root, "src/m.rs", |t| {
        format!("{t}\n/// Three.\npub fn brand_new() {{}}\n")
    });
    fails_with(&root, "brand_new");
}

#[test]
fn function_with_unread_ref_must_be_in_the_gap_list() {
    let root = sample();
    fs::write(root.join("docs/missing-citations.txt"), "").unwrap();
    fails_with(&root, "g: not complete");
}

#[test]
fn gap_name_not_in_first_gaps_fails() {
    let root = sample();
    fs::write(root.join("docs/bibliography/first-gaps.txt"), "").unwrap();
    fails_with(&root, "not in docs/bibliography/first-gaps.txt");
}

#[test]
fn complete_function_in_gap_list_fails() {
    let root = sample();
    edit(&root, "docs/missing-citations.txt", |t| {
        format!("f\twrong\n{t}")
    });
    edit(&root, "docs/bibliography/first-gaps.txt", |t| {
        format!("f\twrong\n{t}")
    });
    fails_with(&root, "f: complete");
}

#[test]
fn entry_for_a_name_not_in_src_fails() {
    let root = sample();
    edit(&root, "docs/bibliography/functions.toml", |t| {
        format!("{t}\n[\"ghost\"]\nkind = \"definition\"\nmethod = \"docs/methods/m.md#f\"\n")
    });
    fails_with(&root, "ghost");
}

#[test]
fn ref_to_unknown_work_fails() {
    let root = sample();
    edit(&root, "docs/bibliography/functions.toml", |t| {
        t.replace("read1999", "nobody1")
    });
    fails_with(&root, "nobody1");
}

#[test]
fn via_without_via_key_fails() {
    let root = sample();
    edit(&root, "docs/bibliography/functions.toml", |t| {
        t.replace("read = \"direct\"", "read = \"via\"")
    });
    fails_with(&root, "write `via`");
}

#[test]
fn direct_ref_without_locator_fails() {
    let root = sample();
    edit(&root, "docs/bibliography/functions.toml", |t| {
        t.replace("eq. 1", "missing")
    });
    fails_with(&root, "no locator");
}

#[test]
fn missing_method_heading_fails() {
    let root = sample();
    edit(&root, "docs/methods/m.md", |t| {
        t.replace("## f", "## other")
    });
    fails_with(&root, "f: `method`");
}

#[test]
fn written_file_that_differs_fails() {
    let root = sample();
    edit(&root, "src/m.rs", |t| {
        t.replace("# References", "# Sources")
    });
    fails_with(&root, "src/m.rs: differs");
}

#[test]
fn check_writes_the_made_files_and_does_not_compare_them() {
    let root = sample();
    let bib = root.join("docs/bibliography/works.bib");
    fs::write(&bib, "% hand edit\n").unwrap();
    let (ok, err) = tool(&root, "--check");
    assert!(ok, "the made files are not compared: {err}");
    assert!(!fs::read_to_string(&bib).unwrap().contains("hand edit"));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn spec_read_state_may_not_say_more_than_the_register() {
    let root = sample();
    edit(&root, "spec/m.yaml", |t| {
        t.replace("read1999", "unread2000")
    });
    fails_with(&root, "says at most none");
}
