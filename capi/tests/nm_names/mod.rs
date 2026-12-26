//! Shared helper: the defined global names that `nm` prints for a library.
//!
//! Linux `nm` prints `address type name`; the macOS (Apple) form prints the same with one extra
//! leading `_` on each name. The helper reads the listing also after an error exit, because the
//! `nm` of Xcode can print every symbol of this crate and still end with an error for members of
//! the Rust standard library.

/// The defined global names of a listing. A line counts when its second word is one upper-case
/// symbol type other than `U` (undefined); the name is the last word of the line. One leading `_`
/// is removed only when `apple` is true.
pub(crate) fn defined_globals(listing: &str, apple: bool) -> Vec<String> {
    let mut names = Vec::new();
    for line in listing.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        let Some((&raw, head)) = words.split_last() else {
            continue;
        };
        let Some(&kind) = head.last() else {
            continue;
        };
        // An address and a type come before the name.
        let is_defined_global = head.len() >= 2
            && kind.len() == 1
            && kind.chars().all(|c| c.is_ascii_uppercase())
            && kind != "U";
        if !is_defined_global {
            continue;
        }
        let name = match raw.strip_prefix('_') {
            Some(rest) if apple => rest,
            _ => raw,
        };
        names.push(name.to_string());
    }
    names
}

/// Runs `nm -g` on `lib` and returns its defined global names. The exit status is not checked:
/// the stdout listing is what counts.
#[cfg(unix)]
pub(crate) fn nm_defined_globals(lib: &std::path::Path) -> std::io::Result<Vec<String>> {
    let out = std::process::Command::new("nm")
        .arg("-g")
        .arg(lib)
        .output()?;
    let listing = String::from_utf8_lossy(&out.stdout).into_owned();
    let names = defined_globals(&listing, cfg!(target_vendor = "apple"));
    if names.is_empty() {
        let err = String::from_utf8_lossy(&out.stderr).into_owned();
        return Err(std::io::Error::other(format!(
            "nm -g listed no defined globals for {} (exit {}): {}",
            lib.display(),
            out.status,
            err.trim()
        )));
    }
    Ok(names)
}
