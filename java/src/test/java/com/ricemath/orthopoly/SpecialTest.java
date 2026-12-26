package com.ricemath.orthopoly;

import com.ricemath.orthopoly.Orthopoly.Phase;
import com.ricemath.orthopoly.Orthopoly.ZernikeNorm;
import com.ricemath.orthopoly.Orthopoly.ZernikeOrder;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;

/**
 * Given the reference files of tests/fixtures, when each associated Legendre and Zernike method is
 * called, then the result is within the tolerance of the Rust tests; and invalid input throws.
 * Run: java SpecialTest fixtures-directory
 */
public final class SpecialTest {
    private SpecialTest() {
    }

    private static Double p(String s) {
        return s.equals("NA") ? null : Double.valueOf(s);
    }

    private static boolean near(double got, Double want, double rel, double abs) {
        return want == null || Math.abs(got - want) <= rel * Math.abs(want) + abs;
    }

    private static List<String[]> rows(Path path) throws Exception {
        return Files.readAllLines(path).stream()
            .filter(l -> !l.isEmpty() && l.charAt(0) != '#' && !l.startsWith("kind"))
            .map(l -> l.split("\t")).toList();
    }

    private static void fail(String message) {
        System.out.println("FAIL " + message);
        System.exit(1);
    }

    /**
     * Runs the check.
     *
     * @param argv the directory of the reference files
     * @throws Exception when a file cannot be read
     */
    public static void main(String[] argv) throws Exception {
        Path dir = Path.of(argv[0]);
        int count = 0;
        Phase cs = Phase.CONDON_SHORTLEY;
        for (String[] f : rows(dir.resolve("assoc_legendre.tsv"))) {
            long l = Long.parseLong(f[1]);
            long m = Long.parseLong(f[2]);
            double a = f[3].equals("pi") ? Math.PI : Double.parseDouble(f[3]);
            Double[] want = {p(f[4]), p(f[5]), p(f[6])};
            double[] got;
            if (f[0].equals("val")) {
                got = new double[] {Orthopoly.assocLegendreP(l, m, a, cs), Orthopoly.assocLegendrePOrthonormal(l, m, a, cs),
                    Orthopoly.assocLegendrePSchmidt(l, m, a, cs)};
            } else {
                got = new double[] {Orthopoly.assocLegendrePWithDtheta(l, m, a, cs).derivative(),
                    Orthopoly.assocLegendrePOrthonormalWithDtheta(l, m, a, cs).derivative(),
                    Orthopoly.assocLegendrePSchmidtWithDtheta(l, m, a, cs).derivative()};
            }
            double slack = l >= 200 && (f[0].equals("dth") || Math.abs(a) > 0.99) ? 50 : 1;
            for (int i = 0; i < 3; i++) {
                count++;
                if (!near(got[i], want[i], 2e-11 * slack, 1e-14 * slack)) {
                    fail("assoc_legendre " + String.join(" ", f) + " column " + i + ": got " + got[i]);
                }
            }
        }
        for (String[] f : rows(dir.resolve("zernike.tsv"))) {
            long n = Long.parseLong(f[1]);
            long m = Long.parseLong(f[2]);
            double x = Double.parseDouble(f[3]);
            double y = Double.parseDouble(f[4]);
            if (f[0].equals("rad")) {
                Orthopoly.Derivative d = Orthopoly.zernikeRadialWithDerivative(n, m, x);
                count += 2;
                if (!near(Orthopoly.zernikeRadial(n, m, x), p(f[4]), 1e-10, 1e-12) || !near(d.value(), p(f[4]), 1e-10, 1e-12)
                    || !near(d.derivative(), p(f[5]), 1e-10, 1e-12)) {
                    fail("zernike radial " + String.join(" ", f));
                }
            } else if (f[0].equals("xy")) {
                for (int k = 0; k < 2; k++) {
                    ZernikeNorm norm = k == 0 ? ZernikeNorm.UNIT : ZernikeNorm.ORTHONORMAL;
                    Orthopoly.Gradient g = Orthopoly.zernikeWithGradient(n, m, x, y, norm);
                    Double[] w = {p(f[5 + 3 * k]), p(f[6 + 3 * k]), p(f[7 + 3 * k])};
                    count += 3;
                    if (!near(g.value(), w[0], 1e-10, 1e-12) || !near(g.dx(), w[1], 1e-10, 1e-12) || !near(g.dy(), w[2], 1e-10, 1e-12)) {
                        fail("zernike gradient " + String.join(" ", f));
                    }
                    double r = Math.sqrt(x * x + y * y);
                    if (r > 0 && r <= 1 && !near(Orthopoly.zernike(n, m, r, Math.atan2(y, x), norm), w[0], 1e-9, 1e-11)) {
                        fail("zernike polar " + String.join(" ", f));
                    }
                }
            }
        }
        if (count == 0) {
            fail("no rows");
        }
        invalid();
        System.out.println("special fixtures: " + count + " values compared");
    }

    private static void expect(Runnable call, String name) {
        try {
            call.run();
        } catch (OrthopolyException e) {
            return;
        }
        fail("no exception for " + name);
    }

    // Given input that the library rejects, each method throws an OrthopolyException.
    private static void invalid() {
        Phase cs = Phase.CONDON_SHORTLEY;
        expect(() -> Orthopoly.assocLegendreP(2, 3, 0.5, cs), "order above degree");
        expect(() -> Orthopoly.assocLegendreP(2, 1, 2.0, cs), "x outside range");
        expect(() -> Orthopoly.assocLegendrePAll(2, Double.NaN, Phase.OMITTED), "nan");
        expect(() -> Orthopoly.realSphericalHarmonic(2, 3, 0.5, 0.5, cs), "harmonic order");
        expect(() -> Orthopoly.zernikeRadial(3, 0, 0.5), "parity");
        expect(() -> Orthopoly.zernikeRadial(2, 0, 1.5), "rho");
        expect(() -> Orthopoly.zernikeRms(new double[0], ZernikeOrder.OSA, ZernikeNorm.UNIT), "empty");
        expect(() -> Orthopoly.zernikeOsaToNm(Long.MAX_VALUE), "index");
        expect(() -> Orthopoly.assocLegendreP(2, 3, 0.5f, cs), "float order above degree");
        Orthopoly.ZernikeIndex nm = Orthopoly.zernikeOsaToNm(4);
        if (Orthopoly.zernikeNmToOsa(nm.n(), nm.m()) != 4) {
            fail("osa round trip");
        }
    }
}
