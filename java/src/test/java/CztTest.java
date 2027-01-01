import com.ricemath.czt.AmplitudePhase;
import com.ricemath.czt.Czt;
import com.ricemath.czt.CztException;
import com.ricemath.czt.ErrorKind;
import com.ricemath.czt.Uncertain;
import com.ricemath.czt.Uncertain32;

import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/** Tests of the Java binding: coverage, fixture replay, errors and threads. */
public final class CztTest {
    private static final Path ROOT = Path.of(System.getProperty("repo.root", "."));
    /** The functions of the header that have no Java method, with the reason. */
    private static final List<String> EXCEPTIONS = List.of("status_message", "frft_ratio", "frft_i64", "czt_direct_ratio", "czt_direct_i64", "czt_ratio", "czt_i64", "czt_batch_ratio", "czt_batch_i64", "zoom_fft_ratio", "zoom_fft_i64");

    private CztTest() {
    }

    private static void check(boolean ok, String message) {
        if (!ok) {
            throw new AssertionError(message);
        }
    }

    private static String camel(String snake) {
        StringBuilder out = new StringBuilder();
        boolean up = false;
        for (char c : snake.toCharArray()) {
            if (c == '_') {
                up = true;
            } else {
                out.append(up ? Character.toUpperCase(c) : c);
                up = false;
            }
        }
        return out.toString();
    }

    /** Given each function of the header, then it has a Java method or a named reason. */
    static void coverage() throws Exception {
        String header = Files.readString(ROOT.resolve("capi/include/ricemath_czt.h"));
        String readme = Files.readString(ROOT.resolve("java/README.md"));
        Matcher found = Pattern.compile("^\\w+\\s+\\**rm_czt_(\\w+)\\(", Pattern.MULTILINE).matcher(header);
        int count = 0;
        while (found.find()) {
            count++;
            String name = found.group(1);
            boolean f32 = name.endsWith("_f32");
            String base = camel(f32 ? name.substring(0, name.length() - 4) : name);
            boolean has = false;
            for (Method method : Czt.class.getMethods()) {
                if (!method.getName().equals(base) || !Modifier.isStatic(method.getModifiers())) {
                    continue;
                }
                boolean single = false;
                for (Class<?> type : method.getParameterTypes()) {
                    single |= type == float.class || type == float[].class;
                }
                has |= f32 == single;
            }
            if (!has) {
                check(EXCEPTIONS.contains(name) && readme.contains("`rm_czt_" + name + "`"),
                        "no Java method or named reason for " + name);
            }
        }
        check(count >= 30, "the header has too few functions: " + count);
    }

    private static double[] numbers(String text) {
        if (text.isEmpty()) {
            return new double[0];
        }
        String[] parts = text.split(",");
        double[] out = new double[parts.length];
        for (int i = 0; i < parts.length; i++) {
            out[i] = Double.parseDouble(parts[i]);
        }
        return out;
    }

    private static float[] narrow(double[] values) {
        float[] out = new float[values.length];
        for (int i = 0; i < values.length; i++) {
            out[i] = (float) values[i];
        }
        return out;
    }

    private static double[] widen(float[] values) {
        double[] out = new double[values.length];
        for (int i = 0; i < values.length; i++) {
            out[i] = values[i];
        }
        return out;
    }

    private static double[] realParts(double[] pairs) {
        double[] out = new double[pairs.length / 2];
        for (int i = 0; i < out.length; i++) {
            out[i] = pairs[2 * i];
        }
        return out;
    }

