//! Checks for the undergraduate function guide; no external test dependency.

mod number_forms_support;
mod tool_present;

use tool_present::tool_present;

const GUIDE: &str = include_str!("../docs/pages/functions.md");

fn entries() -> Vec<(&'static str, &'static str)> {
    GUIDE
        .split("\n### ")
        .skip(1)
        .map(|entry| entry.split_once('\n').expect("function heading"))
        .collect()
}

fn paragraph<'a>(entry: &'a str, label: &str) -> &'a str {
    let marker = format!("**{label}:** ");
    entry
        .split_once(&marker)
        .unwrap_or_else(|| panic!("missing {label}"))
        .1
        .split("\n\n")
        .next()
        .expect("paragraph")
}

fn sentence_count(text: &str) -> usize {
    // Ignore dots in URLs and tooltip definitions when counting prose sentences.
    let mut plain = String::new();
    let mut in_tag = false;
    let mut in_url = false;
    for ch in text.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            '(' if plain.ends_with(']') => in_url = true,
            ')' if in_url => in_url = false,
            _ if !in_tag && !in_url => plain.push(ch),
            _ => {}
        }
    }
    plain.matches(". ").count() + usize::from(plain.ends_with('.'))
}

#[test]
fn explain_each_result_and_method() {
    for (name, entry) in entries() {
        let detail = paragraph(entry, "More detail");
        assert!(
            (2..=6).contains(&sentence_count(detail)),
            "{name}: {detail}"
        );
        assert!(entry.find("**In plain words:**") < entry.find("**More detail:**"));
        let method = paragraph(entry, "Method");
        for (name_of_method, article) in [
            ("three-term recurrence", "Orthogonal_polynomials"),
            ("closed formulas", "Closed-form_expression"),
            ("Newton steps", "Newton%27s_method"),
            ("Golub–Welsch", "Gaussian_quadrature"),
            ("Clenshaw", "Clenshaw_algorithm"),
            ("Stieltjes", "Orthogonal_polynomials"),
            ("Lanczos", "Lanczos_algorithm"),
        ] {
            if method.contains(name_of_method) {
                assert!(
                    detail.contains(&format!("https://en.wikipedia.org/wiki/{article}")),
                    "{name}: missing method reading link for {name_of_method}"
                );
            }
        }
        for label in [
            "In plain words",
            "Inputs",
            "Result",
            "It fails when",
            "Method",
        ] {
            assert!(entry.contains(&format!("**{label}:**")), "{name}: {label}");
        }
    }
}

#[test]
fn connect_related_functions() {
    let entries = entries();
    let anchors: Vec<_> = entries
        .iter()
        .map(|(name, _)| name.to_lowercase().replace(':', ""))
        .collect();
    for (name, entry) in &entries {
        let fits = paragraph(entry, "How it fits");
        assert!((1..=3).contains(&sentence_count(fits)), "{name}: {fits}");
        let links: Vec<_> = fits
            .split("](#")
            .skip(1)
            .map(|tail| tail.split(')').next().expect("link target"))
            .collect();
        assert!(!links.is_empty(), "{name}: related function link missing");
        for link in links {
            assert!(
                anchors.iter().any(|anchor| anchor == link),
                "{name}: broken #{link}"
            );
            assert_ne!(
                link,
                name.to_lowercase().replace(':', ""),
                "{name}: self-link only"
            );
        }
    }
}

#[test]
fn preserve_public_function_coverage() {
    // Generated forms follow their plain function in the documentation.
    let generated = number_forms_support::names();
    let lib = include_str!("../src/lib.rs");
    for block in lib.split("\npub use ").skip(1) {
        let declaration = block.split(';').next().expect("re-export declaration");
        let Some((_, names)) = declaration.split_once("::") else {
            continue;
        };
        for name in names
            .trim()
            .trim_matches(['{', '}'])
            .split(',')
            .map(str::trim)
        {
            if name.starts_with(char::is_lowercase) && !generated.contains(name) {
                assert!(
                    entries().iter().any(|(heading, _)| *heading == name),
                    "{name}"
                );
            }
        }
    }
    for name in ["Family::check", "Family::support", "Family::is_symmetric"] {
        assert!(entries().iter().any(|(heading, _)| *heading == name));
    }
}

