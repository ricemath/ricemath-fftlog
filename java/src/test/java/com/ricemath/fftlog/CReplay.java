package com.ricemath.fftlog;
import static com.ricemath.fftlog.Fftlog.*;
import java.nio.file.Files;
import java.nio.file.Path;
/** Compare all C symbols with direct C calls. */
public final class CReplay {
    private CReplay() { }
    private static double[] flatten(Object result) {
        if (result instanceof Number n) return new double[] {n.doubleValue()};
        if (result instanceof Boolean b) return new double[] {b ? 1 : 0};
        if (result instanceof double[] a) return a;
        if (result instanceof float[] a) { double[] d = new double[a.length]; for (int i=0; i<a.length; i++) d[i]=a[i]; return d; }
        if (result instanceof Complex z) return new double[] {z.re(), z.im()};
        if (result instanceof ComplexF32 z) return new double[] {z.re(), z.im()};
        if (result instanceof Complex[] a) { double[] d=new double[a.length*2]; for(int i=0;i<a.length;i++){d[i*2]=a[i].re();d[i*2+1]=a[i].im();} return d; }
        if (result instanceof ComplexF32[] a) { double[] d=new double[a.length*2]; for(int i=0;i<a.length;i++){d[i*2]=a[i].re();d[i*2+1]=a[i].im();} return d; }
        if (result instanceof RealUncertainty a) return join(flatten(a.values()), flatten(a.stdDev()));
        if (result instanceof RealUncertaintyF32 a) return join(flatten(a.values()), flatten(a.stdDev()));
        if (result instanceof MellinUncertainty a) return join(flatten(a.values()), flatten(a.covariance()));
        if (result instanceof MellinUncertaintyF32 a) return join(flatten(a.values()), flatten(a.covariance()));
        throw new AssertionError("unknown result");
    }
    private static double[] join(double[] a, double[] b) { double[] d=java.util.Arrays.copyOf(a,a.length+b.length);System.arraycopy(b,0,d,a.length,b.length);return d; }
    private static void compare(String row, Object got, String symbol) {
        String[] parts=row.split(" ");
        if(!parts[0].equals(symbol)) throw new AssertionError(symbol);
        double[] expected=new double[parts.length-1];
        for(int i=0;i<expected.length;i++) expected[i]=Double.parseDouble(parts[i+1]);
        Replay.near(flatten(got),expected,0,symbol);
    }
    /** Run every direct C comparison.
     * @param args path of C reference output
     * @throws Exception on failure
     */
    public static void main(String[] args) throws Exception {
        var rows=Files.readAllLines(Path.of(args[0]));
        compare(rows.get(0), lnGamma(new Complex(1.0, 0.0)), "ln_gamma");
        compare(rows.get(1), reciprocalCenter(1.0, 0.0), "reciprocal_center");
        compare(rows.get(2), lowRingingOffset(0.0, 0.0, 0.25, 0.0), "low_ringing_offset");
        compare(rows.get(3), fhtScratchLen(4), "fht_scratch_len");
        compare(rows.get(4), newComplex(3.0, 4.0), "new");
        compare(rows.get(5), fromF64(1.0), "from_f64");
        compare(rows.get(6), toF64(1.0), "to_f64");
        compare(rows.get(7), isFinite(1.0), "is_finite");
        compare(rows.get(8), ln(1.0), "ln");
        compare(rows.get(9), atan2(1.0, 1.0), "atan2");
        compare(rows.get(10), hypot(1.0, 4.0), "hypot");
        compare(rows.get(11), logGrid(1.0, 0.25, 4), "log_grid");
        compare(rows.get(12), coefficients(0.0, 0.0, 4, 0.25, 0.0), "coefficients");
        compare(rows.get(13), fht(new double[] {1, 2, 3, 4}, 0.0, 0.25, 0.0, 0.0), "fht");
        compare(rows.get(14), ifht(new double[] {1, 2, 3, 4}, 0.0, 0.25, 0.0, 0.0), "ifht");
        compare(rows.get(15), lnGamma(new ComplexF32(1.0f, 0.0f)), "ln_gamma_f32");
        compare(rows.get(16), reciprocalCenter(1.0f, 0.0f), "reciprocal_center_f32");
        compare(rows.get(17), lowRingingOffset(0.0f, 0.0f, 0.25f, 0.0f), "low_ringing_offset_f32");
        compare(rows.get(18), fhtScratchLenF32(4), "fht_scratch_len_f32");
        compare(rows.get(19), newComplex(3.0f, 4.0f), "new_f32");
        compare(rows.get(20), fromF64F32(1.0), "from_f64_f32");
        compare(rows.get(21), toF64(1.0f), "to_f64_f32");
        compare(rows.get(22), isFinite(1.0f), "is_finite_f32");
        compare(rows.get(23), ln(1.0f), "ln_f32");
        compare(rows.get(24), atan2(1.0f, 1.0f), "atan2_f32");
        compare(rows.get(25), hypot(1.0f, 4.0f), "hypot_f32");
        compare(rows.get(26), logGrid(1.0f, 0.25f, 4), "log_grid_f32");
        compare(rows.get(27), coefficients(0.0f, 0.0f, 4, 0.25f, 0.0f), "coefficients_f32");
        compare(rows.get(28), fht(new float[] {1, 2, 3, 4}, 0.0f, 0.25f, 0.0f, 0.0f), "fht_f32");
        compare(rows.get(29), ifht(new float[] {1, 2, 3, 4}, 0.0f, 0.25f, 0.0f, 0.0f), "ifht_f32");
        compare(rows.get(30), sphericalBessel(new double[] {1, 2, 3, 4}, 0.0, 0.25, 0.0, 0.0), "spherical_bessel");
        compare(rows.get(31), isphericalBessel(new double[] {1, 2, 3, 4}, 0.0, 0.25, 0.0, 0.0), "ispherical_bessel");
        compare(rows.get(32), sphericalBessel(new float[] {1, 2, 3, 4}, 0.0f, 0.25f, 0.0f, 0.0f), "spherical_bessel_f32");
        compare(rows.get(33), isphericalBessel(new float[] {1, 2, 3, 4}, 0.0f, 0.25f, 0.0f, 0.0f), "ispherical_bessel_f32");
        compare(rows.get(34), mellinScratchLen(4), "mellin_scratch_len");
        compare(rows.get(35), fhtUScratchLen(4), "fht_u_scratch_len");
        compare(rows.get(36), fhtU(new double[] {1, 2, 3, 4}, new double[] {0.1}, 0.0, 0.25, 0.0, 0.0), "fht_u");
        compare(rows.get(37), ifhtU(new double[] {1, 2, 3, 4}, new double[] {0.1}, 0.0, 0.25, 0.0, 0.0), "ifht_u");
        compare(rows.get(38), sphericalBesselU(new double[] {1, 2, 3, 4}, new double[] {0.1}, 0.0, 0.25, 0.0, 0.0), "spherical_bessel_u");
        compare(rows.get(39), isphericalBesselU(new double[] {1, 2, 3, 4}, new double[] {0.1}, 0.0, 0.25, 0.0, 0.0), "ispherical_bessel_u");
        compare(rows.get(40), mellin(new double[] {1, 2, 3, 4}, 0.25, 0.0), "mellin");
        compare(rows.get(41), mellinU(new double[] {1, 2, 3, 4}, new double[] {0.1}, 0.25, 0.0), "mellin_u");
        compare(rows.get(42), inverseMellin(new Complex[] {new Complex(1, 0), new Complex(1, 0), new Complex(1, 0), new Complex(1, 0)}, 0.25, 0.0), "inverse_mellin");
        compare(rows.get(43), amplitudePhaseStd(3.0, 4.0, 0.01, 0.01, 0.0), "amplitude_phase_std");
        compare(rows.get(44), mellinScratchLenF32(4), "mellin_scratch_len_f32");
        compare(rows.get(45), fhtUScratchLenF32(4), "fht_u_scratch_len_f32");
        compare(rows.get(46), fhtU(new float[] {1, 2, 3, 4}, new float[] {0.1f}, 0.0f, 0.25f, 0.0f, 0.0f), "fht_u_f32");
        compare(rows.get(47), ifhtU(new float[] {1, 2, 3, 4}, new float[] {0.1f}, 0.0f, 0.25f, 0.0f, 0.0f), "ifht_u_f32");
        compare(rows.get(48), sphericalBesselU(new float[] {1, 2, 3, 4}, new float[] {0.1f}, 0.0f, 0.25f, 0.0f, 0.0f), "spherical_bessel_u_f32");
        compare(rows.get(49), isphericalBesselU(new float[] {1, 2, 3, 4}, new float[] {0.1f}, 0.0f, 0.25f, 0.0f, 0.0f), "ispherical_bessel_u_f32");
        compare(rows.get(50), mellin(new float[] {1, 2, 3, 4}, 0.25f, 0.0f), "mellin_f32");
        compare(rows.get(51), mellinU(new float[] {1, 2, 3, 4}, new float[] {0.1f}, 0.25f, 0.0f), "mellin_u_f32");
        compare(rows.get(52), inverseMellin(new ComplexF32[] {new ComplexF32(1, 0), new ComplexF32(1, 0), new ComplexF32(1, 0), new ComplexF32(1, 0)}, 0.25f, 0.0f), "inverse_mellin_f32");
        compare(rows.get(53), amplitudePhaseStd(3.0f, 4.0f, 0.01f, 0.01f, 0.0f), "amplitude_phase_std_f32");
        compare(rows.get(54), hankelOgataNodes(0, 1.0, 4, 0.05), "hankel_ogata_nodes");
        compare(rows.get(55), hankelOgata(new double[] {1, 2, 3, 4}, 0, 1.0, 4, 0.05), "hankel_ogata");
        System.out.println("JAVA C REPLAY GREEN: 56 symbols");
    }
}
