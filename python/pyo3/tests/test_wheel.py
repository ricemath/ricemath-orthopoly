#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Check the built abi3 wheel's payload and Cargo version."""

import tomllib
from email.parser import Parser
from pathlib import Path
from zipfile import ZipFile

ROOT = Path(__file__).resolve().parents[3]


def test_wheel() -> None:
    """Given the built wheel, when inspected, then tags, types and version agree."""
    wheels = list((ROOT / "target" / "pyo3" / "wheels").glob("*.whl"))
    assert len(wheels) == 1
    wheel = wheels[0]
    assert "-cp311-abi3-" in wheel.name
    with ZipFile(wheel) as archive:
        names = archive.namelist()
        package = "ricemath_orthopoly_pyo3/"
        assert any(
            name.startswith(package) and name.endswith((".so", ".pyd")) for name in names
        )
        assert any(
            package + stub in names for stub in ("__init__.pyi", "ricemath_orthopoly_pyo3.pyi")
        )
        assert package + "py.typed" in names
        metadata_name, = [name for name in names if name.endswith(".dist-info/METADATA")]
        metadata = Parser().parsestr(archive.read(metadata_name).decode())
        cargo = tomllib.loads((ROOT / "python" / "pyo3" / "Cargo.toml").read_text())
        assert metadata["Version"] == cargo["package"]["version"]
        tags_name, = [name for name in names if name.endswith(".dist-info/WHEEL")]
        tags = Parser().parsestr(archive.read(tags_name).decode()).get_all("Tag", [])
        assert tags and all(tag.startswith("cp311-abi3-") for tag in tags)
