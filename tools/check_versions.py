"""Check that python/pyproject.toml has the version of the root Cargo.toml.

Standard library only. `--self-test` runs the check on made-up trees in a temporary folder.
"""

import sys
import tempfile
import tomllib
from pathlib import Path


def check(root: Path) -> str | None:
    """Return None when the two versions of the tree `root` are equal, else the error text."""
    cargo = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))
    pyproject = tomllib.loads((root / "python/pyproject.toml").read_text(encoding="utf-8"))
    crate = cargo["package"]["version"]
    python = pyproject["project"]["version"]
    if python == crate:
        return None
    return f"python/pyproject.toml has version {python}, the root Cargo.toml has version {crate}"


def self_test() -> None:
    """Check that equal versions pass and that each kind of difference fails."""
    cases = (("1.2.3", "1.2.3", True), ("1.2.3", "1.2.2", False), ("1.2.3", "1.2.30", False))
    for crate, python, passes in cases:
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            (root / "python").mkdir()
            (root / "Cargo.toml").write_text(f'[package]\nversion = "{crate}"\n', "utf-8")
            pyproject = f'[project]\nversion = "{python}"\n'
            (root / "python/pyproject.toml").write_text(pyproject, "utf-8")
            if (check(root) is None) != passes:
                message = f"check_versions self-test failed: crate {crate}, python {python}"
                raise SystemExit(message)
    sys.stdout.write(f"check_versions self-test: {len(cases)} cases passed\n")


def main(arguments: list[str]) -> None:
    """Run the self-test or check this repository."""
    if arguments == ["--self-test"]:
        self_test()
        return
    if arguments:
        message = "usage: check_versions.py [--self-test]"
        raise SystemExit(message)
    error = check(Path(__file__).resolve().parent.parent)
    if error:
        message = f"check_versions: {error}"
        raise SystemExit(message)
    sys.stdout.write("check_versions: the Python package has the version of the crate\n")


if __name__ == "__main__":
    main(sys.argv[1:])
