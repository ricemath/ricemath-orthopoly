package com.ricemath.orthopoly;

/**
 * The error of a call that the library rejects. It carries the error kind and the fields of the
 * error detail of the C library.
 */
public final class OrthopolyException extends RuntimeException {
    private static final long serialVersionUID = 1L;
    /** The C status represented as an error kind. */
    private final ErrorKind kind;
    /** The input count reported by C. */
    private final long value;
    /** The limit or expected count reported by C. */
    private final long limit;
    /** The argument name reported by C. */
    private final String field;
    /** The reason text reported by C. */
    private final String reason;

    /**
     * Makes an error.
     *
     * @param kind the error kind
     * @param value the value found, where the kind has one, else 0
     * @param limit the limit or the value expected, where the kind has one, else 0
     * @param field the name of the argument, or an empty text
     * @param reason the reason, or an empty text
     */
    public OrthopolyException(ErrorKind kind, long value, long limit, String field, String reason) {
        super(kind + (field.isEmpty() ? "" : " " + field) + " (value " + Long.toUnsignedString(value)
            + ", limit " + Long.toUnsignedString(limit) + (reason.isEmpty() ? "" : ", " + reason) + ")");
        this.kind = kind;
        this.value = value;
        this.limit = limit;
        this.field = field;
        this.reason = reason;
    }

    /**
     * Gives the error kind.
     *
     * @return the kind
     */
    public ErrorKind kind() {
        return kind;
    }

    /**
     * Gives the value found, as an unsigned 64-bit number.
     *
     * @return the value, or 0
     */
    public long value() {
        return value;
    }

    /**
     * Gives the limit or the expected value, as an unsigned 64-bit number.
     *
     * @return the limit, or 0
     */
    public long limit() {
        return limit;
    }

    /**
     * Gives the name of the argument that the library names.
     *
     * @return the name, or an empty text
     */
    public String field() {
        return field;
    }

    /**
     * Gives the reason that the library gives.
     *
     * @return the reason, or an empty text
     */
    public String reason() {
        return reason;
    }
}
