package com.ricemath.orthopoly;

/** The kind of an error of the library. */
public enum ErrorKind {
    /** An argument has a value that is not allowed. */
    INVALID_INPUT,
    /** The order is larger than the supported limit. */
    ORDER_TOO_LARGE,
    /** Two arrays have different lengths. */
    LENGTH_MISMATCH,
    /** An array has no element. */
    EMPTY_SLICE,
    /** An iteration did not converge. */
    NO_CONVERGENCE,
    /** A required pointer is null. */
    NULL_POINTER,
    /** The library caught an internal panic. */
    PANIC,
    /** The core gave an error that this version does not know. */
    UNKNOWN_ERROR,
    /** The family is not known. */
    UNKNOWN_FAMILY,
    /** A standard deviation is negative, infinite or NaN. */
    BAD_STD_DEV,
    /** A correlation matrix is not a valid correlation matrix. */
    BAD_CORRELATION,
    /** No output has a valid standard deviation, or an output is not available. */
    UNAVAILABLE;

    static ErrorKind fromStatus(int status) {
        return switch (status) {
            case 1 -> INVALID_INPUT;
            case 2 -> ORDER_TOO_LARGE;
            case 3 -> LENGTH_MISMATCH;
            case 4 -> EMPTY_SLICE;
            case 5 -> NO_CONVERGENCE;
            case 6 -> NULL_POINTER;
            case 7 -> PANIC;
            case 9 -> UNKNOWN_FAMILY;
            case 10 -> BAD_STD_DEV;
            case 11 -> BAD_CORRELATION;
            case 12 -> UNAVAILABLE;
            default -> UNKNOWN_ERROR;
        };
    }
}
