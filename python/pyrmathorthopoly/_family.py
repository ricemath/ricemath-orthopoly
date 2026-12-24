# Copyright 2026 Kevin J. Rice
"""The one Python definition of the family codes, shared by both forms of the package."""

import enum


class Family(enum.IntEnum):
    """The RM_ORTHOPOLY_FAMILY_ codes."""

    LEGENDRE = 0
    CHEBYSHEV_T = 1
    CHEBYSHEV_U = 2
    HERMITE_H = 3
    HERMITE_HE = 4
    LAGUERRE = 5
    GEGENBAUER = 6
    JACOBI = 7
