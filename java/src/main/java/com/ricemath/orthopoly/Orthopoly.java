package com.ricemath.orthopoly;

import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;

/**
 * Orthogonal polynomials, recurrence coefficients and Gauss quadrature rules.
 *
 * <p>Each method calls the C library of this package. A method with {@code double} arguments gives
 * a {@code double} result; the overload with {@code float} arguments gives a {@code float}
 * result. A call that the library rejects throws {@link OrthopolyException}.
 */
public final class Orthopoly {
    private Orthopoly() {
    }

    /**
     * A value and its first derivative.
     *
     * @param value the value
     * @param derivative the first derivative
     */
    public record Derivative(double value, double derivative) {
    }

    /**
     * A pair of monic recurrence coefficients.
     *
     * @param alpha the coefficient alpha
     * @param beta the coefficient beta
     */
    public record RecurrencePair(double alpha, double beta) {
    }

    /**
     * The end points of the support interval.
     *
     * @param lo the lower end point
     * @param hi the upper end point
     */
    public record Support(double lo, double hi) {
    }

    /**
     * A Gauss rule.
     *
     * @param nodes the nodes
     * @param weights the weights
     */
    public record Rule(double[] nodes, double[] weights) {
    }

    /**
     * Monic recurrence coefficients.
     *
     * @param alpha the coefficients alpha
     * @param beta the coefficients beta
     */
    public record MonicPairs(double[] alpha, double[] beta) {
    }

    /**
     * A value and its first derivative (float form).
     *
     * @param value the value
     * @param derivative the first derivative
     */
    public record DerivativeF32(float value, float derivative) {
    }

    /**
     * A pair of monic recurrence coefficients (float form).
     *
     * @param alpha the coefficient alpha
     * @param beta the coefficient beta
     */
    public record RecurrencePairF32(float alpha, float beta) {
    }

    /**
     * The end points of the support interval (float form).
     *
     * @param lo the lower end point
     * @param hi the upper end point
     */
    public record SupportF32(float lo, float hi) {
    }

    /**
     * A Gauss rule (float form).
     *
     * @param nodes the nodes
     * @param weights the weights
     */
    public record RuleF32(float[] nodes, float[] weights) {
    }

    /**
     * Monic recurrence coefficients (float form).
     *
     * @param alpha the coefficients alpha
     * @param beta the coefficients beta
     */
    public record MonicPairsF32(float[] alpha, float[] beta) {
    }

