# Copyright 2026 Kevin J. Rice
"""Typed exceptions decoded from the C error detail."""

from ._native import LIB, Detail


_UNCERTAIN_NAMES = {10: "bad_std_dev", 11: "bad_correlation", 12: "unavailable"}


class OrthopolyError(Exception):
    """A native status with its structured detail fields."""

    def __init__(self, detail: Detail, family: int = 0) -> None:
        """Decode zero-terminated fields according to the C status table."""
        self.status = detail.status
        self.status_name = LIB.rm_orthopoly_status_name(self.status).decode()
        if self.status_name == "unknown":
            self.status_name = _UNCERTAIN_NAMES.get(self.status, "unknown")
        self.name, self.reason = detail.name.decode(), detail.reason.decode()
        self.value, self.limit = detail.value, detail.limit
        self.found, self.expected, self.family = detail.value, detail.limit, family
        super().__init__(f"{self.status_name}: {self.name} {self.reason}")


_names = "InvalidInput OrderTooLarge LengthMismatch EmptySlice NoConvergence UnknownFamily"
_names += " BadStdDev BadCorrelation Unavailable"
ERRORS = {
    status: type(f"{name}Error", (OrthopolyError,), {"__doc__": name})
    for status, name in zip((1, 2, 3, 4, 5, 9, 10, 11, 12), _names.split(), strict=True)
}
globals().update({cls.__name__: cls for cls in ERRORS.values()})


def check(detail: Detail) -> None:
    """Raise the exception for a nonzero native status."""
    if detail.status:
        raise ERRORS.get(detail.status, OrthopolyError)(detail)
