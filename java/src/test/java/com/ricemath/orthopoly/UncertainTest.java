package com.ricemath.orthopoly;

/**
 * Given measured numbers, when the Propagate methods run, then the nominal value is the plain
 * result, the standard deviation follows the gradient and the correlation, and the diagnostics of
 * the library reach the caller. Run: java UncertainTest
 */
public final class UncertainTest {
    private UncertainTest() {
    }

    /** One propagation function with its plain twin. */
    private interface Plain {
        double[] eval(double[] in);
    }

    private interface Prop {
        Propagated[] run(double[] in, double[] sd, double[][] corr);
    }

    private static void check(boolean ok, String what) {
        if (!ok) {
            System.out.println("FAIL " + what);
            System.exit(1);
        }
    }

    private static ErrorKind kindOf(Runnable r) {
        try {
            r.run();
        } catch (OrthopolyException e) {
            return e.kind();
        }
        return null;
    }

    private static Propagated[] pair(PropagatedPair p) {
        return new Propagated[] {p.value(), p.derivative()};
    }

    private static double variance(double[] g, double[] u, double[][] r) {
        double sum = 0.0;
        for (int i = 0; i < g.length; i++) {
            for (int j = 0; j < g.length; j++) {
                sum += g[i] * g[j] * u[i] * u[j] * (r == null ? (i == j ? 1.0 : 0.0) : r[i][j]);
            }
        }
        return sum;
    }

    private static boolean close(double a, double b) {
        return Math.abs(a - b) <= 1e-12 * Math.max(1.0, Math.abs(b));
    }

    private static void measured() {
        Measured m = new Measured(1.5, 0.25);
        check(m.value() == 1.5 && m.stdDev() == 0.25, "Measured keeps the fields");
        check(new Measured(2.0, 0.0).stdDev() == 0.0, "zero standard deviation");
        Measured e = Measured.exact(-3.0);
        check(e.value() == -3.0 && e.stdDev() == 0.0, "exact");
        check(Measured.values(m, e)[1] == -3.0 && Measured.stdDevs(m, e)[0] == 0.25, "arrays of measured numbers");
        for (double bad : new double[] {-1.0, Double.POSITIVE_INFINITY, Double.NaN}) {
            try {
                new Measured(1.0, bad);
                check(false, "bad standard deviation " + bad);
            } catch (OrthopolyException x) {
                check(x.kind() == ErrorKind.BAD_STD_DEV && x.field().equals("std_dev"), "kind and field " + bad);
            }
        }
    }