    /** Given the fixtures, when Java replays them, then the values match the oracle. */
    static void replay() throws Exception {
        List<String> lines = Files.readAllLines(ROOT.resolve("tests/fixtures/values.tsv"));
        int rows = 0;
        for (boolean f32 : new boolean[] {false, true}) {
            double epsilon = f32 ? Math.pow(2, -23) : Math.pow(2, -52);
            for (String line : lines.subList(2, lines.size())) {
                if (line.isEmpty()) {
                    continue;
                }
                String[] row = line.split("\t", -1);
                check(row[2].isEmpty(), "error rows are not replayed");
                String[] a = row[1].split(";", -1);
                List<Double> v = new ArrayList<>();
                for (String t : a) {
                    if (!t.contains(",") && !t.isEmpty()) {
                        v.add(Double.parseDouble(t));
                    }
                }
                double scale = row[4].isEmpty() ? 0.0 : Double.parseDouble(row[4]);
                double[] expected = numbers(row[3]);
                double[] got;
                double bound;
                switch (row[0]) {
                    case "czt" -> {
                        double[] x = numbers(a[3]);
                        int m = v.get(2).intValue();
                        got = f32 ? widen(Czt.czt(narrow(x), v.get(0).floatValue(), v.get(1).floatValue(), m))
                                : Czt.czt(x, v.get(0), v.get(1), m);
                        bound = scale * 32 * (x.length / 2 + 1);
                    }
                    case "czt_spiral" -> {
                        double[] x = numbers(a[5]);
                        int m = v.get(4).intValue();
                        got = f32 ? widen(Czt.cztSpiral(narrow(x), v.get(0).floatValue(), v.get(1).floatValue(),
                                v.get(2).floatValue(), v.get(3).floatValue(), m))
                                : Czt.cztSpiral(x, v.get(0), v.get(1), v.get(2), v.get(3), m);
                        bound = scale * 16 * (x.length / 2) * (m + 1);
                    }
                    case "zoom_fft" -> {
                        double[] x = realParts(numbers(a[5]));
                        int m = v.get(3).intValue();
                        boolean include = v.get(4) == 1;
                        got = f32 ? widen(Czt.zoomFft(narrow(x), v.get(0).floatValue(), v.get(1).floatValue(),
                                v.get(2).floatValue(), include, m))
                                : Czt.zoomFft(x, v.get(0), v.get(1), v.get(2), include, m);
                        bound = scale * 32 * (x.length + 1);
                    }
                    case "band_frequencies" -> {
                        int m = v.get(2).intValue();
                        boolean include = Integer.parseInt(a[3]) == 1;
                        got = f32 ? widen(Czt.bandFrequencies(v.get(0).floatValue(), v.get(1).floatValue(),
                                include, m))
                                : Czt.bandFrequencies(v.get(0), v.get(1), include, m);
                        bound = v.get(1) * 4;
                    }
                    default -> throw new AssertionError("unknown function " + row[0]);
                }
                check(got.length == expected.length, "length of row " + row[0]);
                for (int i = 0; i < got.length; i++) {
                    check(Math.abs(got[i] - expected[i]) <= bound * epsilon,
                            row[0] + " differs at " + i + ": " + got[i] + " and " + expected[i]);
                }
                rows++;
            }
        }
        check(rows > 180, "too few rows replayed: " + rows);
    }

    private static void rejects(Runnable call, ErrorKind kind, String argument) {
        try {
            call.run();
        } catch (CztException error) {
            check(error.kind() == kind && error.argument().equals(argument) && !error.reason().isEmpty(),
                    "wrong error: " + error.getMessage());
            check(error.getMessage().contains(argument), "message lacks the argument");
            return;
        }
        throw new AssertionError("no error for " + argument);
    }

    /** Given input that the C library rejects, then an exception names the kind and its fields. */
    static void errors() {
        rejects(() -> Czt.cztDirect(new double[] {1, 0}, Double.NaN, 0.0, 1), ErrorKind.INVALID_INPUT, "start");
        rejects(() -> Czt.czt(new double[] {1, 0}, 0.0, 2.0, 1), ErrorKind.INVALID_INPUT, "step");
        rejects(() -> Czt.czt(new float[] {1, 0}, 0f, 2f, 1), ErrorKind.INVALID_INPUT, "step");
        rejects(() -> Czt.cztSpiral(new double[] {1, 0}, 0, 0, 1, 0, 1), ErrorKind.INVALID_INPUT, "a");
        rejects(() -> Czt.bandFrequencies(-1.0, 1.0, true, 3), ErrorKind.INVALID_INPUT, "low");
        rejects(() -> Czt.zoomFft(new double[] {1.0}, 0.0, 1.0, 0.0, false, 3), ErrorKind.INVALID_INPUT, "rate");
        rejects(() -> Czt.czt(new double[] {1, 0}, 0.0, 0.5, -1), ErrorKind.INVALID_INPUT, "m");
        rejects(() -> Czt.czt(new double[] {1}, 0.0, 0.5, 1), ErrorKind.LENGTH, "x");
        check(Czt.cztScratchLen(1L << 63, 1L << 63).isEmpty(), "overflow gives empty");
        check(Czt.cztScratchLen(5, 4).getAsLong() == 16, "scratch of 5 and 4");
    }

