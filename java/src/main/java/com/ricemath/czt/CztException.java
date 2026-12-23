package com.ricemath.czt;

import java.io.Serial;

/** A call that the C library rejected. It has the kind, the argument name and the reason. */
public final class CztException extends RuntimeException {
    @Serial
    private static final long serialVersionUID = 1L;

    /** The kind of the error. */
    private final ErrorKind kind;
    /** The name of the argument that broke the rule. */
    private final String argument;
    /** The rule that the argument broke. */
    private final String reason;

    /**
     * Make an error.
     *
     * @param kind the kind of the error
     * @param argument the name of the argument
     * @param reason the rule that the argument broke
     */
    public CztException(ErrorKind kind, String argument, String reason) {
        super(kind + " " + argument + ": " + reason);
        this.kind = kind;
        this.argument = argument;
        this.reason = reason;
    }

    /**
     * Return the kind of the error.
     *
     * @return the kind
     */
    public ErrorKind kind() {
        return kind;
    }

    /**
     * Return the name of the argument that broke the rule.
     *
     * @return the argument name; it can be empty
     */
    public String argument() {
        return argument;
    }

    /**
     * Return the rule that the argument broke.
     *
     * @return the reason text
     */
    public String reason() {
        return reason;
    }
}
