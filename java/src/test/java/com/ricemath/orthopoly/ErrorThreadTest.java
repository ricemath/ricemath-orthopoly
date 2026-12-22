package com.ricemath.orthopoly;

import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.concurrent.CountDownLatch;

/**
 * Given input that the library rejects, when a method is called, then an exception names the error
 * kind and its fields and the process goes on; given 4 threads, when they call the library at the
 * same time, then every result is right. Run: java ErrorThreadTest
 */
public final class ErrorThreadTest {
    private ErrorThreadTest() {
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

    /**
     * Runs the checks.
     *
     * @param argv not used
     * @throws Exception when a thread fails
     */
    public static void main(String[] argv) throws Exception {
        check(kindOf(() -> Orthopoly.chebyshevSeries(new double[0], 0.5)) == ErrorKind.EMPTY_SLICE, "empty series");
        check(kindOf(() -> Orthopoly.legendrePAll(0.5, 0)) == ErrorKind.EMPTY_SLICE, "empty all");
        check(kindOf(() -> Orthopoly.legendreP(Orthopoly.maxOrder() + 1, 0.5)) == ErrorKind.ORDER_TOO_LARGE, "order");
        check(kindOf(() -> Orthopoly.gaussFromRecurrence(new double[2], new double[3])) == ErrorKind.LENGTH_MISMATCH, "length");
        check(kindOf(() -> Orthopoly.legendrePAll(0.5, -1)) == ErrorKind.INVALID_INPUT, "negative length");
        try {
            Orthopoly.legendreP(Orthopoly.maxOrder() + 1, 0.5);
        } catch (OrthopolyException e) {
            check(e.limit() == Orthopoly.maxOrder() && e.value() == Orthopoly.maxOrder() + 1, "fields");
            check(!e.field().isEmpty(), "name of the argument");
        }
        check(Orthopoly.legendreP(2, 0.5) == -0.125, "legendre P2(0.5)");
        check(Orthopoly.version().length() > 0, "version");
        AtomicInteger bad = new AtomicInteger();
        CountDownLatch start = new CountDownLatch(1);
        List<Thread> threads = new ArrayList<>();
        for (int t = 0; t < 4; t++) {
            Thread th = new Thread(() -> {
                try {
                    start.await();
                } catch (InterruptedException error) {
                    Thread.currentThread().interrupt();
                    throw new AssertionError(error);
                }
                for (int i = 0; i < 2000; i++) {
                    if (Orthopoly.legendreP(2, 0.5) != -0.125 || Orthopoly.gaussLegendre(4).nodes().length != 4) {
                        bad.incrementAndGet();
                    }
                }
            });
            th.setUncaughtExceptionHandler((thread, error) -> bad.incrementAndGet());
            threads.add(th);
            th.start();
        }
        start.countDown();
        for (Thread th : threads) {
            th.join();
        }
        check(bad.get() == 0, "4 threads");
        System.out.println("errors and threads: ok");
    }
}
