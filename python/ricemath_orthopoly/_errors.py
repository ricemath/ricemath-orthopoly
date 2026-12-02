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


ERRORS = {
    status: type(name, (OrthopolyError,), {"__doc__": doc})
    for status, name, doc in (
        (1, "InvalidInputError", "A point or parameter is invalid."),
        (2, "OrderTooLargeError", "An order exceeds the core limit."),
        (3, "LengthMismatchError", "Two slice lengths differ."),
        (4, "EmptySliceError", "A required slice is empty."),
        (5, "NoConvergenceError", "An iteration did not converge."),
        (9, "UnknownFamilyError", "A family code is unknown."),
    )
}
globals().update({cls.__name__: cls for cls in ERRORS.values()})


def check(detail: Detail) -> None:
    """Raise the exception for a nonzero native status."""
    if detail.status:
        raise ERRORS.get(detail.status, OrthopolyError)(detail)
