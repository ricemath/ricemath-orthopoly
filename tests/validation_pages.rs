#![doc = "Check validation pages against the specs, fixture rows, public API, and report."]

mod number_forms_support;

use std::{collections::BTreeSet, fs, path::PathBuf};

fn root(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(path)
}

fn read(path: &str) -> String {
    fs::read_to_string(root(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn files(dir: &str) -> Vec<String> {
    let mut paths: Vec<_> = fs::read_dir(root(dir))
        .unwrap_or_else(|e| panic!("{dir}: {e}"))
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    paths.sort();
    paths
}

// These scanners cover the scalar, inline-list, and block forms used by the specs.
fn scalar(value: &str) -> &str {
    value.trim().trim_matches('"')
}

fn field<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.lines().find_map(|line| {
        let (k, v) = line.trim().trim_start_matches("- ").split_once(':')?;
        (k == key).then(|| scalar(v))
    })
}

fn required<'a>(text: &'a str, key: &str) -> &'a str {
    field(text, key).unwrap_or_else(|| panic!("missing spec field {key}"))
}

fn functions(spec: &str) -> Vec<&str> {
    required(spec, "functions")
        .trim_matches(['[', ']'])
        .split(',')
        .map(str::trim)
        .collect()
}

fn specs() -> Vec<String> {
    let names: Vec<_> = files("spec")
        .into_iter()
        .filter(|n| {
            std::path::Path::new(n)
                .extension()
                .is_some_and(|ext| ext == "yaml")
        })
        .collect();
    assert!(!names.is_empty(), "no specs found");
    names
        .into_iter()
        .map(|n| read(&format!("spec/{n}")))
        // The module `assoc_legendre` has no root re-export and no f32 twin fixture yet; its
        // validation is in tests/assoc_legendre.rs. The binding task adds its page.
        .filter(|spec| field(spec, "module") != Some("assoc_legendre"))
        // Same for `zernike`: its validation is in tests/zernike.rs; the binding task adds a page.
        .filter(|spec| field(spec, "module") != Some("zernike"))
        .collect()
}

fn page_path(spec: &str) -> String {
    format!("docs/validation/{}.md", required(spec, "name"))
}

fn page(spec: &str) -> String {
    read(&page_path(spec))
}

fn section<'a>(text: &'a str, heading: &str) -> &'a str {
    text.split_once(heading)
        .unwrap_or_else(|| panic!("missing section {heading}"))
        .1
        .split("\n## ")
        .next()
        .unwrap()
}

fn table(spec: &str) -> Vec<Vec<String>> {
    let path = page_path(spec);
    let text = page(spec);
    let mut rows: Vec<Vec<String>> = Vec::new();
    for line in section(&text, "## Fixture rows\n").lines() {
        if !line.starts_with('|') {
            continue;
        }
        let cells: Vec<_> = line.trim_matches('|').split('|').map(str::trim).collect();
        assert_eq!(cells.len(), 5, "{path}: malformed table row {line}");
        if cells[0] == "function" || cells[0].starts_with('-') {
            continue;
        }
        rows.push(cells.into_iter().map(str::to_string).collect());
    }
    let expected: BTreeSet<_> = functions(spec)
        .into_iter()
        .flat_map(|f| [format!("{f} f64"), format!("{f} f32")])
        .collect();
    let actual: BTreeSet<_> = rows.iter().map(|r| format!("{} {}", r[0], r[1])).collect();
    assert_eq!(actual, expected, "{path}: function/type table coverage");
    assert_eq!(rows.len(), expected.len(), "{path}: duplicate table rows");
    rows
}

#[test]
fn every_spec_has_a_page() {
    for spec in specs() {
        let path = page_path(&spec);
        let text = page(&spec);
        assert_eq!(
            text.lines().next(),
            Some(format!("# {}", required(&spec, "name")).as_str()),
            "{path}"
        );
        let actual: Vec<_> = text
            .lines()
            .filter_map(|l| l.strip_prefix("Function: "))
            .collect();
        assert_eq!(actual, functions(&spec), "{path}: Function lines");
        let mut previous = 0;
        for heading in [
            "## Sources",
            "## Validation routes",
            "## Fixture rows",
            "## Limits",
        ] {
            let position = text
                .find(heading)
                .unwrap_or_else(|| panic!("{path}: missing {heading}"));
            assert!(position > previous, "{path}: section order");
            previous = position;
        }
        let signatures: Vec<_> = spec
            .lines()
            .skip_while(|l| *l != "signatures: |")
            .skip(1)
            .take_while(|l| l.starts_with("  "))
            .map(|l| &l[2..])
            .collect();
        assert!(!signatures.is_empty(), "{path}: no signatures");
        assert!(
            text.contains(&format!("```rust\n{}\n```", signatures.join("\n"))),
            "{path}: signatures"
        );
        for key in ["summary", "formula", "range_note"] {
            assert!(text.contains(required(&spec, key)), "{path}: {key}");
        }
        assert!(
            section(&text, "## Limits\n")
                .contains(field(&spec, "known_limits").unwrap_or("None stated in the spec.")),
            "{path}: limits"
        );
    }
}

