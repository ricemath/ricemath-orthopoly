package com.ricemath.orthopoly;

/** A family of orthogonal polynomials. */
public enum Family {
    /** Legendre. */
    LEGENDRE(0),
    /** Chebyshev of the first kind. */
    CHEBYSHEV_T(1),
    /** Chebyshev of the second kind. */
    CHEBYSHEV_U(2),
    /** Hermite, physicists' form. */
    HERMITE_H(3),
    /** Hermite, probabilists' form. */
    HERMITE_HE(4),
    /** Generalized Laguerre; parameter a is alpha. */
    LAGUERRE(5),
    /** Gegenbauer; parameter a is lambda. */
    GEGENBAUER(6),
    /** Jacobi; parameters a and b are alpha and beta. */
    JACOBI(7);

    private final int code;

    Family(int code) {
        this.code = code;
    }

    int code() {
        return code;
    }
}