#[test]
fn complete_guide_terminology() {
    let glossary = GUIDE
        .split_once("## Words to know\n")
        .expect("glossary")
        .1
        .split("\n## ")
        .next()
        .expect("glossary body");
    for line in glossary.lines().filter(|line| line.starts_with("- **")) {
        assert!(
            line.contains("https://en.wikipedia.org/wiki/") || line.contains("<abbr title="),
            "glossary entry lacks a reading link or hover definition: {line}"
        );
    }
    for term in [
        "orthonormal",
        "normalization",
        "implicit QL iteration",
        "Jacobi matrix",
        "Christoffel weights",
        "residual",
        "norm",
        "scratch space",
        "overflow",
    ] {
        assert!(glossary.contains(term), "unexplained term: {term}");
    }
}

#[test]
#[ignore = "requires HTTP access; the project gate is offline"]
fn reading_links_resolve_to_english_articles() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Check response metadata only: reading links are not mathematical sources.
    let script = r"
import concurrent.futures
import re
import urllib.request
from pathlib import Path
texts = [Path('docs/pages/functions.md').read_text()]
texts.extend(path.read_text() for path in Path('src').rglob('*.rs'))
text = '\n'.join(texts)
urls = set()
for match in re.finditer(r'\]\((https://en\.wikipedia\.org/wiki/)', text):
    start = match.start(1)
    depth = 1
    for end in range(start, len(text)):
        if text[end] == '(':
            depth += 1
        elif text[end] == ')':
            depth -= 1
        if depth == 0:
            urls.add(text[start:end])
            break
urls = sorted(urls)
assert urls, 'no reading links'
def check(url):
    try:
        request = urllib.request.Request(url.split('#')[0], method='HEAD',
            headers={'User-Agent': 'ricemath-orthopoly-docs-link-check/1.0'})
        with urllib.request.urlopen(request, timeout=4) as response:
            assert response.status == 200, response.status
            assert response.url.startswith('https://en.wikipedia.org/wiki/'), response.url
        return None
    except Exception as error:
        return f'{url}: {error}'
with concurrent.futures.ThreadPoolExecutor(max_workers=12) as pool:
    results = list(pool.map(check, urls))
faults = [result for result in results if result]
for fault in faults:
    print(fault)
assert not faults, f'{len(faults)} reading links failed'
print(f'{len(results)} English Wikipedia reading links: HTTP 200')
";
    let status = std::process::Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .status()
        .expect("python3 link checker");
    assert!(status.success(), "reading-link verification failed");
}

#[test]
fn introduction_is_short_and_topics_have_reading_links() {
    // Given the guide, when its opening is read, then two sentences introduce three topic lists.
    let intro = GUIDE
        .split_once("## In plain words\n")
        .expect("plain words section")
        .1;
    let opening = intro.trim_start().split("\n\n").next().expect("opening");
    assert!(
        sentence_count(opening) <= 2,
        "opening exceeds two sentences"
    );
    for label in ["What you can do with it", "Who uses it", "Main topics"] {
        let marker = format!("**{label}:**");
        let list = intro
            .split_once(&marker)
            .expect("topic group")
            .1
            .split("\n**")
            .next()
            .expect("topic list")
            .split("\n## ")
            .next()
            .expect("section boundary");
        let bullets: Vec<_> = list.lines().filter(|line| line.starts_with("- ")).collect();
        assert!(!bullets.is_empty(), "{label}: missing bullets");
        if label == "Main topics" {
            assert!(
                bullets
                    .iter()
                    .all(|line| line.contains("https://en.wikipedia.org/wiki/"))
            );
        }
    }
    assert!(GUIDE.contains("## How the parts fit together\n"));
}