    private static void coverage() {
        double x = 0.3;
        double[] one = {x};
        double[] two = {0.7, x};
        double[] three = {0.4, 0.9, x};
        long n = 5;
        String[] names = {"legendreP", "chebyshevT", "chebyshevU", "hermiteH", "hermiteHe", "laguerreL",
            "gegenbauerC", "genLaguerreL", "jacobiP"};
        Plain[] plain = {
            in -> new double[] {Orthopoly.legendreP(n, in[0])},
            in -> new double[] {Orthopoly.chebyshevT(n, in[0])},
            in -> new double[] {Orthopoly.chebyshevU(n, in[0])},
            in -> new double[] {Orthopoly.hermiteH(n, in[0])},
            in -> new double[] {Orthopoly.hermiteHe(n, in[0])},
            in -> new double[] {Orthopoly.laguerreL(n, in[0])},
            in -> new double[] {Orthopoly.gegenbauerC(n, in[0], in[1])},
            in -> new double[] {Orthopoly.genLaguerreL(n, in[0], in[1])},
            in -> new double[] {Orthopoly.jacobiP(n, in[0], in[1], in[2])},
        };
        Plain[] plainD = {
            in -> d(Orthopoly.legendrePWithDerivative(n, in[0])),
            in -> d(Orthopoly.chebyshevTWithDerivative(n, in[0])),
            in -> d(Orthopoly.chebyshevUWithDerivative(n, in[0])),
            in -> d(Orthopoly.hermiteHWithDerivative(n, in[0])),
            in -> d(Orthopoly.hermiteHeWithDerivative(n, in[0])),
            in -> d(Orthopoly.laguerreLWithDerivative(n, in[0])),
            in -> d(Orthopoly.gegenbauerCWithDerivative(n, in[0], in[1])),
            in -> d(Orthopoly.genLaguerreLWithDerivative(n, in[0], in[1])),
            in -> d(Orthopoly.jacobiPWithDerivative(n, in[0], in[1], in[2])),
        };
        Prop[] prop = {
            (v, s, c) -> new Propagated[] {Orthopoly.legendrePPropagate(n, v, s, c)},
            (v, s, c) -> new Propagated[] {Orthopoly.chebyshevTPropagate(n, v, s, c)},
            (v, s, c) -> new Propagated[] {Orthopoly.chebyshevUPropagate(n, v, s, c)},
            (v, s, c) -> new Propagated[] {Orthopoly.hermiteHPropagate(n, v, s, c)},
            (v, s, c) -> new Propagated[] {Orthopoly.hermiteHePropagate(n, v, s, c)},
            (v, s, c) -> new Propagated[] {Orthopoly.laguerreLPropagate(n, v, s, c)},
            (v, s, c) -> new Propagated[] {Orthopoly.gegenbauerCPropagate(n, v, s, c)},
            (v, s, c) -> new Propagated[] {Orthopoly.genLaguerreLPropagate(n, v, s, c)},
            (v, s, c) -> new Propagated[] {Orthopoly.jacobiPPropagate(n, v, s, c)},
        };
        Prop[] propD = {
            (v, s, c) -> pair(Orthopoly.legendrePWithDerivativePropagate(n, v, s, c)),
            (v, s, c) -> pair(Orthopoly.chebyshevTWithDerivativePropagate(n, v, s, c)),
            (v, s, c) -> pair(Orthopoly.chebyshevUWithDerivativePropagate(n, v, s, c)),
            (v, s, c) -> pair(Orthopoly.hermiteHWithDerivativePropagate(n, v, s, c)),
            (v, s, c) -> pair(Orthopoly.hermiteHeWithDerivativePropagate(n, v, s, c)),
            (v, s, c) -> pair(Orthopoly.laguerreLWithDerivativePropagate(n, v, s, c)),
            (v, s, c) -> pair(Orthopoly.gegenbauerCWithDerivativePropagate(n, v, s, c)),
            (v, s, c) -> pair(Orthopoly.genLaguerreLWithDerivativePropagate(n, v, s, c)),
            (v, s, c) -> pair(Orthopoly.jacobiPWithDerivativePropagate(n, v, s, c)),
        };
        for (int f = 0; f < names.length; f++) {
            double[] in = f < 6 ? one : f < 8 ? two : three;
            double[] sd = new double[in.length];
            for (int i = 0; i < sd.length; i++) {
                sd[i] = 0.01 * (i + 1);
            }
            double[][] eye = new double[in.length][in.length];
            for (int i = 0; i < in.length; i++) {
                eye[i][i] = 1.0;
            }
            for (int variant = 0; variant < 2; variant++) {
                Prop p = variant == 0 ? prop[f] : propD[f];
                double[] want = (variant == 0 ? plain[f] : plainD[f]).eval(in);
                Propagated[] a = p.run(in, sd, null);
                Propagated[] b = p.run(in, sd, eye);
                String tag = names[f] + (variant == 0 ? "" : "WithDerivative");
                check(a.length == want.length, tag + " outputs");
                for (int k = 0; k < a.length; k++) {
                    check(Double.doubleToRawLongBits(a[k].value()) == Double.doubleToRawLongBits(want[k]),
                        tag + " nominal value " + k);
                    check(a[k].isAvailable() && a[k].gradient().length == in.length, tag + " gradient size");
                    check(close(a[k].stdDev() * a[k].stdDev(), variance(a[k].gradient(), sd, null)), tag + " std dev");
                    check(a[k].stdDev() == b[k].stdDev() && a[k].value() == b[k].value(), tag + " identity matrix");
                    check(java.util.Arrays.equals(a[k].gradient(), b[k].gradient()), tag + " identity gradient");
                    double[] zero = new double[in.length];
                    Propagated[] ex = p.run(in, zero, null);
                    check(ex[k].stdDev() == 0.0, tag + " exact inputs");
                }
            }
        }
    }

    private static double[] d(Orthopoly.Derivative v) {
        return new double[] {v.value(), v.derivative()};
    }