    /** Given the same input, then the direct sum and the fast transform agree. */
    static void directMatchesFast() {
        double[] x = new double[32];
        for (int i = 0; i < 16; i++) {
            x[2 * i] = i % 3;
            x[2 * i + 1] = -i;
        }
        double[] direct = Czt.cztDirect(x, 0.0, 0.0625, 16);
        double[] fast = Czt.czt(x, 0.0, 0.0625, 16);
        for (int i = 0; i < direct.length; i++) {
            check(Math.abs(direct[i] - fast[i]) < 1e-12, "direct and fast differ");
        }
    }

    /** Given the uncertain forms, then the variances and the other functions give known values. */
    static void others() {
        Uncertain u = Czt.cztU(new double[] {1, 0, 1, 0}, new double[] {0.5, 0.5, 0.5, 0.5}, 0.0, 0.25, 2);
        check(u.values().length == 4 && u.variance().length == 6, "sizes of cztU");
        check(Math.abs(u.variance()[0] - 0.5) < 1e-12, "variance of the real part is 0.5");
        Uncertain32 w = Czt.cztU(new float[] {1, 0, 1, 0}, new float[] {0.5f, 0.5f, 0.5f, 0.5f}, 0f, 0.25f, 2);
        check(Math.abs(w.variance()[0] - 0.5f) < 1e-5, "float variance");
        double[] x = {1, 0, 2, 0, 3, 0, 4, 0};
        double[] back = Czt.frftInverse(Czt.frft(x, 0.25));
        for (int i = 0; i < x.length; i++) {
            check(Math.abs(back[i] - x[i]) < 1e-9, "frft inverse");
        }
        check(Czt.czt(x, 0.0, 0.25, 2).length == 4, "czt length");
        check(Czt.cztBatch(x, 2, 0.0, 0.25, 2).length == 8, "batch length");
        check(Czt.dtftBandReal(new double[] {1, 2, 3}, 0.0, 0.1, 4).length == 8, "real band");
        check(Czt.dtftBand(x, 0.0, 0.1, 3).length == 6, "complex band");
        check(Czt.dtftBandRealU(new double[] {1, 2}, new double[] {0.1, 0.1}, 0.0, 0.1, 2).variance().length == 6,
                "real band variance");
        check(Czt.dtftBandU(x, new double[8], 0.0, 0.1, 2).values().length == 4, "band variance");
        check(Czt.frftU(x, new double[8], 0.25).values().length == 8, "frftU");
        check(Czt.zoomFftU(new double[] {1, 2, 3, 4}, new double[4], 0.0, 0.25, 1.0, false, 2).values().length == 4,
                "zoomFftU");
        AmplitudePhase p = Czt.amplitudePhaseU(10.0, 0.0, 0.01, 0.04, 0.0);
        check(Math.abs(p.amplitude() - 0.1) < 1e-12 && Math.abs(p.phase() - 0.02) < 1e-12, "uncertainty of 10");
        check(Math.abs(Czt.amplitudePhaseU(10f, 0f, 0.01f, 0.04f, 0f).amplitude() - 0.1f) < 1e-5, "float amplitude");
    }

    /** Given 4 threads, when each calls the library many times, then every result is the same. */
    static void threads() throws Exception {
        double[] x = new double[64];
        for (int i = 0; i < x.length; i++) {
            x[i] = Math.sin(i);
        }
        double[] want = Czt.czt(x, 0.0, 0.03125, 32);
        AtomicInteger bad = new AtomicInteger();
        Thread[] pool = new Thread[4];
        for (int t = 0; t < pool.length; t++) {
            pool[t] = new Thread(() -> {
                for (int i = 0; i < 200; i++) {
                    double[] got = Czt.czt(x, 0.0, 0.03125, 32);
                    if (!java.util.Arrays.equals(got, want)) {
                        bad.incrementAndGet();
                    }
                }
            });
            pool[t].start();
        }
        for (Thread thread : pool) {
            thread.join();
        }
        check(bad.get() == 0, "a thread saw a different result");
    }

