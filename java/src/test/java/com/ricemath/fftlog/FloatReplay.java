package com.ricemath.fftlog;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.ArrayList;

/** Single precision fixtures, at the Rust single precision tolerances. */
public final class FloatReplay {
    private FloatReplay() { }
    private static float f(String value) { return Float.parseFloat(value); }
    private static float[] samples(String text) {
        String[] parts = text.split(",");
        float[] result = new float[parts.length];
        for (int i=0; i<parts.length; i++) result[i]=f(parts[i]);
        return result;
    }
    private static double[] flatten(Fftlog.ComplexF32[] values) {
        double[] result = new double[values.length*2];
        for (int i=0; i<values.length; i++) {
            result[i*2]=values[i].re();
            result[i*2+1]=values[i].im();
        }
        return result;
    }
    private static double[] doubles(float[] values) {
        double[] result = new double[values.length];
        for (int i=0; i<values.length; i++) result[i]=values[i];
        return result;
    }
    /** Run all single precision fixture rows.
     * @param args unused
     * @throws Exception on failure
     */
    public static void main(String[] args) throws Exception {
        int count=0;
        var rows=Files.readAllLines(Path.of("tests/fixtures/values.tsv"));
        for (String line : rows.subList(2, rows.size())) {
            if (line.isBlank()) continue;
            String[] row=line.split("\t",-1);
            String[] a=row[1].split(";");
            double scale=Double.parseDouble(row[4]);
            double[] expected=Arrays.stream(row[3].split(",")).mapToDouble(Double::parseDouble).toArray();
            double[] got;
            double tolerance=128*Math.ulp(1.0f)*scale;
            switch(row[0]) {
                case "ln_gamma" -> {
                    got=flatten(new Fftlog.ComplexF32[] {Fftlog.lnGamma(new Fftlog.ComplexF32(f(a[0]),f(a[1])))});
                    tolerance=64*Math.ulp(1.0f)*scale;
                }
                case "low_ringing_offset" -> got=new double[] {Fftlog.lowRingingOffset(f(a[0]),f(a[1]),f(a[2]),f(a[3]))};
                case "coefficients" -> got=flatten(Fftlog.coefficients(f(a[0]),f(a[1]),Long.parseLong(a[2]),f(a[3]),f(a[4])));
                case "fht" -> {
                    got=doubles(Fftlog.fht(samples(a[4]),f(a[0]),f(a[2]),f(a[3]),f(a[1])));
                    tolerance=512*Math.ulp(1.0f)*scale;
                }
                case "gaussian_pair" -> {
                    float[] transformed=Fftlog.fht(samples(a[2]),f(a[0]),f(a[1]),0f,0f);
                    ArrayList<Double> selected=new ArrayList<>();
                    double x=-127.5*Double.parseDouble(a[1]);
                    for(float value:transformed) {
                        double k=Math.exp(x);
                        x+=Double.parseDouble(a[1]);
                        if(k>0.1 && k<5) selected.add((double)value);
                    }
                    got=selected.stream().mapToDouble(Double::doubleValue).toArray();
                    tolerance=(1.6e-6+8*Math.ulp(1.0f))*scale;
                }
                default -> throw new AssertionError(row[0]);
            }
            Replay.near(got,expected,tolerance,row[0]+" f32");
            count++;
        }
        if(count!=146) throw new AssertionError("fixture count "+count);
        System.out.println("JAVA FLOAT FIXTURES GREEN: "+count+" rows");
    }
}
