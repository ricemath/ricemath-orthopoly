# Source register of the public functions

Every public function shows where its method comes from and how it works inside. The register is
three kinds of file; `python3 -I tools/bibliography.py --check` (a step of `tools/gate.sh`) checks
them, `--write` makes the generated files.

## Files you write

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind` (paper,
  book, standard, report, dataset, web, code), `authors` (list), `title`, `year`, and when they exist
  `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`. `checked` says where the
  publication data were checked and the date, or `"no"`. A Crossref check proves the publication data,
  not that the work was read.
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`.
  - `kind`: `published` (a correlation or standard), `textbook`, `derived` (this repository derives it),
    `definition` (a definition or simple helper), `algorithm`, `constants`, or `same-as` (a bulk, `_u`,
    `_into` or typed form; `of` = the plain function; no refs).
  - `method` = `docs/methods/<module>.md#<heading>`; the heading must exist (not for same-as).
  - `refs`: a list of `{work, locator, read, via, role}`. `read` is `direct`, `via` (then `via` = the key of
    the work that was read) or `none`. `role` is `formula`, `algorithm`, `constants`, `range` or `see-also`.
    A work that nobody read has `read = "none"` and `locator = "missing"`.
  - `note`: a difference between a given fact and the code, or a limit of the source.
- `docs/methods/<module>.md`: a section for each function that is not same-as: what it calculates, the
  equation with symbols and units, the steps the code does (branches, series, iteration, stop rule), the
  valid range and errors, and the derivation or the source.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete.
- `first-gaps.txt`: the gap names at the start. It only gets shorter.

## When a function is complete

- `definition`: its section exists. `derived`: its section holds a line that starts with
  `Derivation (complete):` with the derivation from stated starting equations.
- Any other kind: at least one ref that is not `see-also`, has a locator, and has `read` = `direct` or `via`.
- `same-as`: the function named in `of` is complete.

A fitted coefficient cannot be derived. A paid standard is not a source (`AGENTS.md`, section 1): a function
whose only named source is such a standard stays in the gap list with the reason "only a paid standard;
closed by the owner's decision of 2026-12-25", and its code gets a comment with the same words.

## What `--check` fails on (with the name and what to write)

A public function with no entry and not in the gap list; a complete function in the gap list; an incomplete
function not in the gap list; a gap name not in `first-gaps.txt`; a name that does not exist in `src/`; a
ref to a work that is not in `works.toml`; a missing `via` or heading; a direct or via ref with no locator; a
spec citation with `work: <key>` whose `read` says more than the register; a generated file that differs from
what `--write` gives. The tests are in `tests/bibliography_check.rs` and use `tests/bibliography/sample/`.

## Files `--write` makes

`works.bib`, `docs/pages/bibliography.md`, the `# References` part of the rustdoc of each registered
function, a `**Sources:**` line for each registered function in `docs/pages/functions.md`, and the Sources
line of `README.md` (between the `bibliography` markers). Do not edit them by hand.