#[test]
fn every_public_function_has_a_page() {
    // Generated forms follow their plain function in the documentation.
    let generated = number_forms_support::names();
    let lib = read("src/lib.rs");
    let mut public = BTreeSet::new();
    for statement in lib.split("pub use ").skip(1) {
        let statement = statement.split(';').next().unwrap();
        let names = if let Some((_, names)) = statement.split_once('{') {
            names.trim_end_matches('}')
        } else {
            statement.rsplit("::").next().unwrap()
        };
        for name in names.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            // The uncertain forms are described in docs/pages/functions.md.
            let uncertain = (name.ends_with("_u")
                && !matches!(name, "chebyshev_u" | "gauss_chebyshev_u"))
                || name.ends_with("_propagate");
            if name.starts_with(char::is_lowercase) && !uncertain && !generated.contains(name) {
                public.insert(name.to_string());
            }
        }
    }
    assert!(!public.is_empty(), "no public functions found");
    let mut documented = BTreeSet::new();
    for file in files("docs/validation") {
        for name in read(&format!("docs/validation/{file}"))
            .lines()
            .filter_map(|l| l.strip_prefix("Function: "))
        {
            assert!(
                documented.insert(name.to_string()),
                "{file}: duplicate Function: {name}"
            );
        }
    }
    assert_eq!(
        documented, public,
        "validation pages versus public re-exports"
    );
}

#[test]
fn sources_match_specs() {
    for spec in specs() {
        let text = page(&spec);
        let sources = section(&text, "## Sources\n");
        let citations = spec
            .split_once("citations:\n")
            .unwrap()
            .1
            .split("\nvalidation:")
            .next()
            .unwrap();
        let expected: Vec<_> = citations
            .split("  - source: ")
            .skip(1)
            .map(|c| {
                let source = scalar(c.lines().next().unwrap());
                format!(
                    "- source: {source}; locator: {}; read: {}",
                    field(c, "locator").unwrap_or("missing"),
                    required(c, "read")
                )
            })
            .collect();
        let actual: Vec<_> = sources.lines().filter(|l| l.starts_with("- ")).collect();
        assert_eq!(actual, expected, "{}: sources", page_path(&spec));
    }
}

#[test]
fn routes_match_specs() {
    for spec in specs() {
        let text = page(&spec);
        let expected: Vec<_> = spec
            .split("  - route: ")
            .skip(1)
            .map(|r| {
                format!(
                    "- Route {}: {} (test: {})",
                    r.lines().next().unwrap().trim(),
                    required(r, "what"),
                    required(r, "test")
                )
            })
            .collect();
        let actual: Vec<_> = section(&text, "## Validation routes\n")
            .lines()
            .filter(|l| l.starts_with("- Route "))
            .collect();
        assert_eq!(actual, expected, "{}: routes", page_path(&spec));
        assert_eq!(
            text.lines().filter(|l| l.starts_with("- Route ")).count(),
            expected.len(),
            "{}: extra route",
            page_path(&spec)
        );
    }
}

#[test]
fn row_counts_match_fixtures() {
    for spec in specs() {
        let (base, key) = required(&spec, "fixture").split_once(' ').unwrap();
        for row in table(&spec) {
            let at = format!("{}: {} {}", page_path(&spec), row[0], row[1]);
            let file = if row[1] == "f32" {
                base.replace(".tsv", "_f32.tsv")
            } else {
                base.to_string()
            };
            assert_eq!(row[2], file, "{at}: fixture file");
            let data = read(&format!("tests/fixtures/{file}"));
            let count = data
                .lines()
                .filter(|l| !l.starts_with('#') && !l.is_empty())
                .skip(1)
                .filter(|l| key == "all" || l.split('\t').next() == Some(key))
                .count();
            assert!(count > 0, "{at}: no fixture rows for {key}");
            assert_eq!(row[3], count.to_string(), "{at}: fixture rows");
        }
    }
}

// Report objects are flat, with string identifiers and numeric metrics. Preserve
// numeric tokens verbatim: parsing as floats would hide changes in report spelling.
fn report_values(report: &str, routine: &str, ty: &str) -> String {
    let mut matches = Vec::new();
    for object in report.split('{').skip(1) {
        let body = object.split('}').next().unwrap();
        let pairs: Vec<_> = body
            .split(',')
            .map(|pair| {
                let (key, value) = pair.split_once(':').expect("report key/value");
                (scalar(key), value.trim())
            })
            .collect();
        if pairs
            .iter()
            .any(|(k, v)| *k == "routine" && scalar(v) == routine)
            && pairs.iter().any(|(k, v)| *k == "type" && scalar(v) == ty)
        {
            matches.push(
                pairs
                    .iter()
                    .filter(|(k, _)| !["routine", "type"].contains(k))
                    .map(|(k, v)| format!("{k}={v}"))
                    .collect::<Vec<_>>()
                    .join(", "),
            );
        }
    }
    assert!(matches.len() <= 1, "duplicate report entry: {routine} {ty}");
    matches
        .pop()
        .unwrap_or_else(|| "no report entry".to_string())
}

#[test]
fn report_values_match() {
    let report = read("docs/validation-report.json");
    for spec in specs() {
        for row in table(&spec) {
            assert_eq!(
                row[4],
                report_values(&report, &row[0], &row[1]),
                "{}: {} {} report values",
                page_path(&spec),
                row[0],
                row[1]
            );
        }
    }
}

#[test]
fn no_page_without_spec() {
    let expected: BTreeSet<_> = specs()
        .iter()
        .map(|s| format!("{}.md", required(s, "name")))
        .collect();
    let actual: BTreeSet<_> = files("docs/validation").into_iter().collect();
    assert_eq!(actual, expected, "validation directory versus specs");
    for file in actual {
        assert!(
            root(&format!("docs/validation/{file}")).is_file(),
            "{file}: not a page file"
        );
    }
}
