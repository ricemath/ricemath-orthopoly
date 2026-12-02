//! Format and coverage checks for the measured batch benchmark document.
use std::{fs, path::Path};

const COMMAND: &str = "cargo bench --offline --locked --bench batch -- --write docs/benchmarks.md --note \"$(rustc -V)\"";
const HEADER: &str = "| routine | type | lanes | scalar loop ns/lane | batch scalar kernel ns/lane | batch SIMD kernel ns/lane | SIMD speed-up |";

#[test]
fn measured_document_covers_every_problem() -> Result<(), Box<dyn core::error::Error>> {
    // Given the generated document, when parsed, then all twelve problems have positive measurements.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let doc = fs::read_to_string(root.join("docs/benchmarks.md"))?;
    assert!(doc.starts_with("# Benchmarks of the batch API\n"));
    assert!(doc.contains(COMMAND));
    assert!(doc.lines().any(|line| line.starts_with("Machine: ")));
    assert!(doc.lines().any(|line| line == HEADER));
    let rows: Vec<Vec<&str>> = doc
        .lines()
        .filter(|line| line.starts_with("| ") && *line != HEADER)
        .map(|line| line.trim_matches('|').split('|').map(str::trim).collect())
        .collect();
    assert_eq!(rows.len(), 12);
    for routine in ["Legendre", "Jacobi", "Chebyshev series"] {
        for ty in ["f64", "f32"] {
            for lanes in ["1000", "100000"] {
                let matching: Vec<_> = rows
                    .iter()
                    .filter(|row| {
                        row.first() == Some(&routine)
                            && row.get(1) == Some(&ty)
                            && row.get(2) == Some(&lanes)
                    })
                    .collect();
                assert_eq!(matching.len(), 1, "{routine} {ty} {lanes}");
                let row = matching.first().ok_or("missing row")?;
                assert_eq!(row.len(), 7);
                for value in row.iter().skip(3) {
                    let number: f64 = value.parse()?;
                    assert!(number.is_finite() && number > 0.0);
                }
            }
        }
    }
    Ok(())
}

#[test]
fn harness_names_batch_api_and_kernel_override() -> Result<(), Box<dyn core::error::Error>> {
    // Given the harness source, when inspected, then it names the batch API and process override.
    let source =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("benches/batch.rs"))?;
    for name in [
        "eval_batch",
        "chebyshev_series_batch",
        "legendre_series_batch",
        "RICEMATH_ORTHOPOLY_BATCH_KERNEL",
    ] {
        assert!(source.contains(name), "{name}");
    }
    Ok(())
}
