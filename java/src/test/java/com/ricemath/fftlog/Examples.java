package com.ricemath.fftlog;

import static com.ricemath.fftlog.Fftlog.*;

/** Execute each API documentation example. */
public final class Examples {
    private Examples() { }
    /** Run all examples.
     * @param args unused
     */
    public static void main(String[] args) {
        lnGamma(new Complex(1.0, 0.0));
        reciprocalCenter(1.0, 0.0);
        lowRingingOffset(0.0, 0.0, 0.25, 0.0);
        fhtScratchLen(4);
        newComplex(3.0, 4.0);
        fromF64(1.0);
        toF64(1.0);
        isFinite(1.0);
        ln(1.0);
        atan2(1.0, 1.0);
        hypot(1.0, 4.0);
        logGrid(1.0, 0.25, 4);
        coefficients(0.0, 0.0, 4, 0.25, 0.0);
        fht(new double[] {1, 2, 3, 4}, 0.0, 0.25, 0.0, 0.0);
        ifht(new double[] {1, 2, 3, 4}, 0.0, 0.25, 0.0, 0.0);
        lnGamma(new ComplexF32(1.0f, 0.0f));
        reciprocalCenter(1.0f, 0.0f);
        lowRingingOffset(0.0f, 0.0f, 0.25f, 0.0f);
        fhtScratchLenF32(4);
        newComplex(3.0f, 4.0f);
        fromF64F32(1.0);
        toF64(1.0f);
        isFinite(1.0f);
        ln(1.0f);
        atan2(1.0f, 1.0f);
        hypot(1.0f, 4.0f);
        logGrid(1.0f, 0.25f, 4);
        coefficients(0.0f, 0.0f, 4, 0.25f, 0.0f);
        fht(new float[] {1, 2, 3, 4}, 0.0f, 0.25f, 0.0f, 0.0f);
        ifht(new float[] {1, 2, 3, 4}, 0.0f, 0.25f, 0.0f, 0.0f);
        sphericalBessel(new double[] {1, 2, 3, 4}, 0.0, 0.25, 0.0, 0.0);
        isphericalBessel(new double[] {1, 2, 3, 4}, 0.0, 0.25, 0.0, 0.0);
        sphericalBessel(new float[] {1, 2, 3, 4}, 0.0f, 0.25f, 0.0f, 0.0f);
        isphericalBessel(new float[] {1, 2, 3, 4}, 0.0f, 0.25f, 0.0f, 0.0f);
        mellinScratchLen(4);
        fhtUScratchLen(4);
        fhtU(new double[] {1, 2, 3, 4}, new double[] {0.1}, 0.0, 0.25, 0.0, 0.0);
        ifhtU(new double[] {1, 2, 3, 4}, new double[] {0.1}, 0.0, 0.25, 0.0, 0.0);
        sphericalBesselU(new double[] {1, 2, 3, 4}, new double[] {0.1}, 0.0, 0.25, 0.0, 0.0);
        isphericalBesselU(new double[] {1, 2, 3, 4}, new double[] {0.1}, 0.0, 0.25, 0.0, 0.0);
        mellin(new double[] {1, 2, 3, 4}, 0.25, 0.0);
        mellinU(new double[] {1, 2, 3, 4}, new double[] {0.1}, 0.25, 0.0);
        inverseMellin(new Complex[] {new Complex(1, 0), new Complex(1, 0), new Complex(1, 0), new Complex(1, 0)}, 0.25, 0.0);
        amplitudePhaseStd(3.0, 4.0, 0.01, 0.01, 0.0);
        mellinScratchLenF32(4);
        fhtUScratchLenF32(4);
        fhtU(new float[] {1, 2, 3, 4}, new float[] {0.1f}, 0.0f, 0.25f, 0.0f, 0.0f);
        ifhtU(new float[] {1, 2, 3, 4}, new float[] {0.1f}, 0.0f, 0.25f, 0.0f, 0.0f);
        sphericalBesselU(new float[] {1, 2, 3, 4}, new float[] {0.1f}, 0.0f, 0.25f, 0.0f, 0.0f);
        isphericalBesselU(new float[] {1, 2, 3, 4}, new float[] {0.1f}, 0.0f, 0.25f, 0.0f, 0.0f);
        mellin(new float[] {1, 2, 3, 4}, 0.25f, 0.0f);
        mellinU(new float[] {1, 2, 3, 4}, new float[] {0.1f}, 0.25f, 0.0f);
        inverseMellin(new ComplexF32[] {new ComplexF32(1, 0), new ComplexF32(1, 0), new ComplexF32(1, 0), new ComplexF32(1, 0)}, 0.25f, 0.0f);
        amplitudePhaseStd(3.0f, 4.0f, 0.01f, 0.01f, 0.0f);
        hankelOgataNodes(0, 1.0, 4, 0.05);
        hankelOgata(new double[] {1, 2, 3, 4}, 0, 1.0, 4, 0.05);
        hankelOgata(x -> Math.exp(-x*x/2), 0, 1.0, 2000, 0.005);
        System.out.println("JAVA EXAMPLES GREEN");
    }
}
