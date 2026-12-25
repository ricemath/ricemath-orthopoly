//! Release checks of the optional uncertainty headers, the page section and the C example.
//! Each test is a Given / When / Then of the row ORTHOPOLY-UNCERTAIN-03-C-ABI-3.
#![cfg_attr(
    not(all(unix, not(target_env = "musl"))),
    allow(dead_code, unused_imports)
)]
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

mod tool_present;
#[cfg(all(unix, not(target_env = "musl")))]
use tool_present::tool_present;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn read(rel: &str) -> String {
    fs::read_to_string(root().join(rel)).unwrap_or_default()
}

fn static_lib() -> Option<PathBuf> {
    let root = root();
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
    let ok = Command::new("cargo")
        .args([
            "build",
            "--offline",
            "--locked",
            "-p",
            "ricemath-orthopoly-capi",
        ])
        .current_dir(&root)
        .status()
        .ok()?
        .success();
    if ok { find() } else { None }
}

fn scratch(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("c-release-{name}-{}", std::process::id()));
    let _ = fs::create_dir_all(&d);
    d
}

/// The text of the C block of the page that holds `needle`, and the text block after it.
fn page_block(page: &str, needle: &str) -> Option<(String, String)> {
    let mut from = page.find("```c\n")?;
    loop {
        let end = from + 5 + page.get(from + 5..)?.find("```")?;
        let code = page.get(from + 5..end)?;
        if code.contains(needle) {
            let rest = page.get(end + 3..)?;
            let t = rest.find("```text\n")? + 8;
            let e = rest.get(t..)?.find("```")?;
            return Some((code.to_string(), rest.get(t..t + e)?.to_string()));
        }
        from = end + 3 + page.get(end + 3..)?.find("```c\n")?;
    }
}

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn workflow_packs_both_headers_and_both_consumers_compile() {
    // Given the staging step, when the headers are copied as it copies them, then C99 and C++ compile.
    let w = read(".github/workflows/c-release.yml");
    for h in ["LIB_HEADER_UNCERTAIN", "LIB_HEADER_MEASURED"] {
        assert!(w.contains("cp capi/include/\"$LIB_HEADER\" "), "{h}");
        assert!(
            w.contains(&format!("grep -q \"include/${h}\" listing.txt")),
            "{h}"
        );
    }
    assert!(
        w.contains("ricemath_orthopoly_uncertain.h") && w.contains("ricemath_orthopoly_measured.h")
    );
    let pkg = scratch("pack").join("include");
    fs::create_dir_all(&pkg).expect("include");
    for h in [
        "ricemath_orthopoly.h",
        "ricemath_orthopoly_uncertain.h",
        "ricemath_orthopoly_measured.h",
    ] {
        fs::copy(root().join("capi/include").join(h), pkg.join(h)).expect("copy");
    }
    if !tool_present("cc", "--version") || !tool_present("c++", "--version") {
        return;
    }
    let src = root().join("capi/tests/packaged_headers.c");
    let c = Command::new("cc")
        .args([
            "-std=c99",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-pedantic",
            "-fsyntax-only",
            "-I",
        ])
        .arg(&pkg)
        .arg(&src)
        .output()
        .expect("cc");
    assert!(c.status.success(), "{}", String::from_utf8_lossy(&c.stderr));
    let cpp = Command::new("c++")
        .args([
            "-std=c++11",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-fsyntax-only",
            "-x",
            "c++",
            "-I",
        ])
        .arg(&pkg)
        .arg(&src)
        .output()
        .expect("c++");
    assert!(
        cpp.status.success(),
        "{}",
        String::from_utf8_lossy(&cpp.stderr)
    );
}

#[test]
fn page_has_the_plain_part_first_and_the_uncertainty_section_after_it() {
    // Given the page, when the headings are read, then the plain parts come first, then the new section.
    let page = read("docs/c-api.md");
    let pos = |h: &str| page.find(h).unwrap_or_else(|| panic!("missing {h}"));
    let order = [
        "## Install",
        "## Quick start",
        "## Prebuilt archives",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Release notes",
        "## Help",
        "## Numbers with an uncertainty",
        "## Technical notes",
    ];
    for w in order.windows(2) {
        assert!(pos(w[0]) < pos(w[1]), "{} before {}", w[0], w[1]);
    }
    let section = &page[pos("## Numbers with an uncertainty")..pos("## Technical notes")];
    for t in [
        "rm_orthopoly_gen_laguerre_l(",
        "rm_orthopoly_gen_laguerre_l_u(",
        "std_dev",
        "near_limit",
        "unavailable",
        "rm_orthopoly_note_text",
        "even when the status is 0",
        "exact",
        "ricemath_orthopoly_uncertain.h",
    ] {
        assert!(section.contains(t), "section lacks {t}");
    }
    let low = section.find("_propagate").expect("lower-level form");
    assert!(
        section[low..].find("### ").is_none(),
        "propagation form is last"
    );
    assert!(
        page.contains("Include `ricemath_orthopoly_measured.h`")
            || section.contains("ricemath_orthopoly_measured.h")
    );
}

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn page_example_is_the_example_file_and_prints_the_page_output() {
    // Given the page example, when it is compiled and run, then it prints the text block after it.
    let page = read("docs/c-api.md");
    let (code, expected) = page_block(&page, "run_pair").expect("example block");
    assert_eq!(code, read("capi/examples/uncertain_example.c"));
    if !tool_present("cc", "--version") {
        return;
    }
    let dir = scratch("example");
    let exe = dir.join("example");
    let cc = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root().join("capi/include"))
        .arg(root().join("capi/examples/uncertain_example.c"))
        .arg(static_lib().expect("static library"))
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .output()
        .expect("cc");
    assert!(
        cc.status.success(),
        "{}",
        String::from_utf8_lossy(&cc.stderr)
    );
    let run = Command::new(&exe).output().expect("run");
    let got = String::from_utf8_lossy(&run.stdout).to_string();
    assert_eq!(got, expected);
    // Then errors are told apart from warnings, and no invalid uncertainty is shown.
    assert!(got.contains("error 10") && got.contains("error 1,"));
    assert!(got.contains("[warning: near_limit"));
    assert!(got.contains("unavailable"));
    assert!(!got.contains("nan"));
}

#[cfg(unix)]
#[test]
fn page_check_script_passes() {
    // Given the repository page standard, when tools/check_pages.py runs, then it exits 0.
    if !tool_present("python3", "--version") {
        return;
    }
    let out = Command::new("python3")
        .args(["-I", "tools/check_pages.py"])
        .current_dir(root())
        .output()
        .expect("python3");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}
