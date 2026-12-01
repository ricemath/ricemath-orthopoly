"""Validate lint standard v1 and its exception inventory."""

from pathlib import Path
import sys
import tomllib

ROOT = Path(__file__).resolve().parents[2]


def main():
    """Reject repositories that do not yet declare the standard."""
    manifest = tomllib.loads((ROOT / "Cargo.toml").read_text())
    if "lints" not in manifest["workspace"]:
        print("check_lints: Cargo.toml: missing workspace lint tables")
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
