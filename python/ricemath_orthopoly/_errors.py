# Copyright 2026 Kevin J. Rice
"""Typed exceptions decoded from the C error detail."""

from ._native import LIB, Detail


class OrthopolyError(Exception):
    """A native status with its structured detail fields."""

    def __init__(self, detail: Detail, family: int = 0) -> None:
        """Decode zero-terminated fields according to the C status table."""
        self.status = detail.status
        self.status_name = LIB.rm_orthopoly_status_name(self.status).decode()
        self.name, self.reason = detail.name.decode(), detail.reason.decode()
        self.value, self.limit = detail.value, detail.limit
        self.found, self.expected, self.family = detail.value, detail.limit, family
        super().__init__(f"{self.status_name}: {self.name} {self.reason}")


class InvalidInputError(OrthopolyError):
    """A point or family parameter is invalid."""


class OrderTooLargeError(OrthopolyError):
    """An order exceeds the core limit."""


class LengthMismatchError(OrthopolyError):
    """Two slice lengths differ."""


class EmptySliceError(OrthopolyError):
    """A required slice is empty."""


class NoConvergenceError(OrthopolyError):
    """An iteration did not converge."""


class UnknownFamilyError(OrthopolyError):
    """A family code is unknown."""


ERRORS = {
    1: InvalidInputError,
    2: OrderTooLargeError,
    3: LengthMismatchError,
    4: EmptySliceError,
    5: NoConvergenceError,
    9: UnknownFamilyError,
}


def check(detail: Detail) -> None:
    """Raise the exception for a nonzero native status."""
    if detail.status:
        raise ERRORS.get(detail.status, OrthopolyError)(detail)