    /**
     * Given the independent mpmath rows of tests/sverif/generated/fresh_points.tsv, when Java
     * runs the variance and phase extensions, then values, variances and phases match them.
     */
    static void freshExtensions(boolean single) throws Exception {
        List<String> lines = Files.readAllLines(ROOT.resolve("tests/sverif/generated/fresh_points.tsv"));
        double epsilon = Math.pow(2, single ? -23 : -52);
        int variances = 0;
        int phases = 0;
        for (String line : lines) {
            if (line.isEmpty() || line.startsWith("#") || line.startsWith("function")) {
                continue;
            }
            String[] row = line.split("\t", -1);
            String name = row[0];
            if (!name.endsWith("_u")) {
                continue;
            }
            String[] a = row[1].split(";", -1);
            double[] want = numbers(row[2]);
            double scale = Math.max(1.0, Double.parseDouble(row[4]));
            if (name.equals("amplitude_phase_u")) {
                AmplitudePhase ap = Czt.amplitudePhaseU(Double.parseDouble(a[0]), Double.parseDouble(a[1]),
                        Double.parseDouble(a[2]), Double.parseDouble(a[3]), Double.parseDouble(a[4]));
                if (single) {
                    var small = Czt.amplitudePhaseU((float) Double.parseDouble(a[0]), (float) Double.parseDouble(a[1]),
                            (float) Double.parseDouble(a[2]), (float) Double.parseDouble(a[3]), (float) Double.parseDouble(a[4]));
                    ap = new AmplitudePhase(small.amplitude(), small.phase());
                }
                check(Math.abs(ap.amplitude() - want[0]) <= 64 * epsilon, "amplitude of mpmath row");
                check(Math.abs(ap.phase() - want[1]) <= 64 * epsilon, "phase of mpmath row");
                phases++;
                continue;
            }
            double start = Double.parseDouble(a[0]);
            double step = Double.parseDouble(a[1]);
            int m = Integer.parseInt(a[2]);
            double[] x = numbers(a[3]);
            double[] sd = numbers(a[4]);
            Uncertain u;
            switch (name) {
                case "czt_u" -> u = Czt.cztU(x, sd, start, step, m);
                case "frft_u" -> u = Czt.frftU(x, sd, step);
                case "dtft_band_u" -> u = Czt.dtftBandU(x, sd, start, step, m);
                case "dtft_band_real_u" -> u = Czt.dtftBandRealU(realParts(x), realParts(sd), start, step, m);
                case "zoom_fft_u" -> u = Czt.zoomFftU(realParts(x), realParts(sd), start, start + m * step, 1.0, false, m);
                default -> throw new AssertionError("unknown function " + name);
            }
            if (single) {
                float[] xf = narrow(x);
                float[] sf = narrow(sd);
                Uncertain32 small = switch (name) {
                    case "czt_u" -> Czt.cztU(xf, sf, (float) start, (float) step, m);
                    case "frft_u" -> Czt.frftU(xf, sf, (float) step);
                    case "dtft_band_u" -> Czt.dtftBandU(xf, sf, (float) start, (float) step, m);
                    case "dtft_band_real_u" -> Czt.dtftBandRealU(narrow(realParts(x)), narrow(realParts(sd)), (float) start, (float) step, m);
                    case "zoom_fft_u" -> Czt.zoomFftU(narrow(realParts(x)), narrow(realParts(sd)), (float) start, (float) (start + m * step), 1f, false, m);
                    default -> throw new AssertionError("unknown function " + name);
                };
                u = new Uncertain(widen(small.values()), widen(small.variance()));
            }
            double bound = scale * 32 * (x.length / 2 + 1) * (m + 1) * epsilon;
            check(u.values().length == 2 * m && u.variance().length == 3 * m, "sizes of " + name);
            for (int i = 0; i < 2 * m; i++) {
                check(Math.abs(u.values()[i] - want[i]) <= bound, name + " value differs at " + i);
            }
            for (int i = 0; i < 3 * m; i++) {
                check(Math.abs(u.variance()[i] - want[2 * m + i]) <= bound, name + " variance differs at " + i);
            }
            variances++;
        }
        check(variances >= 100 && phases >= 20, "coverage of the mpmath extension rows");
    }

    /**
     * Run the tests.
     *
     * @param args not used
     * @throws Exception when a test fails
     */
    public static void main(String[] args) throws Exception {
        coverage();
        replay();
        freshExtensions(false);
        freshExtensions(true);
        errors();
        directMatchesFast();
        others();
        threads();
        System.out.println(String.format(Locale.ROOT, "java tests passed"));
    }
}
