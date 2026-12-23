package com.ricemath.fftlog;

import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.HashMap;
import java.util.Map;
import java.util.concurrent.Callable;
import java.util.concurrent.Executors;
import java.util.regex.Pattern;

/** Header coverage, fixture replay, errors, callbacks and concurrent calls. */
public final class Replay {
    private Replay() { }

    private static void check(boolean condition, String message) {
        if (!condition) {
            throw new AssertionError(message);
        }
    }

    private static double[] numbers(String text) {
        return Arrays.stream(text.split(",")).mapToDouble(Double::parseDouble).toArray();
    }

    private static double[] flatten(Fftlog.Complex[] values) {
        double[] result = new double[values.length * 2];
        for (int i = 0; i < values.length; i++) {
            result[2*i] = values[i].re();
            result[2*i+1] = values[i].im();
        }
        return result;
    }

    static void near(double[] got, double[] want, double tolerance, String context) {
        check(got.length == want.length, context + " length");
        for (int i = 0; i < got.length; i++) {
            check(Math.abs(got[i] - want[i]) <= tolerance,
                    context + " [" + i + "]: " + got[i] + " != " + want[i]);
        }
    }

    private static void coverage() throws Exception {
        String header = Files.readString(Path.of("capi/include/ricemath_fftlog.h"));
        String page = Files.readString(Path.of("java/README.md"));
        Map<String, Method> methods = new HashMap<>();
        for (Method method : Fftlog.class.getDeclaredMethods()) {
            NativeFunction symbol = method.getAnnotation(NativeFunction.class);
            if (symbol != null) {
                check(methods.put(symbol.value(), method) == null, "duplicate symbol");
            }
        }
        var matcher = Pattern.compile("int32_t (rm_fftlog_\\w+)\\(").matcher(header);
        int count = 0;
        while (matcher.find()) {
            String symbol = matcher.group(1);
            Method method = methods.remove(symbol);
            check(method != null || page.contains("Unavailable: `" + symbol + "`"), symbol);
            if (method != null) {
                check(page.contains("`" + symbol + "`"), "page omits " + symbol);
                check(page.contains("`" + method.getName() + "("), "page omits Java name " + symbol);
            }
            count++;
        }
        check(count >= 56 && methods.isEmpty(), "header coverage count");
        check(page.contains("<!-- user-page -->") && page.contains("## Example")
                && page.contains("Output:") && page.contains("## How to read an error"), "user page");
        System.out.println("JAVA HEADER AND PAGE GREEN: " + count + " functions");
    }

    private static void fixtures() throws Exception {
        Map<String, Integer> counts = new HashMap<>();
        for (String line : Files.readAllLines(Path.of("tests/fixtures/values.tsv")).subList(2,
                Files.readAllLines(Path.of("tests/fixtures/values.tsv")).size())) {
            if (line.isBlank()) {
                continue;
            }
            String[] row = line.split("\t", -1);
            String[] a = row[1].split(";");
            double scale = row[4].isEmpty() ? 1 : Double.parseDouble(row[4]);
            double[] got;
            counts.merge(row[0], 1, Integer::sum);
            switch (row[0]) {
                case "ln_gamma" -> got = flatten(new Fftlog.Complex[] {
                    Fftlog.lnGamma(new Fftlog.Complex(Double.parseDouble(a[0]), Double.parseDouble(a[1]))) });
                case "low_ringing_offset" -> got = new double[] { Fftlog.lowRingingOffset(
                    Double.parseDouble(a[0]), Double.parseDouble(a[1]),
                    Double.parseDouble(a[2]), Double.parseDouble(a[3])) };
                case "coefficients" -> got = flatten(Fftlog.coefficients(Double.parseDouble(a[0]),
                    Double.parseDouble(a[1]), Long.parseLong(a[2]),
                    Double.parseDouble(a[3]), Double.parseDouble(a[4])));
                case "fht" -> got = Fftlog.fht(numbers(a[4]), Double.parseDouble(a[0]),
                    Double.parseDouble(a[2]), Double.parseDouble(a[3]), Double.parseDouble(a[1]));
                case "gaussian_pair" -> {
                    // This analytic pair measures quadrature, as in the Rust tests.
                    double[] actual = Fftlog.fht(numbers(a[2]), Double.parseDouble(a[0]),
                            Double.parseDouble(a[1]), 0.0, 0.0);
                    double[] expected = numbers(row[3]);
                    java.util.ArrayList<Double> selected = new java.util.ArrayList<>();
                    double x = -127.5 * Double.parseDouble(a[1]);
                    for (double value : actual) {
                        double k = Math.exp(x);
                        x += Double.parseDouble(a[1]);
                        if (k > 0.1 && k < 5.0) selected.add(value);
                    }
                    near(selected.stream().mapToDouble(Double::doubleValue).toArray(), expected,
                            (1.6e-6 + 8 * Math.ulp(1.0)) * scale, "Gaussian analytic pair");
                    continue;
                }
                default -> throw new AssertionError("unknown fixture " + row[0]);
            }
            near(got, numbers(row[3]), 512 * Math.ulp(1.0) * scale, row[0]);
        }
        check(counts.equals(Map.of("ln_gamma", 72, "low_ringing_offset", 18,
                "coefficients", 36, "fht", 18, "gaussian_pair", 2)), "fixture counts");
        System.out.println("JAVA FIXTURES GREEN: " + counts);
    }

