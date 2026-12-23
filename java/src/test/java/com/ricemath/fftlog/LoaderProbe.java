package com.ricemath.fftlog;

/** Fresh JVM loader check. */
public final class LoaderProbe {
    private LoaderProbe() { }
    /** Load the library, or report a missing-library detail.
     * @param args success or failure
     */
    public static void main(String[] args) {
        try {
            if (Fftlog.hypot(3.0,4.0)!=5) throw new AssertionError("loaded result");
            if (!args[0].equals("success")) throw new AssertionError("unexpected load");
        } catch (ExceptionInInitializerError error) {
            if (!args[0].equals("failure")) throw error;
            Throwable cause=error.getCause();
            if (!(cause instanceof FftlogException)
                    || !cause.getMessage().contains("ricemath.fftlog.lib")
                    || !cause.getMessage().contains("platform "+System.getProperty("ricemath.fftlog.platform",System.getProperty("os.name").toLowerCase().startsWith("linux")?"linux":""))
                    || !cause.getMessage().contains(System.mapLibraryName("ricemath_fftlog_capi"))) {
                throw new AssertionError("loader diagnostics",error);
            }
        }
    }
}
