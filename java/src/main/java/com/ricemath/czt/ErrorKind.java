package com.ricemath.czt;

/** The kind of a failed call. */
public enum ErrorKind {
    /** An input breaks a rule. */
    INVALID_INPUT,
    /** A length is wrong. */
    LENGTH,
    /** A result does not fit. */
    OVERFLOW,
    /** A pointer is null. */
    NULL_POINTER,
    /** Any other failure. */
    INTERNAL;

    /**
     * Map a status code of the C library to a kind.
     *
     * @param status the status code, not zero
     * @return the kind; unknown codes give {@link #INTERNAL}
     */
    static ErrorKind fromStatus(int status) {
        return switch (status) {
            case 1 -> INVALID_INPUT;
            case 2 -> LENGTH;
            case 3 -> OVERFLOW;
            case 4 -> NULL_POINTER;
            default -> INTERNAL;
        };
    }
}