    /**
     * Value of the Legendre P polynomial of order {@code n}.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    public static double legendreP(long n, double x) {
        return Native.run(arena -> {
            MemorySegment out = arena.allocate(8L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("legendre_p", "i", "ldpp").invokeExact(n, x, out, err), err);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        });
    }

    /**
     * Value and first derivative of the Legendre P polynomial of order {@code n}.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    public static Derivative legendrePWithDerivative(long n, double x) {
        return Native.run(arena -> {
            MemorySegment value = arena.allocate(8L * Math.max(1, 1), 8);
            MemorySegment derivative = arena.allocate(8L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("legendre_p_with_derivative", "i", "ldppp").invokeExact(n, x, value, derivative, err), err);
            return new Derivative(value.get(ValueLayout.JAVA_DOUBLE, 0), derivative.get(ValueLayout.JAVA_DOUBLE, 0));
        });
    }

    /**
     * Values of the Legendre P polynomials of orders 0 to {@code len - 1}.
     *
     * @param x the point
     * @param len the number of orders, 1 or more
     * @return an array of {@code len} values
     * @throws OrthopolyException when the library rejects the input
     */
    public static double[] legendrePAll(double x, int len) {
        return Native.run(arena -> {
            long n = Native.size(len, "len");
            MemorySegment out = arena.allocate(8L * Math.max(n, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("legendre_p_all", "i", "dplp").invokeExact(x, out, n, err), err);
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        });
    }

    /**
     * Value of the Chebyshev T polynomial of order {@code n}.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    public static double chebyshevT(long n, double x) {
        return Native.run(arena -> {
            MemorySegment out = arena.allocate(8L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("chebyshev_t", "i", "ldpp").invokeExact(n, x, out, err), err);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        });
    }

    /**
     * Value and first derivative of the Chebyshev T polynomial of order {@code n}.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    public static Derivative chebyshevTWithDerivative(long n, double x) {
        return Native.run(arena -> {
            MemorySegment value = arena.allocate(8L * Math.max(1, 1), 8);
            MemorySegment derivative = arena.allocate(8L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("chebyshev_t_with_derivative", "i", "ldppp").invokeExact(n, x, value, derivative, err), err);
            return new Derivative(value.get(ValueLayout.JAVA_DOUBLE, 0), derivative.get(ValueLayout.JAVA_DOUBLE, 0));
        });
    }

    /**
     * Values of the Chebyshev T polynomials of orders 0 to {@code len - 1}.
     *
     * @param x the point
     * @param len the number of orders, 1 or more
     * @return an array of {@code len} values
     * @throws OrthopolyException when the library rejects the input
     */
    public static double[] chebyshevTAll(double x, int len) {
        return Native.run(arena -> {
            long n = Native.size(len, "len");
            MemorySegment out = arena.allocate(8L * Math.max(n, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("chebyshev_t_all", "i", "dplp").invokeExact(x, out, n, err), err);
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        });
    }

    /**
     * Value of the Chebyshev U polynomial of order {@code n}.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    public static double chebyshevU(long n, double x) {
        return Native.run(arena -> {
            MemorySegment out = arena.allocate(8L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("chebyshev_u", "i", "ldpp").invokeExact(n, x, out, err), err);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        });
    }

    /**
     * Value and first derivative of the Chebyshev U polynomial of order {@code n}.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    public static Derivative chebyshevUWithDerivative(long n, double x) {
        return Native.run(arena -> {
            MemorySegment value = arena.allocate(8L * Math.max(1, 1), 8);
            MemorySegment derivative = arena.allocate(8L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("chebyshev_u_with_derivative", "i", "ldppp").invokeExact(n, x, value, derivative, err), err);
            return new Derivative(value.get(ValueLayout.JAVA_DOUBLE, 0), derivative.get(ValueLayout.JAVA_DOUBLE, 0));
        });
    }

    /**
     * Values of the Chebyshev U polynomials of orders 0 to {@code len - 1}.
     *
     * @param x the point
     * @param len the number of orders, 1 or more
     * @return an array of {@code len} values
     * @throws OrthopolyException when the library rejects the input
     */
    public static double[] chebyshevUAll(double x, int len) {
        return Native.run(arena -> {
            long n = Native.size(len, "len");
            MemorySegment out = arena.allocate(8L * Math.max(n, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("chebyshev_u_all", "i", "dplp").invokeExact(x, out, n, err), err);
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        });
    }

    /**
     * Value of the Hermite H polynomial of order {@code n}.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    public static double hermiteH(long n, double x) {
        return Native.run(arena -> {
            MemorySegment out = arena.allocate(8L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("hermite_h", "i", "ldpp").invokeExact(n, x, out, err), err);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        });
    }

    /**
     * Value and first derivative of the Hermite H polynomial of order {@code n}.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    public static Derivative hermiteHWithDerivative(long n, double x) {
        return Native.run(arena -> {
            MemorySegment value = arena.allocate(8L * Math.max(1, 1), 8);
            MemorySegment derivative = arena.allocate(8L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("hermite_h_with_derivative", "i", "ldppp").invokeExact(n, x, value, derivative, err), err);
            return new Derivative(value.get(ValueLayout.JAVA_DOUBLE, 0), derivative.get(ValueLayout.JAVA_DOUBLE, 0));
        });
    }

    /**
     * Values of the Hermite H polynomials of orders 0 to {@code len - 1}.
     *
     * @param x the point
     * @param len the number of orders, 1 or more
     * @return an array of {@code len} values
     * @throws OrthopolyException when the library rejects the input
     */
    public static double[] hermiteHAll(double x, int len) {
        return Native.run(arena -> {
            long n = Native.size(len, "len");
            MemorySegment out = arena.allocate(8L * Math.max(n, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("hermite_h_all", "i", "dplp").invokeExact(x, out, n, err), err);
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        });
    }

    /**
     * Value of the Hermite He polynomial of order {@code n}.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    public static double hermiteHe(long n, double x) {
        return Native.run(arena -> {
            MemorySegment out = arena.allocate(8L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("hermite_he", "i", "ldpp").invokeExact(n, x, out, err), err);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        });
    }

    /**
     * Value and first derivative of the Hermite He polynomial of order {@code n}.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    public static Derivative hermiteHeWithDerivative(long n, double x) {
        return Native.run(arena -> {
            MemorySegment value = arena.allocate(8L * Math.max(1, 1), 8);
            MemorySegment derivative = arena.allocate(8L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("hermite_he_with_derivative", "i", "ldppp").invokeExact(n, x, value, derivative, err), err);
            return new Derivative(value.get(ValueLayout.JAVA_DOUBLE, 0), derivative.get(ValueLayout.JAVA_DOUBLE, 0));
        });
    }

    /**
     * Values of the Hermite He polynomials of orders 0 to {@code len - 1}.
     *
     * @param x the point
     * @param len the number of orders, 1 or more
     * @return an array of {@code len} values
     * @throws OrthopolyException when the library rejects the input
     */
    public static double[] hermiteHeAll(double x, int len) {
        return Native.run(arena -> {
            long n = Native.size(len, "len");
            MemorySegment out = arena.allocate(8L * Math.max(n, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("hermite_he_all", "i", "dplp").invokeExact(x, out, n, err), err);
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        });
    }

    /**
     * Value of the Laguerre L polynomial of order {@code n}.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    public static double laguerreL(long n, double x) {
        return Native.run(arena -> {
            MemorySegment out = arena.allocate(8L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("laguerre_l", "i", "ldpp").invokeExact(n, x, out, err), err);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        });
    }

    /**
     * Value and first derivative of the Laguerre L polynomial of order {@code n}.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    public static Derivative laguerreLWithDerivative(long n, double x) {
        return Native.run(arena -> {
            MemorySegment value = arena.allocate(8L * Math.max(1, 1), 8);
            MemorySegment derivative = arena.allocate(8L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("laguerre_l_with_derivative", "i", "ldppp").invokeExact(n, x, value, derivative, err), err);
            return new Derivative(value.get(ValueLayout.JAVA_DOUBLE, 0), derivative.get(ValueLayout.JAVA_DOUBLE, 0));
        });
    }

    /**
     * Values of the Laguerre L polynomials of orders 0 to {@code len - 1}.
     *
     * @param x the point
     * @param len the number of orders, 1 or more
     * @return an array of {@code len} values
     * @throws OrthopolyException when the library rejects the input
     */
    public static double[] laguerreLAll(double x, int len) {
        return Native.run(arena -> {
            long n = Native.size(len, "len");
            MemorySegment out = arena.allocate(8L * Math.max(n, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("laguerre_l_all", "i", "dplp").invokeExact(x, out, n, err), err);
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        });
    }

    /**
     * Value of the generalized Laguerre L polynomial of order {@code n}.
     *
     * @param n the order, 0 or more
     * @param alpha the parameter alpha
     * @param x the point
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    public static double genLaguerreL(long n, double alpha, double x) {
        return Native.run(arena -> {
            MemorySegment out = arena.allocate(8L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("gen_laguerre_l", "i", "lddpp").invokeExact(n, alpha, x, out, err), err);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        });
    }

    /**
     * Value and first derivative of the generalized Laguerre L polynomial of order {@code n}.
     *
     * @param n the order, 0 or more
     * @param alpha the parameter alpha
     * @param x the point
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    public static Derivative genLaguerreLWithDerivative(long n, double alpha, double x) {
        return Native.run(arena -> {
            MemorySegment value = arena.allocate(8L * Math.max(1, 1), 8);
            MemorySegment derivative = arena.allocate(8L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("gen_laguerre_l_with_derivative", "i", "lddppp").invokeExact(n, alpha, x, value, derivative, err), err);
            return new Derivative(value.get(ValueLayout.JAVA_DOUBLE, 0), derivative.get(ValueLayout.JAVA_DOUBLE, 0));
        });
    }

    /**
     * Values of the generalized Laguerre L polynomials of orders 0 to {@code len - 1}.
     *
     * @param alpha the parameter alpha
     * @param x the point
     * @param len the number of orders, 1 or more
     * @return an array of {@code len} values
     * @throws OrthopolyException when the library rejects the input
     */
    public static double[] genLaguerreLAll(double alpha, double x, int len) {
        return Native.run(arena -> {
            long n = Native.size(len, "len");
            MemorySegment out = arena.allocate(8L * Math.max(n, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("gen_laguerre_l_all", "i", "ddplp").invokeExact(alpha, x, out, n, err), err);
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        });
    }

    /**
     * Value of the Gegenbauer C polynomial of order {@code n}.
     *
     * @param n the order, 0 or more
     * @param lambda the parameter lambda
     * @param x the point
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    public static double gegenbauerC(long n, double lambda, double x) {
        return Native.run(arena -> {
            MemorySegment out = arena.allocate(8L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("gegenbauer_c", "i", "lddpp").invokeExact(n, lambda, x, out, err), err);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        });
    }

    /**
     * Value and first derivative of the Gegenbauer C polynomial of order {@code n}.
     *
     * @param n the order, 0 or more
     * @param lambda the parameter lambda
     * @param x the point
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    public static Derivative gegenbauerCWithDerivative(long n, double lambda, double x) {
        return Native.run(arena -> {
            MemorySegment value = arena.allocate(8L * Math.max(1, 1), 8);
            MemorySegment derivative = arena.allocate(8L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("gegenbauer_c_with_derivative", "i", "lddppp").invokeExact(n, lambda, x, value, derivative, err), err);
            return new Derivative(value.get(ValueLayout.JAVA_DOUBLE, 0), derivative.get(ValueLayout.JAVA_DOUBLE, 0));
        });
    }

    /**
     * Values of the Gegenbauer C polynomials of orders 0 to {@code len - 1}.
     *
     * @param lambda the parameter lambda
     * @param x the point
     * @param len the number of orders, 1 or more
     * @return an array of {@code len} values
     * @throws OrthopolyException when the library rejects the input
     */
    public static double[] gegenbauerCAll(double lambda, double x, int len) {
        return Native.run(arena -> {
            long n = Native.size(len, "len");
            MemorySegment out = arena.allocate(8L * Math.max(n, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("gegenbauer_c_all", "i", "ddplp").invokeExact(lambda, x, out, n, err), err);
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        });
    }

    /**
     * Value of the Jacobi P polynomial of order {@code n}.
     *
     * @param n the order, 0 or more
     * @param alpha the parameter alpha
     * @param beta the parameter beta
     * @param x the point
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    public static double jacobiP(long n, double alpha, double beta, double x) {
        return Native.run(arena -> {
            MemorySegment out = arena.allocate(8L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("jacobi_p", "i", "ldddpp").invokeExact(n, alpha, beta, x, out, err), err);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        });
    }

    /**
     * Value and first derivative of the Jacobi P polynomial of order {@code n}.
     *
     * @param n the order, 0 or more
     * @param alpha the parameter alpha
     * @param beta the parameter beta
     * @param x the point
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    public static Derivative jacobiPWithDerivative(long n, double alpha, double beta, double x) {
        return Native.run(arena -> {
            MemorySegment value = arena.allocate(8L * Math.max(1, 1), 8);
            MemorySegment derivative = arena.allocate(8L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("jacobi_p_with_derivative", "i", "ldddppp").invokeExact(n, alpha, beta, x, value, derivative, err), err);
            return new Derivative(value.get(ValueLayout.JAVA_DOUBLE, 0), derivative.get(ValueLayout.JAVA_DOUBLE, 0));
        });
    }

    /**
     * Values of the Jacobi P polynomials of orders 0 to {@code len - 1}.
     *
     * @param alpha the parameter alpha
     * @param beta the parameter beta
     * @param x the point
     * @param len the number of orders, 1 or more
     * @return an array of {@code len} values
     * @throws OrthopolyException when the library rejects the input
     */
    public static double[] jacobiPAll(double alpha, double beta, double x, int len) {
        return Native.run(arena -> {
            long n = Native.size(len, "len");
            MemorySegment out = arena.allocate(8L * Math.max(n, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("jacobi_p_all", "i", "dddplp").invokeExact(alpha, beta, x, out, n, err), err);
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        });
    }

    /**
     * Checks the parameters of a family.
     *
     * @param family the family
     * @param a the first parameter of the family, ignored by some families
     * @param b the second parameter of the family, ignored by some families
     * @throws OrthopolyException when the library rejects the input
     */
    public static void familyCheck(Family family, double a, double b) {
        Native.run(arena -> {
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("family_check", "i", "iddp").invokeExact(family.code(), a, b, err), err);
            return null;
        });
    }

    /**
     * Gives the end points of the support interval, without a check of the parameters.
     *
     * @param family the family
     * @param a the first parameter of the family, ignored by some families
     * @param b the second parameter of the family, ignored by some families
     * @return the end points
     * @throws OrthopolyException when the library rejects the input
     */
    public static Support familySupport(Family family, double a, double b) {
        return Native.run(arena -> {
            MemorySegment lo = arena.allocate(8L * Math.max(1, 1), 8);
            MemorySegment hi = arena.allocate(8L * Math.max(1, 1), 8);
            Native.check((int) Native.fn("family_support", "i", "iddpp").invokeExact(family.code(), a, b, lo, hi), null);
            return new Support(lo.get(ValueLayout.JAVA_DOUBLE, 0), hi.get(ValueLayout.JAVA_DOUBLE, 0));
        });
    }

    /**
     * Tells whether the weight of a family is symmetric.
     *
     * @param family the family
     * @param a the first parameter of the family, ignored by some families
     * @param b the second parameter of the family, ignored by some families
     * @return true when the weight is symmetric
     * @throws OrthopolyException when the library rejects the input
     */
    public static boolean familyIsSymmetric(Family family, double a, double b) {
        return Native.run(arena -> {
            MemorySegment out = arena.allocate(4, 4);
            Native.check((int) Native.fn("family_is_symmetric", "i", "iddp").invokeExact(family.code(), a, b, out), null);
            return out.get(ValueLayout.JAVA_INT, 0) != 0;
        });
    }

    /**
     * Gives the monic recurrence pair at index {@code k}.
     *
     * @param family the family
     * @param a the first parameter of the family, ignored by some families
     * @param b the second parameter of the family, ignored by some families
     * @param k the index, 0 or more
     * @return the pair alpha and beta
     * @throws OrthopolyException when the library rejects the input
     */
    public static RecurrencePair recurrenceCoefficients(Family family, double a, double b, long k) {
        return Native.run(arena -> {
            MemorySegment alpha = arena.allocate(8L * Math.max(1, 1), 8);
            MemorySegment beta = arena.allocate(8L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("recurrence_coefficients", "i", "iddlppp").invokeExact(family.code(), a, b, k, alpha, beta, err), err);
            return new RecurrencePair(alpha.get(ValueLayout.JAVA_DOUBLE, 0), beta.get(ValueLayout.JAVA_DOUBLE, 0));
        });
    }

    /**
     * Gives the monic recurrence pairs of indices 0 to {@code len - 1}.
     *
     * @param family the family
     * @param a the first parameter of the family, ignored by some families
     * @param b the second parameter of the family, ignored by some families
     * @param len the number of pairs, 1 or more
     * @return the arrays alpha and beta
     * @throws OrthopolyException when the library rejects the input
     */
    public static MonicPairs recurrenceTable(Family family, double a, double b, int len) {
        return Native.run(arena -> {
            long n = Native.size(len, "len");
            MemorySegment alpha = arena.allocate(8L * Math.max(n, 1), 8);
            MemorySegment beta = arena.allocate(8L * Math.max(n, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("recurrence_table", "i", "iddpplp").invokeExact(family.code(), a, b, alpha, beta, n, err), err);
            return new MonicPairs(alpha.toArray(ValueLayout.JAVA_DOUBLE), beta.toArray(ValueLayout.JAVA_DOUBLE));
        });
    }

    /**
     * Sums a series of Chebyshev T polynomials.
     *
     * @param coeffs the coefficients, lowest order first
     * @param x the point
     * @return the sum
     * @throws OrthopolyException when the library rejects the input
     */
    public static double chebyshevSeries(double[] coeffs, double x) {
        return Native.run(arena -> {
            MemorySegment c = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, coeffs);
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("chebyshev_series", "i", "pldpp").invokeExact(c, (long) coeffs.length, x, out, err), err);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        });
    }

    /**
     * Sums a series of Legendre P polynomials.
     *
     * @param coeffs the coefficients, lowest order first
     * @param x the point
     * @return the sum
     * @throws OrthopolyException when the library rejects the input
     */
    public static double legendreSeries(double[] coeffs, double x) {
        return Native.run(arena -> {
            MemorySegment c = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, coeffs);
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("legendre_series", "i", "pldpp").invokeExact(c, (long) coeffs.length, x, out, err), err);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        });
    }

    /**
     * Gives the Gauss-Legendre rule with {@code n} nodes.
     *
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    public static Rule gaussLegendre(int n) {
        return Native.run(arena -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = arena.allocate(8L * Math.max(len, 1), 8);
            MemorySegment weights = arena.allocate(8L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("gauss_legendre", "i", "pplp").invokeExact(nodes, weights, len, err), err);
            return new Rule(nodes.toArray(ValueLayout.JAVA_DOUBLE), weights.toArray(ValueLayout.JAVA_DOUBLE));
        });
    }

    /**
     * Gives the Gauss-Chebyshev T rule with {@code n} nodes.
     *
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    public static Rule gaussChebyshevT(int n) {
        return Native.run(arena -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = arena.allocate(8L * Math.max(len, 1), 8);
            MemorySegment weights = arena.allocate(8L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("gauss_chebyshev_t", "i", "pplp").invokeExact(nodes, weights, len, err), err);
            return new Rule(nodes.toArray(ValueLayout.JAVA_DOUBLE), weights.toArray(ValueLayout.JAVA_DOUBLE));
        });
    }

    /**
     * Gives the Gauss-Chebyshev U rule with {@code n} nodes.
     *
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    public static Rule gaussChebyshevU(int n) {
        return Native.run(arena -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = arena.allocate(8L * Math.max(len, 1), 8);
            MemorySegment weights = arena.allocate(8L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("gauss_chebyshev_u", "i", "pplp").invokeExact(nodes, weights, len, err), err);
            return new Rule(nodes.toArray(ValueLayout.JAVA_DOUBLE), weights.toArray(ValueLayout.JAVA_DOUBLE));
        });
    }

    /**
     * Gives the Gauss-Lobatto-Legendre rule with {@code n} nodes.
     *
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    public static Rule gaussLobattoLegendre(int n) {
        return Native.run(arena -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = arena.allocate(8L * Math.max(len, 1), 8);
            MemorySegment weights = arena.allocate(8L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("gauss_lobatto_legendre", "i", "pplp").invokeExact(nodes, weights, len, err), err);
            return new Rule(nodes.toArray(ValueLayout.JAVA_DOUBLE), weights.toArray(ValueLayout.JAVA_DOUBLE));
        });
    }

    /**
     * Gives the left Gauss-Radau-Legendre rule with {@code n} nodes.
     *
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    public static Rule gaussRadauLegendre(int n) {
        return Native.run(arena -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = arena.allocate(8L * Math.max(len, 1), 8);
            MemorySegment weights = arena.allocate(8L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("gauss_radau_legendre", "i", "pplp").invokeExact(nodes, weights, len, err), err);
            return new Rule(nodes.toArray(ValueLayout.JAVA_DOUBLE), weights.toArray(ValueLayout.JAVA_DOUBLE));
        });
    }

    /**
     * Gives the Gauss-Hermite rule with {@code n} nodes.
     *
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    public static Rule gaussHermite(int n) {
        return Native.run(arena -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = arena.allocate(8L * Math.max(len, 1), 8);
            MemorySegment weights = arena.allocate(8L * Math.max(len, 1), 8);
            MemorySegment work = arena.allocate(8L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("gauss_hermite", "i", "ppplp").invokeExact(nodes, weights, work, len, err), err);
            return new Rule(nodes.toArray(ValueLayout.JAVA_DOUBLE), weights.toArray(ValueLayout.JAVA_DOUBLE));
        });
    }

    /**
     * Gives the Gauss-Hermite-E rule with {@code n} nodes.
     *
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    public static Rule gaussHermiteE(int n) {
        return Native.run(arena -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = arena.allocate(8L * Math.max(len, 1), 8);
            MemorySegment weights = arena.allocate(8L * Math.max(len, 1), 8);
            MemorySegment work = arena.allocate(8L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("gauss_hermite_e", "i", "ppplp").invokeExact(nodes, weights, work, len, err), err);
            return new Rule(nodes.toArray(ValueLayout.JAVA_DOUBLE), weights.toArray(ValueLayout.JAVA_DOUBLE));
        });
    }

    /**
     * Gives the Gauss-Laguerre rule with {@code n} nodes.
     *
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    public static Rule gaussLaguerre(int n) {
        return Native.run(arena -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = arena.allocate(8L * Math.max(len, 1), 8);
            MemorySegment weights = arena.allocate(8L * Math.max(len, 1), 8);
            MemorySegment work = arena.allocate(8L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("gauss_laguerre", "i", "ppplp").invokeExact(nodes, weights, work, len, err), err);
            return new Rule(nodes.toArray(ValueLayout.JAVA_DOUBLE), weights.toArray(ValueLayout.JAVA_DOUBLE));
        });
    }

    /**
     * Gives the generalized Gauss-Laguerre rule with {@code n} nodes.
     *
     * @param alpha the parameter alpha
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    public static Rule gaussGenLaguerre(double alpha, int n) {
        return Native.run(arena -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = arena.allocate(8L * Math.max(len, 1), 8);
            MemorySegment weights = arena.allocate(8L * Math.max(len, 1), 8);
            MemorySegment work = arena.allocate(8L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("gauss_gen_laguerre", "i", "dppplp").invokeExact(alpha, nodes, weights, work, len, err), err);
            return new Rule(nodes.toArray(ValueLayout.JAVA_DOUBLE), weights.toArray(ValueLayout.JAVA_DOUBLE));
        });
    }

    /**
     * Gives the Gauss-Gegenbauer rule with {@code n} nodes.
     *
     * @param lambda the parameter lambda
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    public static Rule gaussGegenbauer(double lambda, int n) {
        return Native.run(arena -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = arena.allocate(8L * Math.max(len, 1), 8);
            MemorySegment weights = arena.allocate(8L * Math.max(len, 1), 8);
            MemorySegment work = arena.allocate(8L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("gauss_gegenbauer", "i", "dppplp").invokeExact(lambda, nodes, weights, work, len, err), err);
            return new Rule(nodes.toArray(ValueLayout.JAVA_DOUBLE), weights.toArray(ValueLayout.JAVA_DOUBLE));
        });
    }

    /**
     * Gives the Gauss-Jacobi rule with {@code n} nodes.
     *
     * @param alpha the parameter alpha
     * @param beta the parameter beta
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    public static Rule gaussJacobi(double alpha, double beta, int n) {
        return Native.run(arena -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = arena.allocate(8L * Math.max(len, 1), 8);
            MemorySegment weights = arena.allocate(8L * Math.max(len, 1), 8);
            MemorySegment work = arena.allocate(8L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("gauss_jacobi", "i", "ddppplp").invokeExact(alpha, beta, nodes, weights, work, len, err), err);
            return new Rule(nodes.toArray(ValueLayout.JAVA_DOUBLE), weights.toArray(ValueLayout.JAVA_DOUBLE));
        });
    }

    /**
     * Gives a Gauss rule from monic recurrence coefficients.
     *
     * @param alpha the coefficients alpha
     * @param beta the coefficients beta, as many as alpha
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    public static Rule gaussFromRecurrence(double[] alpha, double[] beta) {
        return Native.run(arena -> {
            Native.same(alpha.length, beta.length, "beta");
            long len = alpha.length;
            MemorySegment al = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, alpha);
            MemorySegment be = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, beta);
            MemorySegment nodes = arena.allocate(8L * Math.max(len, 1), 8);
            MemorySegment weights = arena.allocate(8L * Math.max(len, 1), 8);
            MemorySegment work = arena.allocate(8L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("gauss_from_recurrence", "i", "ppppplp").invokeExact(al, be, nodes, weights, work, len, err), err);
            return new Rule(nodes.toArray(ValueLayout.JAVA_DOUBLE), weights.toArray(ValueLayout.JAVA_DOUBLE));
        });
    }

    /**
     * Gives {@code m} monic recurrence pairs from a discrete measure with the Stieltjes method.
     *
     * @param nodes the nodes of the measure
     * @param weights the weights of the measure, as many as nodes
     * @param m the number of pairs, from 1 to the number of nodes
     * @return the arrays alpha and beta
     * @throws OrthopolyException when the library rejects the input
     */
    public static MonicPairs stieltjes(double[] nodes, double[] weights, int m) {
        return Native.run(arena -> {
            Native.same(nodes.length, weights.length, "weights");
            long n = nodes.length;
            long mm = Native.size(m, "m");
            MemorySegment no = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, nodes);
            MemorySegment we = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, weights);
            MemorySegment alpha = arena.allocate(8L * Math.max(mm, 1), 8);
            MemorySegment beta = arena.allocate(8L * Math.max(mm, 1), 8);
            MemorySegment work = arena.allocate(8L * Math.max(2 * n, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("stieltjes", "i", "pplpplpp").invokeExact(no, we, n, alpha, beta, mm, work, err), err);
            return new MonicPairs(alpha.toArray(ValueLayout.JAVA_DOUBLE), beta.toArray(ValueLayout.JAVA_DOUBLE));
        });
    }

    /**
     * Gives {@code m} monic recurrence pairs from a discrete measure with the Lanczos method.
     *
     * @param nodes the nodes of the measure
     * @param weights the weights of the measure, as many as nodes
     * @param m the number of pairs, from 1 to the number of nodes
     * @return the arrays alpha and beta
     * @throws OrthopolyException when the library rejects the input
     */
    public static MonicPairs lanczos(double[] nodes, double[] weights, int m) {
        return Native.run(arena -> {
            Native.same(nodes.length, weights.length, "weights");
            long n = nodes.length;
            long mm = Native.size(m, "m");
            MemorySegment no = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, nodes);
            MemorySegment we = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, weights);
            MemorySegment alpha = arena.allocate(8L * Math.max(mm, 1), 8);
            MemorySegment beta = arena.allocate(8L * Math.max(mm, 1), 8);
            MemorySegment work = arena.allocate(8L * Math.max(2 * n, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("lanczos", "i", "pplpplpp").invokeExact(no, we, n, alpha, beta, mm, work, err), err);
            return new MonicPairs(alpha.toArray(ValueLayout.JAVA_DOUBLE), beta.toArray(ValueLayout.JAVA_DOUBLE));
        });
    }

    /**
     * Value of the Legendre P polynomial of order {@code n}.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    public static float legendreP(long n, float x) {
        return Native.run(arena -> {
            MemorySegment out = arena.allocate(4L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("legendre_p_f32", "i", "lfpp").invokeExact(n, x, out, err), err);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        });
    }

    /**
     * Value and first derivative of the Legendre P polynomial of order {@code n}.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    public static DerivativeF32 legendrePWithDerivative(long n, float x) {
        return Native.run(arena -> {
            MemorySegment value = arena.allocate(4L * Math.max(1, 1), 8);
            MemorySegment derivative = arena.allocate(4L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("legendre_p_with_derivative_f32", "i", "lfppp").invokeExact(n, x, value, derivative, err), err);
            return new DerivativeF32(value.get(ValueLayout.JAVA_FLOAT, 0), derivative.get(ValueLayout.JAVA_FLOAT, 0));
        });
    }

    /**
     * Values of the Legendre P polynomials of orders 0 to {@code len - 1}.
     *
     * @param x the point
     * @param len the number of orders, 1 or more
     * @return an array of {@code len} values
     * @throws OrthopolyException when the library rejects the input
     */
    public static float[] legendrePAll(float x, int len) {
        return Native.run(arena -> {
            long n = Native.size(len, "len");
            MemorySegment out = arena.allocate(4L * Math.max(n, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("legendre_p_all_f32", "i", "fplp").invokeExact(x, out, n, err), err);
            return out.toArray(ValueLayout.JAVA_FLOAT);
        });
    }

    /**
     * Value of the Chebyshev T polynomial of order {@code n}.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    public static float chebyshevT(long n, float x) {
        return Native.run(arena -> {
            MemorySegment out = arena.allocate(4L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("chebyshev_t_f32", "i", "lfpp").invokeExact(n, x, out, err), err);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        });
    }

    /**
     * Value and first derivative of the Chebyshev T polynomial of order {@code n}.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    public static DerivativeF32 chebyshevTWithDerivative(long n, float x) {
        return Native.run(arena -> {
            MemorySegment value = arena.allocate(4L * Math.max(1, 1), 8);
            MemorySegment derivative = arena.allocate(4L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("chebyshev_t_with_derivative_f32", "i", "lfppp").invokeExact(n, x, value, derivative, err), err);
            return new DerivativeF32(value.get(ValueLayout.JAVA_FLOAT, 0), derivative.get(ValueLayout.JAVA_FLOAT, 0));
        });
    }

    /**
     * Values of the Chebyshev T polynomials of orders 0 to {@code len - 1}.
     *
     * @param x the point
     * @param len the number of orders, 1 or more
     * @return an array of {@code len} values
     * @throws OrthopolyException when the library rejects the input
     */
    public static float[] chebyshevTAll(float x, int len) {
        return Native.run(arena -> {
            long n = Native.size(len, "len");
            MemorySegment out = arena.allocate(4L * Math.max(n, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("chebyshev_t_all_f32", "i", "fplp").invokeExact(x, out, n, err), err);
            return out.toArray(ValueLayout.JAVA_FLOAT);
        });
    }

    /**
     * Value of the Chebyshev U polynomial of order {@code n}.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    public static float chebyshevU(long n, float x) {
        return Native.run(arena -> {
            MemorySegment out = arena.allocate(4L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("chebyshev_u_f32", "i", "lfpp").invokeExact(n, x, out, err), err);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        });
    }

    /**
     * Value and first derivative of the Chebyshev U polynomial of order {@code n}.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    public static DerivativeF32 chebyshevUWithDerivative(long n, float x) {
        return Native.run(arena -> {
            MemorySegment value = arena.allocate(4L * Math.max(1, 1), 8);
            MemorySegment derivative = arena.allocate(4L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("chebyshev_u_with_derivative_f32", "i", "lfppp").invokeExact(n, x, value, derivative, err), err);
            return new DerivativeF32(value.get(ValueLayout.JAVA_FLOAT, 0), derivative.get(ValueLayout.JAVA_FLOAT, 0));
        });
    }

    /**
     * Values of the Chebyshev U polynomials of orders 0 to {@code len - 1}.
     *
     * @param x the point
     * @param len the number of orders, 1 or more
     * @return an array of {@code len} values
     * @throws OrthopolyException when the library rejects the input
     */
    public static float[] chebyshevUAll(float x, int len) {
        return Native.run(arena -> {
            long n = Native.size(len, "len");
            MemorySegment out = arena.allocate(4L * Math.max(n, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("chebyshev_u_all_f32", "i", "fplp").invokeExact(x, out, n, err), err);
            return out.toArray(ValueLayout.JAVA_FLOAT);
        });
    }

    /**
     * Value of the Hermite H polynomial of order {@code n}.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    public static float hermiteH(long n, float x) {
        return Native.run(arena -> {
            MemorySegment out = arena.allocate(4L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("hermite_h_f32", "i", "lfpp").invokeExact(n, x, out, err), err);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        });
    }

    /**
     * Value and first derivative of the Hermite H polynomial of order {@code n}.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    public static DerivativeF32 hermiteHWithDerivative(long n, float x) {
        return Native.run(arena -> {
            MemorySegment value = arena.allocate(4L * Math.max(1, 1), 8);
            MemorySegment derivative = arena.allocate(4L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("hermite_h_with_derivative_f32", "i", "lfppp").invokeExact(n, x, value, derivative, err), err);
            return new DerivativeF32(value.get(ValueLayout.JAVA_FLOAT, 0), derivative.get(ValueLayout.JAVA_FLOAT, 0));
        });
    }

    /**
     * Values of the Hermite H polynomials of orders 0 to {@code len - 1}.
     *
     * @param x the point
     * @param len the number of orders, 1 or more
     * @return an array of {@code len} values
     * @throws OrthopolyException when the library rejects the input
     */
    public static float[] hermiteHAll(float x, int len) {
        return Native.run(arena -> {
            long n = Native.size(len, "len");
            MemorySegment out = arena.allocate(4L * Math.max(n, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("hermite_h_all_f32", "i", "fplp").invokeExact(x, out, n, err), err);
            return out.toArray(ValueLayout.JAVA_FLOAT);
        });
    }

    /**
     * Value of the Hermite He polynomial of order {@code n}.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    public static float hermiteHe(long n, float x) {
        return Native.run(arena -> {
            MemorySegment out = arena.allocate(4L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("hermite_he_f32", "i", "lfpp").invokeExact(n, x, out, err), err);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        });
    }

    /**
     * Value and first derivative of the Hermite He polynomial of order {@code n}.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    public static DerivativeF32 hermiteHeWithDerivative(long n, float x) {
        return Native.run(arena -> {
            MemorySegment value = arena.allocate(4L * Math.max(1, 1), 8);
            MemorySegment derivative = arena.allocate(4L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("hermite_he_with_derivative_f32", "i", "lfppp").invokeExact(n, x, value, derivative, err), err);
            return new DerivativeF32(value.get(ValueLayout.JAVA_FLOAT, 0), derivative.get(ValueLayout.JAVA_FLOAT, 0));
        });
    }

    /**
     * Values of the Hermite He polynomials of orders 0 to {@code len - 1}.
     *
     * @param x the point
     * @param len the number of orders, 1 or more
     * @return an array of {@code len} values
     * @throws OrthopolyException when the library rejects the input
     */
    public static float[] hermiteHeAll(float x, int len) {
        return Native.run(arena -> {
            long n = Native.size(len, "len");
            MemorySegment out = arena.allocate(4L * Math.max(n, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("hermite_he_all_f32", "i", "fplp").invokeExact(x, out, n, err), err);
            return out.toArray(ValueLayout.JAVA_FLOAT);
        });
    }

    /**
     * Value of the Laguerre L polynomial of order {@code n}.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    public static float laguerreL(long n, float x) {
        return Native.run(arena -> {
            MemorySegment out = arena.allocate(4L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("laguerre_l_f32", "i", "lfpp").invokeExact(n, x, out, err), err);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        });
    }

    /**
     * Value and first derivative of the Laguerre L polynomial of order {@code n}.
     *
     * @param n the order, 0 or more
     * @param x the point
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    public static DerivativeF32 laguerreLWithDerivative(long n, float x) {
        return Native.run(arena -> {
            MemorySegment value = arena.allocate(4L * Math.max(1, 1), 8);
            MemorySegment derivative = arena.allocate(4L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("laguerre_l_with_derivative_f32", "i", "lfppp").invokeExact(n, x, value, derivative, err), err);
            return new DerivativeF32(value.get(ValueLayout.JAVA_FLOAT, 0), derivative.get(ValueLayout.JAVA_FLOAT, 0));
        });
    }

    /**
     * Values of the Laguerre L polynomials of orders 0 to {@code len - 1}.
     *
     * @param x the point
     * @param len the number of orders, 1 or more
     * @return an array of {@code len} values
     * @throws OrthopolyException when the library rejects the input
     */
    public static float[] laguerreLAll(float x, int len) {
        return Native.run(arena -> {
            long n = Native.size(len, "len");
            MemorySegment out = arena.allocate(4L * Math.max(n, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("laguerre_l_all_f32", "i", "fplp").invokeExact(x, out, n, err), err);
            return out.toArray(ValueLayout.JAVA_FLOAT);
        });
    }

    /**
     * Value of the generalized Laguerre L polynomial of order {@code n}.
     *
     * @param n the order, 0 or more
     * @param alpha the parameter alpha
     * @param x the point
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    public static float genLaguerreL(long n, float alpha, float x) {
        return Native.run(arena -> {
            MemorySegment out = arena.allocate(4L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("gen_laguerre_l_f32", "i", "lffpp").invokeExact(n, alpha, x, out, err), err);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        });
    }

    /**
     * Value and first derivative of the generalized Laguerre L polynomial of order {@code n}.
     *
     * @param n the order, 0 or more
     * @param alpha the parameter alpha
     * @param x the point
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    public static DerivativeF32 genLaguerreLWithDerivative(long n, float alpha, float x) {
        return Native.run(arena -> {
            MemorySegment value = arena.allocate(4L * Math.max(1, 1), 8);
            MemorySegment derivative = arena.allocate(4L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("gen_laguerre_l_with_derivative_f32", "i", "lffppp").invokeExact(n, alpha, x, value, derivative, err), err);
            return new DerivativeF32(value.get(ValueLayout.JAVA_FLOAT, 0), derivative.get(ValueLayout.JAVA_FLOAT, 0));
        });
    }

    /**
     * Values of the generalized Laguerre L polynomials of orders 0 to {@code len - 1}.
     *
     * @param alpha the parameter alpha
     * @param x the point
     * @param len the number of orders, 1 or more
     * @return an array of {@code len} values
     * @throws OrthopolyException when the library rejects the input
     */
    public static float[] genLaguerreLAll(float alpha, float x, int len) {
        return Native.run(arena -> {
            long n = Native.size(len, "len");
            MemorySegment out = arena.allocate(4L * Math.max(n, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("gen_laguerre_l_all_f32", "i", "ffplp").invokeExact(alpha, x, out, n, err), err);
            return out.toArray(ValueLayout.JAVA_FLOAT);
        });
    }

    /**
     * Value of the Gegenbauer C polynomial of order {@code n}.
     *
     * @param n the order, 0 or more
     * @param lambda the parameter lambda
     * @param x the point
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    public static float gegenbauerC(long n, float lambda, float x) {
        return Native.run(arena -> {
            MemorySegment out = arena.allocate(4L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("gegenbauer_c_f32", "i", "lffpp").invokeExact(n, lambda, x, out, err), err);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        });
    }

    /**
     * Value and first derivative of the Gegenbauer C polynomial of order {@code n}.
     *
     * @param n the order, 0 or more
     * @param lambda the parameter lambda
     * @param x the point
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    public static DerivativeF32 gegenbauerCWithDerivative(long n, float lambda, float x) {
        return Native.run(arena -> {
            MemorySegment value = arena.allocate(4L * Math.max(1, 1), 8);
            MemorySegment derivative = arena.allocate(4L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("gegenbauer_c_with_derivative_f32", "i", "lffppp").invokeExact(n, lambda, x, value, derivative, err), err);
            return new DerivativeF32(value.get(ValueLayout.JAVA_FLOAT, 0), derivative.get(ValueLayout.JAVA_FLOAT, 0));
        });
    }

    /**
     * Values of the Gegenbauer C polynomials of orders 0 to {@code len - 1}.
     *
     * @param lambda the parameter lambda
     * @param x the point
     * @param len the number of orders, 1 or more
     * @return an array of {@code len} values
     * @throws OrthopolyException when the library rejects the input
     */
    public static float[] gegenbauerCAll(float lambda, float x, int len) {
        return Native.run(arena -> {
            long n = Native.size(len, "len");
            MemorySegment out = arena.allocate(4L * Math.max(n, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("gegenbauer_c_all_f32", "i", "ffplp").invokeExact(lambda, x, out, n, err), err);
            return out.toArray(ValueLayout.JAVA_FLOAT);
        });
    }

    /**
     * Value of the Jacobi P polynomial of order {@code n}.
     *
     * @param n the order, 0 or more
     * @param alpha the parameter alpha
     * @param beta the parameter beta
     * @param x the point
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    public static float jacobiP(long n, float alpha, float beta, float x) {
        return Native.run(arena -> {
            MemorySegment out = arena.allocate(4L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("jacobi_p_f32", "i", "lfffpp").invokeExact(n, alpha, beta, x, out, err), err);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        });
    }

    /**
     * Value and first derivative of the Jacobi P polynomial of order {@code n}.
     *
     * @param n the order, 0 or more
     * @param alpha the parameter alpha
     * @param beta the parameter beta
     * @param x the point
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    public static DerivativeF32 jacobiPWithDerivative(long n, float alpha, float beta, float x) {
        return Native.run(arena -> {
            MemorySegment value = arena.allocate(4L * Math.max(1, 1), 8);
            MemorySegment derivative = arena.allocate(4L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("jacobi_p_with_derivative_f32", "i", "lfffppp").invokeExact(n, alpha, beta, x, value, derivative, err), err);
            return new DerivativeF32(value.get(ValueLayout.JAVA_FLOAT, 0), derivative.get(ValueLayout.JAVA_FLOAT, 0));
        });
    }

    /**
     * Values of the Jacobi P polynomials of orders 0 to {@code len - 1}.
     *
     * @param alpha the parameter alpha
     * @param beta the parameter beta
     * @param x the point
     * @param len the number of orders, 1 or more
     * @return an array of {@code len} values
     * @throws OrthopolyException when the library rejects the input
     */
    public static float[] jacobiPAll(float alpha, float beta, float x, int len) {
        return Native.run(arena -> {
            long n = Native.size(len, "len");
            MemorySegment out = arena.allocate(4L * Math.max(n, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("jacobi_p_all_f32", "i", "fffplp").invokeExact(alpha, beta, x, out, n, err), err);
            return out.toArray(ValueLayout.JAVA_FLOAT);
        });
    }

    /**
     * Checks the parameters of a family.
     *
     * @param family the family
     * @param a the first parameter of the family, ignored by some families
     * @param b the second parameter of the family, ignored by some families
     * @throws OrthopolyException when the library rejects the input
     */
    public static void familyCheck(Family family, float a, float b) {
        Native.run(arena -> {
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("family_check_f32", "i", "iffp").invokeExact(family.code(), a, b, err), err);
            return null;
        });
    }

    /**
     * Gives the end points of the support interval, without a check of the parameters.
     *
     * @param family the family
     * @param a the first parameter of the family, ignored by some families
     * @param b the second parameter of the family, ignored by some families
     * @return the end points
     * @throws OrthopolyException when the library rejects the input
     */
    public static SupportF32 familySupport(Family family, float a, float b) {
        return Native.run(arena -> {
            MemorySegment lo = arena.allocate(4L * Math.max(1, 1), 8);
            MemorySegment hi = arena.allocate(4L * Math.max(1, 1), 8);
            Native.check((int) Native.fn("family_support_f32", "i", "iffpp").invokeExact(family.code(), a, b, lo, hi), null);
            return new SupportF32(lo.get(ValueLayout.JAVA_FLOAT, 0), hi.get(ValueLayout.JAVA_FLOAT, 0));
        });
    }

    /**
     * Tells whether the weight of a family is symmetric.
     *
     * @param family the family
     * @param a the first parameter of the family, ignored by some families
     * @param b the second parameter of the family, ignored by some families
     * @return true when the weight is symmetric
     * @throws OrthopolyException when the library rejects the input
     */
    public static boolean familyIsSymmetric(Family family, float a, float b) {
        return Native.run(arena -> {
            MemorySegment out = arena.allocate(4, 4);
            Native.check((int) Native.fn("family_is_symmetric_f32", "i", "iffp").invokeExact(family.code(), a, b, out), null);
            return out.get(ValueLayout.JAVA_INT, 0) != 0;
        });
    }

    /**
     * Gives the monic recurrence pair at index {@code k}.
     *
     * @param family the family
     * @param a the first parameter of the family, ignored by some families
     * @param b the second parameter of the family, ignored by some families
     * @param k the index, 0 or more
     * @return the pair alpha and beta
     * @throws OrthopolyException when the library rejects the input
     */
    public static RecurrencePairF32 recurrenceCoefficients(Family family, float a, float b, long k) {
        return Native.run(arena -> {
            MemorySegment alpha = arena.allocate(4L * Math.max(1, 1), 8);
            MemorySegment beta = arena.allocate(4L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("recurrence_coefficients_f32", "i", "ifflppp").invokeExact(family.code(), a, b, k, alpha, beta, err), err);
            return new RecurrencePairF32(alpha.get(ValueLayout.JAVA_FLOAT, 0), beta.get(ValueLayout.JAVA_FLOAT, 0));
        });
    }

    /**
     * Gives the monic recurrence pairs of indices 0 to {@code len - 1}.
     *
     * @param family the family
     * @param a the first parameter of the family, ignored by some families
     * @param b the second parameter of the family, ignored by some families
     * @param len the number of pairs, 1 or more
     * @return the arrays alpha and beta
     * @throws OrthopolyException when the library rejects the input
     */
    public static MonicPairsF32 recurrenceTable(Family family, float a, float b, int len) {
        return Native.run(arena -> {
            long n = Native.size(len, "len");
            MemorySegment alpha = arena.allocate(4L * Math.max(n, 1), 8);
            MemorySegment beta = arena.allocate(4L * Math.max(n, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("recurrence_table_f32", "i", "iffpplp").invokeExact(family.code(), a, b, alpha, beta, n, err), err);
            return new MonicPairsF32(alpha.toArray(ValueLayout.JAVA_FLOAT), beta.toArray(ValueLayout.JAVA_FLOAT));
        });
    }

    /**
     * Sums a series of Chebyshev T polynomials.
     *
     * @param coeffs the coefficients, lowest order first
     * @param x the point
     * @return the sum
     * @throws OrthopolyException when the library rejects the input
     */
    public static float chebyshevSeries(float[] coeffs, float x) {
        return Native.run(arena -> {
            MemorySegment c = arena.allocateFrom(ValueLayout.JAVA_FLOAT, coeffs);
            MemorySegment out = arena.allocate(4, 4);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("chebyshev_series_f32", "i", "plfpp").invokeExact(c, (long) coeffs.length, x, out, err), err);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        });
    }

    /**
     * Sums a series of Legendre P polynomials.
     *
     * @param coeffs the coefficients, lowest order first
     * @param x the point
     * @return the sum
     * @throws OrthopolyException when the library rejects the input
     */
    public static float legendreSeries(float[] coeffs, float x) {
        return Native.run(arena -> {
            MemorySegment c = arena.allocateFrom(ValueLayout.JAVA_FLOAT, coeffs);
            MemorySegment out = arena.allocate(4, 4);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("legendre_series_f32", "i", "plfpp").invokeExact(c, (long) coeffs.length, x, out, err), err);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        });
    }

    /**
     * Gives the Gauss-Legendre rule with {@code n} nodes.
     *
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    public static RuleF32 gaussLegendreF32(int n) {
        return Native.run(arena -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = arena.allocate(4L * Math.max(len, 1), 8);
            MemorySegment weights = arena.allocate(4L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("gauss_legendre_f32", "i", "pplp").invokeExact(nodes, weights, len, err), err);
            return new RuleF32(nodes.toArray(ValueLayout.JAVA_FLOAT), weights.toArray(ValueLayout.JAVA_FLOAT));
        });
    }

    /**
     * Gives the Gauss-Chebyshev T rule with {@code n} nodes.
     *
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    public static RuleF32 gaussChebyshevTF32(int n) {
        return Native.run(arena -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = arena.allocate(4L * Math.max(len, 1), 8);
            MemorySegment weights = arena.allocate(4L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("gauss_chebyshev_t_f32", "i", "pplp").invokeExact(nodes, weights, len, err), err);
            return new RuleF32(nodes.toArray(ValueLayout.JAVA_FLOAT), weights.toArray(ValueLayout.JAVA_FLOAT));
        });
    }

    /**
     * Gives the Gauss-Chebyshev U rule with {@code n} nodes.
     *
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    public static RuleF32 gaussChebyshevUF32(int n) {
        return Native.run(arena -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = arena.allocate(4L * Math.max(len, 1), 8);
            MemorySegment weights = arena.allocate(4L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("gauss_chebyshev_u_f32", "i", "pplp").invokeExact(nodes, weights, len, err), err);
            return new RuleF32(nodes.toArray(ValueLayout.JAVA_FLOAT), weights.toArray(ValueLayout.JAVA_FLOAT));
        });
    }

    /**
     * Gives the Gauss-Lobatto-Legendre rule with {@code n} nodes.
     *
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    public static RuleF32 gaussLobattoLegendreF32(int n) {
        return Native.run(arena -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = arena.allocate(4L * Math.max(len, 1), 8);
            MemorySegment weights = arena.allocate(4L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("gauss_lobatto_legendre_f32", "i", "pplp").invokeExact(nodes, weights, len, err), err);
            return new RuleF32(nodes.toArray(ValueLayout.JAVA_FLOAT), weights.toArray(ValueLayout.JAVA_FLOAT));
        });
    }

    /**
     * Gives the left Gauss-Radau-Legendre rule with {@code n} nodes.
     *
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    public static RuleF32 gaussRadauLegendreF32(int n) {
        return Native.run(arena -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = arena.allocate(4L * Math.max(len, 1), 8);
            MemorySegment weights = arena.allocate(4L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("gauss_radau_legendre_f32", "i", "pplp").invokeExact(nodes, weights, len, err), err);
            return new RuleF32(nodes.toArray(ValueLayout.JAVA_FLOAT), weights.toArray(ValueLayout.JAVA_FLOAT));
        });
    }

    /**
     * Gives the Gauss-Hermite rule with {@code n} nodes.
     *
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    public static RuleF32 gaussHermiteF32(int n) {
        return Native.run(arena -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = arena.allocate(4L * Math.max(len, 1), 8);
            MemorySegment weights = arena.allocate(4L * Math.max(len, 1), 8);
            MemorySegment work = arena.allocate(4L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("gauss_hermite_f32", "i", "ppplp").invokeExact(nodes, weights, work, len, err), err);
            return new RuleF32(nodes.toArray(ValueLayout.JAVA_FLOAT), weights.toArray(ValueLayout.JAVA_FLOAT));
        });
    }

    /**
     * Gives the Gauss-Hermite-E rule with {@code n} nodes.
     *
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    public static RuleF32 gaussHermiteEF32(int n) {
        return Native.run(arena -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = arena.allocate(4L * Math.max(len, 1), 8);
            MemorySegment weights = arena.allocate(4L * Math.max(len, 1), 8);
            MemorySegment work = arena.allocate(4L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("gauss_hermite_e_f32", "i", "ppplp").invokeExact(nodes, weights, work, len, err), err);
            return new RuleF32(nodes.toArray(ValueLayout.JAVA_FLOAT), weights.toArray(ValueLayout.JAVA_FLOAT));
        });
    }

    /**
     * Gives the Gauss-Laguerre rule with {@code n} nodes.
     *
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    public static RuleF32 gaussLaguerreF32(int n) {
        return Native.run(arena -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = arena.allocate(4L * Math.max(len, 1), 8);
            MemorySegment weights = arena.allocate(4L * Math.max(len, 1), 8);
            MemorySegment work = arena.allocate(4L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("gauss_laguerre_f32", "i", "ppplp").invokeExact(nodes, weights, work, len, err), err);
            return new RuleF32(nodes.toArray(ValueLayout.JAVA_FLOAT), weights.toArray(ValueLayout.JAVA_FLOAT));
        });
    }

    /**
     * Gives the generalized Gauss-Laguerre rule with {@code n} nodes.
     *
     * @param alpha the parameter alpha
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    public static RuleF32 gaussGenLaguerre(float alpha, int n) {
        return Native.run(arena -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = arena.allocate(4L * Math.max(len, 1), 8);
            MemorySegment weights = arena.allocate(4L * Math.max(len, 1), 8);
            MemorySegment work = arena.allocate(4L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("gauss_gen_laguerre_f32", "i", "fppplp").invokeExact(alpha, nodes, weights, work, len, err), err);
            return new RuleF32(nodes.toArray(ValueLayout.JAVA_FLOAT), weights.toArray(ValueLayout.JAVA_FLOAT));
        });
    }

    /**
     * Gives the Gauss-Gegenbauer rule with {@code n} nodes.
     *
     * @param lambda the parameter lambda
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    public static RuleF32 gaussGegenbauer(float lambda, int n) {
        return Native.run(arena -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = arena.allocate(4L * Math.max(len, 1), 8);
            MemorySegment weights = arena.allocate(4L * Math.max(len, 1), 8);
            MemorySegment work = arena.allocate(4L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("gauss_gegenbauer_f32", "i", "fppplp").invokeExact(lambda, nodes, weights, work, len, err), err);
            return new RuleF32(nodes.toArray(ValueLayout.JAVA_FLOAT), weights.toArray(ValueLayout.JAVA_FLOAT));
        });
    }

    /**
     * Gives the Gauss-Jacobi rule with {@code n} nodes.
     *
     * @param alpha the parameter alpha
     * @param beta the parameter beta
     * @param n the number of nodes, 1 or more
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    public static RuleF32 gaussJacobi(float alpha, float beta, int n) {
        return Native.run(arena -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = arena.allocate(4L * Math.max(len, 1), 8);
            MemorySegment weights = arena.allocate(4L * Math.max(len, 1), 8);
            MemorySegment work = arena.allocate(4L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("gauss_jacobi_f32", "i", "ffppplp").invokeExact(alpha, beta, nodes, weights, work, len, err), err);
            return new RuleF32(nodes.toArray(ValueLayout.JAVA_FLOAT), weights.toArray(ValueLayout.JAVA_FLOAT));
        });
    }

    /**
     * Gives a Gauss rule from monic recurrence coefficients.
     *
     * @param alpha the coefficients alpha
     * @param beta the coefficients beta, as many as alpha
     * @return the nodes and the weights
     * @throws OrthopolyException when the library rejects the input
     */
    public static RuleF32 gaussFromRecurrence(float[] alpha, float[] beta) {
        return Native.run(arena -> {
            Native.same(alpha.length, beta.length, "beta");
            long len = alpha.length;
            MemorySegment al = arena.allocateFrom(ValueLayout.JAVA_FLOAT, alpha);
            MemorySegment be = arena.allocateFrom(ValueLayout.JAVA_FLOAT, beta);
            MemorySegment nodes = arena.allocate(4L * Math.max(len, 1), 8);
            MemorySegment weights = arena.allocate(4L * Math.max(len, 1), 8);
            MemorySegment work = arena.allocate(4L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("gauss_from_recurrence_f32", "i", "ppppplp").invokeExact(al, be, nodes, weights, work, len, err), err);
            return new RuleF32(nodes.toArray(ValueLayout.JAVA_FLOAT), weights.toArray(ValueLayout.JAVA_FLOAT));
        });
    }

    /**
     * Gives {@code m} monic recurrence pairs from a discrete measure with the Stieltjes method.
     *
     * @param nodes the nodes of the measure
     * @param weights the weights of the measure, as many as nodes
     * @param m the number of pairs, from 1 to the number of nodes
     * @return the arrays alpha and beta
     * @throws OrthopolyException when the library rejects the input
     */
    public static MonicPairsF32 stieltjes(float[] nodes, float[] weights, int m) {
        return Native.run(arena -> {
            Native.same(nodes.length, weights.length, "weights");
            long n = nodes.length;
            long mm = Native.size(m, "m");
            MemorySegment no = arena.allocateFrom(ValueLayout.JAVA_FLOAT, nodes);
            MemorySegment we = arena.allocateFrom(ValueLayout.JAVA_FLOAT, weights);
            MemorySegment alpha = arena.allocate(4L * Math.max(mm, 1), 8);
            MemorySegment beta = arena.allocate(4L * Math.max(mm, 1), 8);
            MemorySegment work = arena.allocate(4L * Math.max(2 * n, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("stieltjes_f32", "i", "pplpplpp").invokeExact(no, we, n, alpha, beta, mm, work, err), err);
            return new MonicPairsF32(alpha.toArray(ValueLayout.JAVA_FLOAT), beta.toArray(ValueLayout.JAVA_FLOAT));
        });
    }

    /**
     * Gives {@code m} monic recurrence pairs from a discrete measure with the Lanczos method.
     *
     * @param nodes the nodes of the measure
     * @param weights the weights of the measure, as many as nodes
     * @param m the number of pairs, from 1 to the number of nodes
     * @return the arrays alpha and beta
     * @throws OrthopolyException when the library rejects the input
     */
    public static MonicPairsF32 lanczos(float[] nodes, float[] weights, int m) {
        return Native.run(arena -> {
            Native.same(nodes.length, weights.length, "weights");
            long n = nodes.length;
            long mm = Native.size(m, "m");
            MemorySegment no = arena.allocateFrom(ValueLayout.JAVA_FLOAT, nodes);
            MemorySegment we = arena.allocateFrom(ValueLayout.JAVA_FLOAT, weights);
            MemorySegment alpha = arena.allocate(4L * Math.max(mm, 1), 8);
            MemorySegment beta = arena.allocate(4L * Math.max(mm, 1), 8);
            MemorySegment work = arena.allocate(4L * Math.max(2 * n, 1), 8);
            MemorySegment err = Native.err(arena);
            Native.check((int) Native.fn("lanczos_f32", "i", "pplpplpp").invokeExact(no, we, n, alpha, beta, mm, work, err), err);
            return new MonicPairsF32(alpha.toArray(ValueLayout.JAVA_FLOAT), beta.toArray(ValueLayout.JAVA_FLOAT));
        });
    }

    /**
     * Gives the version of the core library.
     *
     * @return the version text
     */
    public static String version() {
        return Native.text("version");
    }

    /**
     * Gives the largest supported polynomial order.
     *
     * @return the largest order
     */
    public static long maxOrder() {
        return Native.number("max_order");
    }
}
