//! Public documentation contracts, checked without loading a network resource.

use std::fs;
use std::path::Path;

fn check_source(path: &Path, count: &mut usize) {
    let source = fs::read_to_string(path).expect("Rust source");
    let mut docs = Vec::new();
    let mut in_float = false;
    for line in source.lines() {
        let line = line.trim();
        if line == "#[cfg(test)]" {
            break;
        }
        if line.starts_with("pub trait Float:") {
            in_float = true;
        }
        if let Some(doc) = line.strip_prefix("///") {
            docs.push(doc.trim());
            continue;
        }
        if line.starts_with('#') {
            continue;
        }
        if line.starts_with("pub fn ")
            || line.starts_with("pub const fn ")
            || (in_float && line.starts_with("fn "))
        {
            *count += 1;
            let context = format!("{}: {line}", path.display());
            let opening = docs.split(|line| line.is_empty()).next().expect("opening");
            assert!(!opening.is_empty(), "{context}: explain the result");
            assert!(
                opening
                    .iter()
                    .any(|line| line.contains("Use ") || line.contains("use ")),
                "{context}: explain when to use it"
            );
            let doc = docs.join("\n");
            let fits = doc
                .split_once("# How it fits\n")
                .or_else(|| doc.split_once("# See also\n"))
                .unwrap_or_else(|| panic!("{context}: missing related calls"))
                .1
                .split("\n# ")
                .next()
                .expect("relationship paragraph");
            assert!(fits.contains("[`"), "{context}: link a related call");
        }
        docs.clear();
        if in_float && line == "}" {
            in_float = false;
        }
    }
}

fn visit(path: &Path, count: &mut usize) {
    for entry in fs::read_dir(path).expect("source directory") {
        let path = entry.expect("source entry").path();
        // Generated forms inherit the documentation of their plain functions.
        if path.file_name().is_some_and(|name| name == "generated") {
            continue;
        }
        if path.is_dir() {
            visit(&path, count);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            check_source(&path, count);
        }
    }
}

#[test]
fn every_public_function_explains_use_and_related_calls() {
    // Given the public function inventory, when rustdoc is read, then it explains use and links related calls.
    let mut count = 0;
    visit(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut count,
    );
    assert!(
        count >= 70,
        "the inventory must include batch and Float methods"
    );
}
