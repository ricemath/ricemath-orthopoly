package com.ricemath.orthopoly;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.logging.Handler;
import java.util.logging.Level;
import java.util.logging.LogRecord;
import java.util.logging.Logger;

/**
 * Given the same-name overloads with Measured arguments, when they run, then they agree with the
 * reference, keep the plain bits, warn once near a limit and fail with details.
 * Run: java OverloadTest uncertain_reference.tsv
 */
public final class OverloadTest {
    private OverloadTest() {
    }

    private static void check(boolean ok, String what) {
        if (!ok) {
            System.out.println("FAIL " + what);
            System.exit(1);
        }
    }

    private static Measured m(double v) {
        return new Measured(v, 0.01);
    }

    private static Propagated run(String name, long n, double[] in, boolean deriv) {
        Measured[] a = new Measured[in.length];
        for (int i = 0; i < a.length; i++) {
            a[i] = m(in[i]);
        }
        Measured x = a[a.length - 1];
        return switch (name) {
            case "legendre_p" -> pick(deriv, Orthopoly.legendreP(n, x), Orthopoly.legendrePWithDerivative(n, x));
            case "chebyshev_t" -> pick(deriv, Orthopoly.chebyshevT(n, x), Orthopoly.chebyshevTWithDerivative(n, x));
            case "chebyshev_u" -> pick(deriv, Orthopoly.chebyshevU(n, x), Orthopoly.chebyshevUWithDerivative(n, x));
            case "hermite_h" -> pick(deriv, Orthopoly.hermiteH(n, x), Orthopoly.hermiteHWithDerivative(n, x));
            case "hermite_he" -> pick(deriv, Orthopoly.hermiteHe(n, x), Orthopoly.hermiteHeWithDerivative(n, x));
            case "laguerre_l" -> pick(deriv, Orthopoly.laguerreL(n, x), Orthopoly.laguerreLWithDerivative(n, x));
            case "gegenbauer_c" -> pick(deriv, Orthopoly.gegenbauerC(n, a[0], a[1]),
                Orthopoly.gegenbauerCWithDerivative(n, a[0], a[1]));
            case "gen_laguerre_l" -> pick(deriv, Orthopoly.genLaguerreL(n, a[0], a[1]),
                Orthopoly.genLaguerreLWithDerivative(n, a[0], a[1]));
            case "jacobi_p" -> pick(deriv, Orthopoly.jacobiP(n, a[0], a[1], a[2]),
                Orthopoly.jacobiPWithDerivative(n, a[0], a[1], a[2]));
            default -> null;
        };
    }

    private static Propagated pick(boolean deriv, Propagated one, PropagatedPair two) {
        return deriv ? two.derivative() : one;
    }

    private static void replay(String file) throws Exception {
        int rows = 0;
        for (String line : Files.readAllLines(Path.of(file))) {
            if (line.startsWith("#") || line.isBlank()) {
                continue;
            }
            String[] f = line.split("\t");
            long n = Long.parseLong(f[2]);
            double[] in = Arrays.stream(f[3].split(",")).mapToDouble(Double::parseDouble).toArray();
            double[] want = Arrays.stream(f[4].split(",")).mapToDouble(Double::parseDouble).toArray();
            boolean deriv = !f[1].equals("value");
            if (f[0].startsWith("recurrence_")) {
                recurrenceRow(line, f, n, in, want);
                rows++;
                continue;
            }
            Propagated r = run(f[0], n, in, deriv);
            if (r == null) {
                continue;
            }
            double[] g = r.gradient();
            for (int i = 0; i < want.length; i++) {
                check(Math.abs(g[i] - want[i]) <= 1e-9 * Math.max(1.0, Math.abs(want[i])), "gradient " + line);
            }
            if (!deriv) {
                check(Double.doubleToLongBits(r.value())
                    == Double.doubleToLongBits(plainValue(f[0], n, in)), "bits " + line);
            }
            rows++;
        }
        check(rows > 100, "rows " + rows);
    }

