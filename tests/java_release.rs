//! Java release checks: README order, plain-call statement and binding coverage.
use std::{fs, path::Path};

type Fallible = Result<(), Box<dyn core::error::Error>>;

fn read(rel: &str) -> Result<String, Box<dyn core::error::Error>> {
    Ok(fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join(rel),
    )?)
}

fn camel(name: &str) -> String {
    let mut out = String::new();
    let mut up = false;
    for c in name.chars() {
        if c == '_' {
            up = true;
        } else if up {
            out.extend(c.to_uppercase());
            up = false;
        } else {
            out.push(c);
        }
    }
    out
}

#[test]
fn readme_plain_first_then_side_by_side() -> Fallible {
    // Given the Java README, when its sections are read, then the plain example and the introduction
    // come before the uncertainty section and do not mention it, and plain calls are said not to change.
    let text = read("java/README.md")?;
    let at = text
        .find("## Measured inputs (uncertainty)")
        .ok_or("no section")?;
    let before = &text[..at];
    assert!(before.find("## Example").ok_or("no example")? < at);
    assert!(!before.to_lowercase().contains("uncertain"));
    assert!(!before.contains("Measured"));
    let after = &text[at..];
    assert!(after.contains("Plain calls do not change"));
    assert!(after.contains("Side by side"));
    assert!(after.contains("Orthopoly.legendreP(3, 0.3)"));
    assert!(after.contains("Orthopoly.legendreP(3, new Measured(0.3, 0.01))"));
    Ok(())
}

#[test]
fn every_c_propagate_has_a_java_method_and_measured_overload() -> Fallible {
    // Given the C propagate functions, when compared with Orthopoly.java, then each has a
    // Propagate method and a same-name measured overload.
    let header = read("capi/include/ricemath_orthopoly_measured.h")?
        + &read("capi/include/ricemath_orthopoly_uncertain.h")?;
    let java = read("java/src/main/java/com/ricemath/orthopoly/Orthopoly.java")?;
    let mut count = 0;
    for word in header.split(|c: char| !(c.is_alphanumeric() || c == '_')) {
        let Some(rest) = word.strip_prefix("rm_orthopoly_") else {
            continue;
        };
        let Some(base) = rest.strip_suffix("_propagate") else {
            continue;
        };
        let base = base.strip_suffix("_f32").unwrap_or(base);
        count += 1;
        let method = camel(base);
        assert!(
            java.contains(&format!(" {method}Propagate(")),
            "missing {method}Propagate"
        );
        assert!(
            java.contains(&format!("Propagated {method}("))
                || java.contains(&format!("PropagatedPair {method}(")),
            "missing measured overload {method}"
        );
    }
    assert!(count >= 18, "too few propagate functions found: {count}");
    Ok(())
}
