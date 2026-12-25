//! COBOL measured calls: the copybook covers every `_propagate` export and the example program checks the notes.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

mod tool_present;
use tool_present::tool_present;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

#[test]
fn copybook_lists_every_propagate_export() {
    // Given the C header, when the copybook is read, then each _propagate name has an entry.
    let header =
        fs::read_to_string(root().join("capi/include/ricemath_orthopoly_uncertain.h")).unwrap();
    let copy = fs::read_to_string(root().join("cobol/copy/rm-uncertain.cpy")).unwrap();
    let mut seen = 0;
    for word in header.split(|c: char| !(c.is_alphanumeric() || c == '_')) {
        if word.starts_with("rm_orthopoly_") && word.contains("_propagate") {
            assert!(copy.contains(&format!("\"{word}\"")), "{word}");
            seen += 1;
        }
    }
    assert_eq!(seen, 38);
}

#[test]
fn page_has_plain_first_then_side_by_side() {
    // Given the COBOL page, when read, then the text before the section never mentions uncertainty.
    let text = fs::read_to_string(root().join("cobol/README.md")).unwrap();
    let at = text.find("## Measured inputs (uncertainty)").unwrap();
    let before = text[..at].to_lowercase();
    assert!(!before.contains("uncertain") && !before.contains("measured"));
    assert!(text[at..].contains("Side by side"));
    assert!(text[at..].contains("Plain calls do not change"));
}

#[test]
fn example_checks_notes() {
    // Given cobc and the C library, when the example is built and run, then it prints the expected notes.
    if !tool_present("cobc", "--version") {
        return;
    }
    let top = root();
    let lib_status = Command::new("cargo")
        .args([
            "build",
            "--offline",
            "--locked",
            "-p",
            "ricemath-orthopoly-capi",
        ])
        .current_dir(&top)
        .status()
        .unwrap();
    assert!(lib_status.success());
    let lib = top.join("target/debug/libricemath_orthopoly_capi.a");
    let dir = std::env::temp_dir().join(format!("rm_cobol_u_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let exe = dir.join("uncertain");
    let build = Command::new("cobc")
        .args(["-x", "-free", "-static", "-I"])
        .arg(top.join("cobol/copy"))
        .arg("-o")
        .arg(&exe)
        .arg(top.join("cobol/examples/uncertain.cob"))
        .arg(&lib)
        .args(["-lm", "-lpthread", "-ldl"])
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    let run = Command::new(&exe).output().unwrap();
    assert!(run.status.success());
    let got: Vec<String> = String::from_utf8_lossy(&run.stdout)
        .lines()
        .map(|l| l.trim_end().to_string())
        .collect();
    let want: Vec<String> = fs::read_to_string(top.join("cobol/examples/uncertain.out"))
        .unwrap()
        .lines()
        .map(String::from)
        .collect();
    assert_eq!(got, want);
    let _ = fs::remove_dir_all(&dir);
}
