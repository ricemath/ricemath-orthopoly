//! Identify generated exports without excluding any hand-written declaration.

use std::collections::BTreeSet;
use std::path::Path;

pub(crate) fn names() -> BTreeSet<String> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/generated");
    let mut names = BTreeSet::new();
    if !folder.is_dir() {
        return names;
    }
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ext| ext == "rs") {
            let text = std::fs::read_to_string(path).unwrap();
            names.extend(text.lines().filter_map(|line| {
                line.strip_prefix("pub fn ")
                    .and_then(|tail| tail.split_once('('))
                    .map(|(name, _)| name.to_string())
            }));
        }
    }
    names
}
