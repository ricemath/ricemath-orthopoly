//! Python and R pages: plain usage first, then a separate uncertainty section with both forms.

use std::fs;

fn page(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn pages_introduce_plain_calls_first() {
    // Given each page, when its sections are read, then the text before the uncertainty section never
    // mentions uncertainty and the section shows both calls side by side and says plain calls do not change.
    for path in ["python/README.md", "r/README.md"] {
        let text = page(path);
        let at = text
            .find("## Measured inputs (uncertainty)")
            .unwrap_or_else(|| panic!("{path}: no section"));
        let intro = text.find("## Functions").unwrap_or(at).min(at);
        let before = text[..intro].to_lowercase();
        assert!(!before.contains("uncertain"), "{path}");
        assert!(!before.contains("measured"), "{path}");
        let after = &text[at..];
        assert!(after.contains("Side by side"), "{path}");
        assert!(after.contains("Plain calls do not change"), "{path}");
        assert!(
            after.contains("plain <-") || after.contains("plain = "),
            "{path}"
        );
        assert!(
            after.contains("measured <-") || after.contains("measured = "),
            "{path}"
        );
    }
}
