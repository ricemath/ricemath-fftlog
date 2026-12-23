package com.ricemath.fftlog;

/** Binding acceptance tests. Run from the repository root. */
public final class Replay {
    private Replay() { }

    /** Run the tests.
     * @param args unused
     */
    public static void main(String[] args) {
        if (Fftlog.hypot(3.0, 4.0) != 5.0) {
            throw new AssertionError("hypot");
        }
        System.out.println("JAVA REPLAY GREEN");
    }
}
