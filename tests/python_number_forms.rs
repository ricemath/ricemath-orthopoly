//! Catalog generation and stale-output rejection for the Python number forms.

use std::path::Path;
use std::process::Command;

// Given the shared catalog, when generation is checked, then every entry and
// documented exception is current without requiring numpy or pytest.
#[test]
fn python_catalog_and_exceptions_are_current() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/gen_python_number_forms.py").exists() {
        return;
    }
    let result = Command::new("python3")
        .args(["-I", "tools/gen_python_number_forms.py", "--check"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

// Given an absent or changed generated form, when --check runs, then it fails;
// catalog '-' markers also remove forms and add a technical page disposition.
#[test]
fn python_generator_rejects_stale_or_missing_forms() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/gen_python_number_forms.py").exists() {
        return;
    }
    let script = r#"
import pathlib, shutil, subprocess, sys, tempfile
source = pathlib.Path('tools/gen_python_number_forms.py').resolve()
with tempfile.TemporaryDirectory() as directory:
    root = pathlib.Path(directory)
    for folder in ['tools', 'docs', 'capi/include', 'python/pyrmathorthopoly']:
        (root / folder).mkdir(parents=True, exist_ok=True)
    shutil.copyfile(source, root / 'tools/gen_python_number_forms.py')
    page = root / 'python/README.md'
    page.write_text('## Number types\n\n## Accuracy\n')
    header = root / 'capi/include/ricemath_orthopoly.h'
    header.write_text('int32_t rm_orthopoly_sample(double x, double *out);\n'
                      'int32_t rm_orthopoly_sample_f32(float x, float *out);\n'
                      'int32_t rm_orthopoly_sample_ratio(rm_ratio x, double *out);\n')
    table = root / 'docs/number-forms.tsv'
    table.write_text('function\tf32\tratio\tinteger\n'
                     'sample\tnative\trounded\tyes\n')
    command = [sys.executable, '-I', str(root / 'tools/gen_python_number_forms.py')]
    def run(*args):
        return subprocess.run(command + list(args), capture_output=True).returncode
    assert run('--check') != 0
    assert run() == 0
    assert run('--check') == 0
    generated = root / 'python/pyrmathorthopoly/_number_catalog.py'
    generated.write_text(generated.read_text().replace('"f32": true', '"f32": false'))
    assert run('--check') != 0
    assert run() == 0
    table.write_text(table.read_text().replace('native', '-'))
    assert run('--check') != 0
    assert run() == 0
    assert '| `sample` | f32 | Shared catalog' in page.read_text()
    assert '"f32": false' in generated.read_text()
    assert run('--check') == 0
"#;
    let result = Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
}