    private static void errors() {
        try {
            Fftlog.logGrid(-1.0, 0.5, 4);
            throw new AssertionError("missing invalid error");
        } catch (FftlogException error) {
            check(error.kind == FftlogException.Kind.INVALID && error.argument.equals("center")
                    && error.reason.equals("must be finite and positive")
                    && error.getMessage().contains("INVALID"), "C detail fields");
        }
        try {
            Fftlog.fhtU(new double[] {1, 2}, new double[] {0.1, 0.1, 0.1}, 0.0, 0.25, 0.0, 0.0);
            throw new AssertionError("missing length error");
        } catch (FftlogException error) {
            check(error.kind == FftlogException.Kind.LENGTH && !error.reason.isEmpty(), "length fields");
        }
        try {
            Fftlog.fhtScratchLen(Long.MAX_VALUE);
            throw new AssertionError("missing overflow");
        } catch (FftlogException error) {
            check(error.kind == FftlogException.Kind.OVERFLOW, "overflow kind");
        }
        try {
            Fftlog.logGrid(1.0, 0.5, -1);
            throw new AssertionError("negative count");
        } catch (FftlogException error) {
            check(error.kind == FftlogException.Kind.INVALID, "negative count kind");
        }
        check(Fftlog.hypot(3.0, 4.0) == 5.0, "process survives C errors");
        RuntimeException sentinel = new IllegalStateException("callback sentinel");
        int[] calls = {0};
        try {
            Fftlog.hankelOgata(x -> { calls[0]++; throw sentinel; }, 0, 1.0, 8, 0.05);
            throw new AssertionError("callback exception lost");
        } catch (RuntimeException error) {
            check(error == sentinel && calls[0] == 1, "callback stops and retains exception");
        }
        double[] integral = Fftlog.hankelOgata(x -> Math.exp(-x*x/2), 0, 1.0, 2000, 0.005);
        check(Math.abs(integral[0] - Math.exp(-0.5)) < 1e-6, "Ogata callback analytic pair");
        System.out.println("JAVA ERRORS AND CALLBACK GREEN");
    }

    private static void threads() throws Exception {
        double[] data = new double[256];
        for (int i = 0; i < data.length; i++) { data[i] = i % 7; }
        double[] expected = Fftlog.fht(data, 0.0, 0.1, 0.0, 0.0);
        Callable<Boolean> work = () -> {
            for (int i = 0; i < 20; i++) {
                check(Arrays.equals(expected, Fftlog.fht(data, 0.0, 0.1, 0.0, 0.0)), "concurrent fht");
            }
            return true;
        };
        try (var executor = Executors.newFixedThreadPool(4)) {
            for (var result : executor.invokeAll(Arrays.asList(work, work, work, work))) {
                check(result.get(), "worker result");
            }
        }
        System.out.println("JAVA FOUR THREADS GREEN");
    }

    /** Run the acceptance tests.
     * @param args unused
     * @throws Exception on test failure
     */
    public static void main(String[] args) throws Exception {
        coverage();
        fixtures();
        errors();
        threads();
        System.out.println("JAVA REPLAY GREEN");
    }
}
