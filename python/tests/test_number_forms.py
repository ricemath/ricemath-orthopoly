# Copyright 2027 Kevin J. Rice
"""Catalog-driven number dispatch and checked conversion contracts."""

from fractions import Fraction

import pyrmathorthopoly as op
import pytest


def test_integer_loss_is_an_error() -> None:
    """Given an inexact integer, when a rounded form gets it, then it fails."""
    with pytest.raises((ValueError, op.InvalidInputError)):
        op.legendre_p(1, 2**53 + 1)


def test_fraction_dispatch() -> None:
    """Given a Fraction, when evaluated, then its rounded form agrees with plain."""
    assert op.legendre_p(2, Fraction(1, 2)) == op.legendre_p(2, 0.5)