    private static void correlated() {
        double[] in = {0.4, 0.9, 0.3};
        double[] sd = {0.02, 0.03, 0.05};
        double[][] r = {{1.0, 0.5, 0.25}, {0.5, 1.0, 0.5}, {0.25, 0.5, 1.0}};
        Propagated p = Orthopoly.jacobiPPropagate(4, in, sd, r);
        check(close(p.stdDev() * p.stdDev(), variance(p.gradient(), sd, r)), "correlated variance");
        PropagatedPair q = Orthopoly.jacobiPWithDerivativePropagate(4, in, sd, r);
        check(close(q.derivative().stdDev() * q.derivative().stdDev(), variance(q.derivative().gradient(), sd, r)),
            "correlated variance of the derivative");
        check(p.stdDev() != Orthopoly.jacobiPPropagate(4, in, sd, null).stdDev(), "correlation changes the result");
    }

    private static void diagnostics() {
        String[] names = {"alpha", "x"};
        Propagated u = Propagated.fromNative(Double.NaN, Double.NaN, new double[] {Double.NaN, Double.NaN},
            2 | (2 << 8), "unavailable: test reason", names, "value");
        check(!u.isAvailable(), "unavailable output");
        try {
            u.value();
            check(false, "reading an unavailable output");
        } catch (OrthopolyException e) {
            check(e.kind() == ErrorKind.UNAVAILABLE && e.field().equals("x") && e.reason().contains("test reason"),
                "unavailable exception keeps the reason and the input");
        }
        check(kindOf(u::stdDev) == ErrorKind.UNAVAILABLE && kindOf(u::gradient) == ErrorKind.UNAVAILABLE,
            "every reader throws");
        Propagated w = Propagated.fromNative(1.0, 0.5, new double[] {1.0, 2.0}, 1 | (1 << 8), "near limit", names,
            "value");
        check(w.isAvailable() && w.warnings().size() == 1 && w.warnings().get(0).name().equals("alpha"),
            "warning keeps the input");
        double[] in = {0.3};
        check(kindOf(() -> Orthopoly.legendrePPropagate(2, in, new double[] {-1.0}, null)) == ErrorKind.BAD_STD_DEV,
            "native bad std dev");
        check(kindOf(() -> Orthopoly.legendrePPropagate(2, in, new double[] {Double.NaN}, null))
            == ErrorKind.BAD_STD_DEV, "native NaN std dev");
        check(kindOf(() -> Orthopoly.legendrePPropagate(2, in, new double[] {0.1}, new double[][] {{2.0}}))
            == ErrorKind.BAD_CORRELATION, "native bad correlation");
        check(kindOf(() -> Orthopoly.legendrePPropagate(2, in, new double[] {0.1, 0.1}, null))
            == ErrorKind.LENGTH_MISMATCH, "length");
        check(kindOf(() -> Orthopoly.legendrePPropagate(Orthopoly.maxOrder() + 1, in, new double[] {0.1}, null))
            == ErrorKind.ORDER_TOO_LARGE, "native order error");
        check(kindOf(() -> Orthopoly.jacobiPPropagate(2, new double[] {-1.0, 0.0, 0.1}, new double[] {0, 0, 0}, null))
            != null, "boundary parameter rejected");
    }

    /**
     * Runs the checks.
     *
     * @param argv not used
     */
    /** Given float inputs, when the f32 Propagate methods run, then they match the double form closely. */
    private static void f32() {
        Propagated d = Orthopoly.legendrePPropagate(3, new double[] {0.5}, new double[] {0.25}, null);
        Propagated f = Orthopoly.legendrePPropagate(3, new float[] {0.5f}, new float[] {0.25f}, null);
        check(Math.abs(f.value() - d.value()) < 1e-6, "f32 legendre value");
        check(Math.abs(f.stdDev() - d.stdDev()) < 1e-6, "f32 legendre std_dev");
        check(f.gradient().length == 1, "f32 gradient length");
        PropagatedPair p = Orthopoly.jacobiPWithDerivativePropagate(2, new float[] {0.5f, 0.5f, 0.1f},
            new float[] {0f, 0f, 0.1f}, new float[][] {{1, 0, 0}, {0, 1, 0}, {0, 0, 1}});
        check(p.derivative().gradient().length == 3, "f32 jacobi pair");
        check(kindOf(() -> Orthopoly.legendrePPropagate(3, new float[] {0.5f, 1f}, new float[] {0f}, null))
            == ErrorKind.LENGTH_MISMATCH, "f32 length mismatch");
    }

    public static void main(String[] argv) {
        f32();
        measured();
        coverage();
        correlated();
        diagnostics();
        System.out.println("UncertainTest ok");
    }
}