    private static void recurrenceRow(String line, String[] f, long k, double[] in, double[] want) {
        String[] parts = f[0].split("_");
        Family family = switch (parts[1]) {
            case "laguerre" -> Family.LAGUERRE;
            case "gegenbauer" -> Family.GEGENBAUER;
            case "jacobi" -> Family.JACOBI;
            default -> throw new IllegalStateException(f[0]);
        };
        double[] values = {in[0], in.length > 1 ? in[1] : 0.0};
        PropagatedPair pair = Orthopoly.recurrenceCoefficientsPropagate(family, k, values, new double[] {1.0, 1.0}, null);
        Propagated got = parts[2].equals("alpha") ? pair.value() : pair.derivative();
        if (f[1].equals("value")) {
            check(Math.abs(got.value() - want[0]) <= 1e-9 * Math.max(1.0, Math.abs(want[0])), "value " + line);
        } else {
            for (int i = 0; i < want.length; i++) {
                check(Math.abs(got.gradient()[i] - want[i]) <= 1e-9 * Math.max(1.0, Math.abs(want[i])), "gradient " + line);
            }
        }
    }

    private static double plainValue(String name, long n, double[] in) {
        double x = in[in.length - 1];
        return switch (name) {
            case "legendre_p" -> Orthopoly.legendreP(n, x);
            case "chebyshev_t" -> Orthopoly.chebyshevT(n, x);
            case "chebyshev_u" -> Orthopoly.chebyshevU(n, x);
            case "hermite_h" -> Orthopoly.hermiteH(n, x);
            case "hermite_he" -> Orthopoly.hermiteHe(n, x);
            case "laguerre_l" -> Orthopoly.laguerreL(n, x);
            case "gegenbauer_c" -> Orthopoly.gegenbauerC(n, in[0], x);
            case "gen_laguerre_l" -> Orthopoly.genLaguerreL(n, in[0], x);
            default -> Orthopoly.jacobiP(n, in[0], in[1], x);
        };
    }

    private static void plain() {
        double d = Orthopoly.legendreP(3, 0.5);
        float f = Orthopoly.legendreP(3, 0.5f);
        check(d == -0.4375 && f == -0.4375f, "plain overloads resolve");
        Propagated p = Orthopoly.legendreP(3, Measured.exact(0.5));
        check(p.value() == d && p.stdDev() == 0.0, "exact input");
    }

    private static void limit() {
        List<LogRecord> seen = new ArrayList<>();
        Handler h = new Handler() {
            @Override
            public void publish(LogRecord r) {
                seen.add(r);
            }

            @Override
            public void flush() {
            }

            @Override
            public void close() {
            }
        };
        Logger logger = Logger.getLogger("com.ricemath.orthopoly");
        logger.addHandler(h);
        Propagated p = Orthopoly.jacobiP(3, new Measured(-0.99, 0.01), m(0.5), m(0.1));
        check(p.warnings().size() == 1 && p.warnings().get(0).name().equals("alpha"), "warning names the input");
        check(p.toString().contains("near_limit") && p.toString().contains("alpha"), "toString " + p);
        long warnings = seen.stream().filter(r -> r.getLevel() == Level.WARNING).count();
        check(warnings == 1, "one WARNING, got " + warnings);
        Orthopoly.jacobiP(3, m(0.5), m(0.5), m(0.1));
        check(seen.size() == 1, "no log without warning");
        logger.removeHandler(h);
    }

    private static void failure() {
        try {
            Orthopoly.jacobiP(3, m(-1.0), m(0.5), m(0.1));
            check(false, "alpha=-1 must throw");
        } catch (OrthopolyException e) {
            check("alpha".equals(e.field()), "field alpha, got " + e.field());
        }
        try {
            Orthopoly.recurrenceCoefficients(Family.JACOBI, m(-1.0), m(0.5), 3);
            check(false, "recurrence alpha=-1 must throw");
        } catch (OrthopolyException e) {
            check(e.kind() == ErrorKind.INVALID_INPUT, "recurrence kind, got " + e.kind());
        }
    }

    /**
     * Runs the checks.
     *
     * @param args the path of the reference table
     * @throws Exception when the table cannot be read
     */
    public static void main(String[] args) throws Exception {
        plain();
        replay(args[0]);
        limit();
        failure();
        System.out.println("OverloadTest ok");
    }
}
