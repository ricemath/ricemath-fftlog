package com.ricemath.fftlog;

/** An unchecked C error. The fields retain the C error detail. */
public final class FftlogException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    /** Error categories from the C interface. */
    public enum Kind {
        /** An argument breaks a rule. */ INVALID,
        /** A buffer has the wrong length. */ LENGTH,
        /** A size or result cannot fit. */ OVERFLOW,
        /** A required address is null. */ NULL,
        /** An internal failure occurred. */ INTERNAL
    }

    /** The error category. */
    public final Kind kind;
    /** The C argument field. */
    public final String argument;
    /** The C reason field. */
    public final String reason;

    /** Make an error with the C detail fields.
     * @param kind error category
     * @param argument failed argument
     * @param reason failed rule
     */
    public FftlogException(Kind kind, String argument, String reason) {
        super(kind + ": " + argument + ": " + reason);
        this.kind = kind;
        this.argument = argument;
        this.reason = reason;
    }
}
