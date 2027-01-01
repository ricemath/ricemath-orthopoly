//! Read-only compatibility pins. Regenerate intentionally with:
//! ```sh
//! nice -n 10 cargo bench --offline --locked -j 2 --bench plain_calls -- --write-pins
//! ```
//! These are compatibility observations, not independent accuracy oracle values.
mod plain_api_support;
use plain_api_support::{Rows, differences, signatures, snapshot};
use std::{fs, path::Path};

type Fallible = Result<(), Box<dyn core::error::Error>>;

#[test]
fn plain_signatures_and_result_bits_are_unchanged() -> Fallible {
    // Given pinned plain calls, when replayed, then changed or missing calls name the function.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = fs::read_to_string(root.join("tests/data/plain_api.txt"))?;
    let mut pinned = Rows::new();
    for line in text
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
    {
        let (key, value) = line.split_once('\t').ok_or("invalid pin row")?;
        assert!(
            pinned.insert(key.into(), value.into()).is_none(),
            "duplicate {key}"
        );
    }
    assert!(!pinned.is_empty(), "plain API pins are empty");
    let actual = snapshot(root)?;
    assert_eq!(differences(&pinned, &actual), Vec::<String>::new());
    Ok(())
}

#[test]
fn pin_comparison_rejects_changes_and_removals_but_allows_additions() {
    // Given a signature or bit mutation, when compared, then the diagnostic identifies it.
    for key in [
        "rust|legendre::legendre_p",
        "c|rm_orthopoly_legendre_p",
        "bits|legendre_p/f640",
    ] {
        let pinned = Rows::from([(key.into(), "original".into())]);
        let changed = Rows::from([(key.into(), "changed".into())]);
        assert_eq!(differences(&pinned, &changed), vec![key]);
        assert_eq!(differences(&pinned, &Rows::new()), vec![key]);
        let mut extended = pinned.clone();
        extended.insert("new function".into(), "new".into());
        assert_eq!(differences(&pinned, &extended), Vec::<String>::new());
    }
}

#[test]
fn uncertainty_scope_covers_public_functions() -> Fallible {
    // Given the scope page, when compared with source declarations, then each has a disposition.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let doc = fs::read_to_string(root.join("docs/uncertainty-scope.md"))?;
    for key in signatures(root)?
        .keys()
        // These modules hold uncertainty forms rather than plain functions.
        .filter(|key| {
            key.starts_with("rust|")
                && !["uncertain", "uncertain_rest", "uncertain_zernike"]
                    .iter()
                    .any(|module| key.starts_with(&format!("rust|{module}::")))
        })
    {
        let name = key.strip_prefix("rust|").ok_or("Rust key")?;
        let prefix = format!("| `{name}` | ");
        let rows: Vec<_> = doc
            .lines()
            .filter(|line| line.starts_with(&prefix))
            .collect();
        assert_eq!(rows.len(), 1, "missing or duplicate scope row: {name}");
        let disposition = rows[0].strip_prefix(&prefix).ok_or("scope row")?;
        assert!(
            disposition.starts_with("in scope |") || disposition.starts_with("out: "),
            "{name}"
        );
    }
    Ok(())
}

#[test]
fn libm_is_pinned_to_the_one_version_in_every_manifest() -> Fallible {
    // Given each Cargo.toml that names libm, when it is read, then the version is exactly =0.2.16.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let manifests = [
        "Cargo.toml",
        "capi/Cargo.toml",
        "wasm/Cargo.toml",
        "python/pyo3/Cargo.toml",
    ];
    let mut checked = 0;
    for manifest in manifests {
        let text = fs::read_to_string(root.join(manifest))?;
        for line in text
            .lines()
            .filter(|line| line.trim_start().starts_with("libm"))
        {
            assert!(
                line.contains("libm = \"=0.2.16\"")
                    || line.contains("libm = { version = \"=0.2.16\""),
                "{manifest}: libm must be pinned exactly to =0.2.16: {line}"
            );
            assert!(!line.contains("force-soft-floats"), "{manifest}: {line}");
            checked += 1;
        }
    }
    assert!(checked >= 1, "no manifest names libm");
    Ok(())
}

#[test]
fn generated_and_handwritten_uncertainty_signatures_are_inventoried() -> Fallible {
    // Given path-based and ordinary modules, when inventoried, then both retain their public names.
    let actual = signatures(Path::new(env!("CARGO_MANIFEST_DIR")))?;
    for key in [
        "rust|uncertain_rest::assoc_legendre_p_u",
        "rust|uncertain_rest::zernike_u",
        "rust|uncertain_zernike::zernike_wavefront_u",
    ] {
        assert!(actual.contains_key(key), "missing signature: {key}");
    }
    Ok(())
}
