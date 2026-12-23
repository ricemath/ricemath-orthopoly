//! Checks for the undergraduate function guide; no external test dependency.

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
        assert!((2..=6).contains(&sentence_count(detail)), "{name}: {detail}");
        assert!(entry.find("**In plain words:**") < entry.find("**More detail:**"));
        for label in ["In plain words", "Inputs", "Result", "It fails when", "Method"] {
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
        let links: Vec<_> = fits.split("](#").skip(1)
            .map(|tail| tail.split(')').next().expect("link target"))
            .collect();
        assert!(!links.is_empty(), "{name}: related function link missing");
        for link in links {
            assert!(anchors.iter().any(|anchor| anchor == link), "{name}: broken #{link}");
            assert_ne!(link, name.to_lowercase().replace(':', ""), "{name}: self-link only");
        }
    }
}

#[test]
fn preserve_public_function_coverage() {
    let lib = include_str!("../src/lib.rs");
    for block in lib.split("\npub use ").skip(1) {
        let declaration = block.split(';').next().expect("re-export declaration");
        let Some((_, names)) = declaration.split_once("::") else { continue };
        for name in names.trim().trim_matches(['{', '}']).split(',').map(str::trim) {
            if name.starts_with(char::is_lowercase) {
                assert!(entries().iter().any(|(heading, _)| *heading == name), "{name}");
            }
        }
    }
    for name in ["Family::check", "Family::support", "Family::is_symmetric"] {
        assert!(entries().iter().any(|(heading, _)| *heading == name));
    }
}
