//! Fast checks of oracle sampling and output guards, without oracle dependencies.
#![cfg_attr(not(unix), allow(dead_code, unused_imports))]
use std::process::Command;

mod tool_present;
use tool_present::tool_present;

#[cfg(unix)]
#[test]
fn density_grids_and_output_guards() {
    // Given the generator helpers, when density increases, then old samples remain,
    // integer domains saturate, and dense output cannot touch committed fixtures.
    if !tool_present("python3", "--version") {
        return;
    }
    let script = r"
import argparse, ast, heapq, itertools, os, tempfile
from pathlib import Path
__file__ = str(Path('tools/oracle/gen_fixtures.py').resolve())
source = Path(__file__).read_text()
tree = ast.parse(source)
names = {'dense_grid', 'dense_params', 'sample_grid', 'parse_args'}
functions = [n for n in tree.body if isinstance(n, ast.FunctionDef) and n.name in names]
assert len(functions) == len(names), 'density helpers missing'
exec(compile(ast.Module(body=functions, type_ignores=[]), '<helpers>', 'exec'))
base = [1.0, -1.0, 0.0]
assert dense_grid(base, 1) == base
for density in (2, 3, 10):
    grid = dense_grid(base, density)
    assert len(grid) == len(base) * density
    assert set(base) <= set(grid)
    assert min(grid) == -1 and max(grid) == 1
    assert grid == sorted(set(grid))
    ints = dense_grid([0, 1, 5, 20], density, integer=True)
    assert len(ints) == min(21, 4 * density)
    assert {0, 1, 5, 20} <= set(ints)
    assert all(isinstance(x, int) for x in ints)
assert dense_grid([1], 10, integer=True) == [1]
assert dense_grid([], 10) == []
params = [(-0.25, None), (0.5, None), (2.75, None)]
assert len(dense_params(params, 10)) == 30
assert all(p[0] != 0 and p[1] is None for p in dense_params(params, 10))
assert set(params) <= set(dense_params(params, 10))
pairs = sample_grid([1, 5, 20], [-1.0, 0.0, 1.0], 10)
assert len({n for n, _ in pairs}) == 20
assert len({x for _, x in pairs}) == 30
assert set(itertools.product([1, 5, 20], [-1.0, 0.0, 1.0])) <= set(pairs)
assert parse_args(['--date', '2026-11-30']).density == 1
with tempfile.TemporaryDirectory() as tmp:
    assert parse_args(['--date', '2026-11-30', '--density', '10', '--out', tmp]).out == tmp
    link = Path(tmp) / 'alias'
    link.symlink_to(Path('tests/fixtures').resolve(), target_is_directory=True)
    invalid = [[], ['--out', 'tests/fixtures'], ['--out', str(link)],
               ['--out', 'tests/fixtures/child'], ['--out', '.']]
    files = Path(tmp) / 'files'
    files.mkdir()
    (files / 'eval.tsv').symlink_to(Path('tests/fixtures/eval.tsv').resolve())
    invalid.append(['--out', str(files)])
    for args in invalid:
        try:
            parse_args(['--date', '2026-11-30', '--density', '10', *args])
        except SystemExit as error:
            assert error.code == 2
        else:
            raise AssertionError(args)
for density in ('0', '-1', '1.5'):
    try:
        parse_args(['--date', '2026-11-30', '--density', density])
    except SystemExit as error:
        assert error.code == 2
    else:
        raise AssertionError(density)
";
    let output = Command::new("python3")
        .args(["-I", "-c", script])
        .output()
        .expect("python3 must be installed for the project gate");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
