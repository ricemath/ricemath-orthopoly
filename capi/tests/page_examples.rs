//! The C blocks of docs/c-api.md run and print what the page shows.
#![cfg_attr(
    not(all(unix, not(target_env = "musl"))),
    allow(dead_code, unused_imports)
)]
use std::path::{Path, PathBuf};
use std::process::Command;

mod tool_present;
#[cfg(all(unix, not(target_env = "musl")))]
use tool_present::tool_present;

fn root() -> Option<PathBuf> {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map(Path::to_path_buf)
}

/// Find the static library; build it when the test run did not.
fn static_lib() -> Option<PathBuf> {
    let root = root()?;
    let find = || {
        ["release", "debug"]
            .iter()
            .map(|p| {
                root.join("target")
                    .join(p)
                    .join("libricemath_orthopoly_capi.a")
            })
            .find(|p| p.exists())
    };
    if let Some(p) = find() {
        return Some(p);
    }
    let status = Command::new("cargo")
        .args([
            "build",
            "--offline",
            "--locked",
            "-p",
            "ricemath-orthopoly-capi",
        ])
        .current_dir(&root)
        .status()
        .ok()?;
    if !status.success() {
        return None;
    }
    find()
}

/// Pairs of (code block, text block that follows it) in the page.
fn pairs(page: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut lines = page.lines().peekable();
    let mut code: Option<String> = None;
    while let Some(line) = lines.next() {
        let kind = line.strip_prefix("```").map(str::to_owned);
        let Some(kind) = kind else { continue };
        let mut body = String::new();
        for l in lines.by_ref() {
            if l == "```" {
                break;
            }
            body.push_str(l);
            body.push('\n');
        }
        match kind.as_str() {
            "c" => code = Some(body),
            "text" => {
                if let Some(c) = code.take() {
                    out.push((c, body));
                }
            }
            _ => code = None,
        }
    }
    out
}

fn program(code: &str) -> String {
    if code.contains("int main") {
        return code.to_string();
    }
    let mut src =
        String::from("#include \"ricemath_orthopoly.h\"\n#include <stdio.h>\n\nint main(void) {\n");
    for l in code.lines() {
        if !l.is_empty() {
            src.push_str("    ");
            src.push_str(l);
        }
        src.push('\n');
    }
    src.push_str("    return 0;\n}\n");
    src
}

#[test]
#[cfg(all(unix, not(target_env = "musl")))]
fn each_c_block_prints_the_text_block_after_it() {
    if !tool_present("cc", "--version") {
        return;
    }
    // Given the C blocks of docs/c-api.md, when each is compiled and run, then its output is the next text block.
    let root = root().expect("root");
    let page = std::fs::read_to_string(root.join("docs/c-api.md")).expect("page");
    let lib = static_lib().expect("static library");
    let dir = std::env::temp_dir().join(format!("c-api-page-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("dir");
    let blocks = pairs(&page);
    assert!(blocks.len() >= 48, "{} blocks", blocks.len());
    for (i, (code, expected)) in blocks.iter().enumerate() {
        let src = dir.join(format!("p{i}.c"));
        let exe = dir.join(format!("p{i}"));
        std::fs::write(&src, program(code)).expect("write");
        let cc = Command::new("cc")
            .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
            .arg(root.join("capi/include"))
            .arg(&src)
            .arg(&lib)
            .args(["-ldl", "-lpthread", "-lm", "-o"])
            .arg(&exe)
            .output()
            .expect("cc");
        assert!(
            cc.status.success(),
            "block {i}: {}",
            String::from_utf8_lossy(&cc.stderr)
        );
        let run = Command::new(&exe).output().expect("run");
        assert_eq!(
            String::from_utf8_lossy(&run.stdout),
            *expected,
            "block {i}:\n{code}"
        );
    }
}

#[test]
fn page_has_a_section_for_each_function_of_the_header() {
    // Given the header, when each rm_orthopoly_ function is searched, then the page has its section.
    let root = root().expect("root");
    let page = std::fs::read_to_string(root.join("docs/c-api.md")).expect("page");
    let header =
        std::fs::read_to_string(root.join("capi/include/ricemath_orthopoly.h")).expect("header");
    let mut count = 0;
    for l in header.lines() {
        let Some(rest) = l.split("rm_orthopoly_").nth(1) else {
            continue;
        };
        let name: String = rest
            .chars()
            .take_while(|c| c.is_ascii_lowercase() || *c == '_' || c.is_ascii_digit())
            .collect();
        if !l.contains('(')
            || name.ends_with("_f32")
            || name.is_empty()
            || l.trim_start().starts_with("//")
        {
            continue;
        }
        if ["status_name", "version", "max_order", "error"].contains(&name.as_str()) {
            continue;
        }
        count += 1;
        assert!(page.contains(&format!("### `{name}`")), "{name}");
    }
    assert!(count >= 45, "{count}");
}
