# Copyright 2027 Kevin J. Rice
"""Check generated forms without starting Python from the Rust package tests."""

import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def test_python_catalog_and_exceptions_are_current() -> None:
    """Given the catalog, when generation is checked, then outputs are current."""
    subprocess.run(
        [sys.executable, "-I", "tools/gen_python_number_forms.py", "--check"],
        cwd=ROOT,
        check=True,
        timeout=10,
    )


def test_python_generator_rejects_stale_or_missing_forms(tmp_path: Path) -> None:
    """Given absent or stale forms, when checked, then generation rejects them."""
    for folder in ("tools", "docs", "capi/include", "python/pyrmathorthopoly"):
        (tmp_path / folder).mkdir(parents=True, exist_ok=True)
    generator = tmp_path / "tools/gen_python_number_forms.py"
    shutil.copyfile(ROOT / "tools/gen_python_number_forms.py", generator)
    page = tmp_path / "python/README.md"
    page.write_text("## Number types\n\n## Accuracy\n")
    header = tmp_path / "capi/include/ricemath_orthopoly.h"
    header.write_text(
        "int32_t rm_orthopoly_sample(double x, double *out);\n"
        "int32_t rm_orthopoly_sample_f32(float x, float *out);\n"
        "int32_t rm_orthopoly_sample_ratio(rm_ratio x, double *out);\n"
    )
    table = tmp_path / "docs/number-forms.tsv"
    table.write_text("function\tf32\tratio\tinteger\nsample\tnative\trounded\tyes\n")

    def run(*, check: bool = False) -> int:
        """Run the isolated standard-library generator and return its status."""
        if check:
            return subprocess.run(
                [sys.executable, "-I", "tools/gen_python_number_forms.py", "--check"],
                cwd=tmp_path,
                capture_output=True,
                check=False,
                timeout=10,
            ).returncode
        return subprocess.run(
            [sys.executable, "-I", "tools/gen_python_number_forms.py"],
            cwd=tmp_path,
            capture_output=True,
            check=False,
            timeout=10,
        ).returncode

    assert run(check=True) != 0
    assert run() == 0
    assert run(check=True) == 0
    generated = tmp_path / "python/pyrmathorthopoly/_number_catalog.py"
    generated.write_text(generated.read_text().replace('"f32": true', '"f32": false'))
    assert run(check=True) != 0
    assert run() == 0
    table.write_text(table.read_text().replace("native", "-"))
    assert run(check=True) != 0
    assert run() == 0
    assert "| `sample` | f32 | Shared catalog" in page.read_text()
    assert '"f32": false' in generated.read_text()
    assert run(check=True) == 0
