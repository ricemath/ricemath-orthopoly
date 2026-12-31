# Copyright 2026 Kevin J. Rice
"""Installed package data for assistant discovery."""

from importlib.resources import files
from pathlib import Path
from unittest import TestCase


def test_assistant_resource() -> None:
    """Given an installed package, when opened, then its catalog equals the documentation."""
    source = Path(__file__).resolve().parents[2] / "docs/assistant/functions.json"
    TestCase().assertEqual(
        files("pyrmathorthopoly").joinpath("assistant.json").read_bytes(), source.read_bytes()
    )
