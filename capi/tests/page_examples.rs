//! Runs each C example of `docs/c-api.md` and compares its output with the block after it.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(1)
        .map(Path::to_path_buf)
        .unwrap_or_default()
}

/// Reads lines up to the closing fence and removes `indent` leading characters from each.
fn body<'a>(lines: &mut impl Iterator<Item = &'a str>, indent: usize) -> String {
    let mut s = String::new();
    for l in lines {
        if l.trim() == "```" {
            break;
        }
        s.push_str(l.get(indent..).unwrap_or(""));
        s.push('\n');
    }
    s
}

/// Returns (c source, expected text) pairs: each C block with the text block that follows it.
fn examples(page: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut lines = page.lines().peekable();
    while let Some(line) = lines.next() {
        if line.trim() != "```c" {
            continue;
        }
        let indent = line.len() - line.trim_start().len();
        let src = body(&mut lines, indent);
        // The next fence decides: only a text block makes this an example.
        while let Some(l) = lines.peek() {
            let t = l.trim();
            if t == "```text" {
                lines.next();
                let text = body(&mut lines, indent);
                if src.contains("int main") {
                    out.push((src.clone(), text));
                }
                break;
            }
            if t.starts_with("```") || t.starts_with('#') {
                break;
            }
            lines.next();
        }
    }
    out
}

#[test]
fn page_examples_print_the_text_of_the_page() {
    let root = root();
    let built = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
        .args([
            "build",
            "--release",
            "--offline",
            "--locked",
            "-p",
            "ricemath-orthopoly-capi",
        ])
        .current_dir(&root)
        .status()
        .expect("cargo build");
    assert!(built.success());
    let page = fs::read_to_string(root.join("docs/c-api.md")).expect("page");
    let list = examples(&page);
    assert!(list.len() >= 50, "found {} examples", list.len());
    let dir = root.join("target/capi/page_examples");
    fs::create_dir_all(&dir).expect("dir");
    for (i, (src, expected)) in list.iter().enumerate() {
        let c = dir.join(format!("e{i}.c"));
        let exe = dir.join(format!("e{i}"));
        fs::write(&c, src).expect("write");
        let cc = Command::new("cc")
            .args([
                "-std=c99",
                "-Wall",
                "-Wextra",
                "-Werror",
                "-pedantic",
                "-I",
                "capi/include",
            ])
            .arg(&c)
            .arg("target/release/libricemath_orthopoly_capi.a")
            .args(["-ldl", "-lpthread", "-lm", "-o"])
            .arg(&exe)
            .current_dir(&root)
            .status()
            .expect("cc");
        assert!(cc.success(), "example {i} does not compile:\n{src}");
        let run = Command::new(&exe).output().expect("run");
        let got = String::from_utf8(run.stdout).expect("utf8");
        assert_eq!(&got, expected, "example {i}:\n{src}");
    }
}
