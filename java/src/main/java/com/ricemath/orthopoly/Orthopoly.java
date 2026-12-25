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
        return Native.run(a -> {
            MemorySegment out = a.allocate(8L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            MemorySegment value = a.allocate(8L * Math.max(1, 1), 8);
            MemorySegment derivative = a.allocate(8L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            long n = Native.size(len, "len");
            MemorySegment out = a.allocate(8L * Math.max(n, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            MemorySegment out = a.allocate(8L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            MemorySegment value = a.allocate(8L * Math.max(1, 1), 8);
            MemorySegment derivative = a.allocate(8L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            long n = Native.size(len, "len");
            MemorySegment out = a.allocate(8L * Math.max(n, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            MemorySegment out = a.allocate(8L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            MemorySegment value = a.allocate(8L * Math.max(1, 1), 8);
            MemorySegment derivative = a.allocate(8L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            long n = Native.size(len, "len");
            MemorySegment out = a.allocate(8L * Math.max(n, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            MemorySegment out = a.allocate(8L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            MemorySegment value = a.allocate(8L * Math.max(1, 1), 8);
            MemorySegment derivative = a.allocate(8L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            long n = Native.size(len, "len");
            MemorySegment out = a.allocate(8L * Math.max(n, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            MemorySegment out = a.allocate(8L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            MemorySegment value = a.allocate(8L * Math.max(1, 1), 8);
            MemorySegment derivative = a.allocate(8L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            long n = Native.size(len, "len");
            MemorySegment out = a.allocate(8L * Math.max(n, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            MemorySegment out = a.allocate(8L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            MemorySegment value = a.allocate(8L * Math.max(1, 1), 8);
            MemorySegment derivative = a.allocate(8L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            long n = Native.size(len, "len");
            MemorySegment out = a.allocate(8L * Math.max(n, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            MemorySegment out = a.allocate(8L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            MemorySegment value = a.allocate(8L * Math.max(1, 1), 8);
            MemorySegment derivative = a.allocate(8L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            long n = Native.size(len, "len");
            MemorySegment out = a.allocate(8L * Math.max(n, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            MemorySegment out = a.allocate(8L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            MemorySegment value = a.allocate(8L * Math.max(1, 1), 8);
            MemorySegment derivative = a.allocate(8L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            long n = Native.size(len, "len");
            MemorySegment out = a.allocate(8L * Math.max(n, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            MemorySegment out = a.allocate(8L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            MemorySegment value = a.allocate(8L * Math.max(1, 1), 8);
            MemorySegment derivative = a.allocate(8L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            long n = Native.size(len, "len");
            MemorySegment out = a.allocate(8L * Math.max(n, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            MemorySegment c = a.allocateFrom(ValueLayout.JAVA_DOUBLE, coeffs);
            MemorySegment out = a.allocate(8, 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            MemorySegment c = a.allocateFrom(ValueLayout.JAVA_DOUBLE, coeffs);
            MemorySegment out = a.allocate(8, 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = a.allocate(8L * Math.max(len, 1), 8);
            MemorySegment weights = a.allocate(8L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = a.allocate(8L * Math.max(len, 1), 8);
            MemorySegment weights = a.allocate(8L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = a.allocate(8L * Math.max(len, 1), 8);
            MemorySegment weights = a.allocate(8L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = a.allocate(8L * Math.max(len, 1), 8);
            MemorySegment weights = a.allocate(8L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = a.allocate(8L * Math.max(len, 1), 8);
            MemorySegment weights = a.allocate(8L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = a.allocate(8L * Math.max(len, 1), 8);
            MemorySegment weights = a.allocate(8L * Math.max(len, 1), 8);
            MemorySegment work = a.allocate(8L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = a.allocate(8L * Math.max(len, 1), 8);
            MemorySegment weights = a.allocate(8L * Math.max(len, 1), 8);
            MemorySegment work = a.allocate(8L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = a.allocate(8L * Math.max(len, 1), 8);
            MemorySegment weights = a.allocate(8L * Math.max(len, 1), 8);
            MemorySegment work = a.allocate(8L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = a.allocate(8L * Math.max(len, 1), 8);
            MemorySegment weights = a.allocate(8L * Math.max(len, 1), 8);
            MemorySegment work = a.allocate(8L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = a.allocate(8L * Math.max(len, 1), 8);
            MemorySegment weights = a.allocate(8L * Math.max(len, 1), 8);
            MemorySegment work = a.allocate(8L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = a.allocate(8L * Math.max(len, 1), 8);
            MemorySegment weights = a.allocate(8L * Math.max(len, 1), 8);
            MemorySegment work = a.allocate(8L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            Native.same(alpha.length, beta.length, "beta");
            long len = alpha.length;
            MemorySegment al = a.allocateFrom(ValueLayout.JAVA_DOUBLE, alpha);
            MemorySegment be = a.allocateFrom(ValueLayout.JAVA_DOUBLE, beta);
            MemorySegment nodes = a.allocate(8L * Math.max(len, 1), 8);
            MemorySegment weights = a.allocate(8L * Math.max(len, 1), 8);
            MemorySegment work = a.allocate(8L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            Native.same(nodes.length, weights.length, "weights");
            long n = nodes.length;
            long mm = Native.size(m, "m");
            MemorySegment no = a.allocateFrom(ValueLayout.JAVA_DOUBLE, nodes);
            MemorySegment we = a.allocateFrom(ValueLayout.JAVA_DOUBLE, weights);
            MemorySegment alpha = a.allocate(8L * Math.max(mm, 1), 8);
            MemorySegment beta = a.allocate(8L * Math.max(mm, 1), 8);
            MemorySegment work = a.allocate(8L * Math.max(2 * n, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            Native.same(nodes.length, weights.length, "weights");
            long n = nodes.length;
            long mm = Native.size(m, "m");
            MemorySegment no = a.allocateFrom(ValueLayout.JAVA_DOUBLE, nodes);
            MemorySegment we = a.allocateFrom(ValueLayout.JAVA_DOUBLE, weights);
            MemorySegment alpha = a.allocate(8L * Math.max(mm, 1), 8);
            MemorySegment beta = a.allocate(8L * Math.max(mm, 1), 8);
            MemorySegment work = a.allocate(8L * Math.max(2 * n, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            MemorySegment out = a.allocate(4L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            MemorySegment value = a.allocate(4L * Math.max(1, 1), 8);
            MemorySegment derivative = a.allocate(4L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            long n = Native.size(len, "len");
            MemorySegment out = a.allocate(4L * Math.max(n, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            MemorySegment out = a.allocate(4L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            MemorySegment value = a.allocate(4L * Math.max(1, 1), 8);
            MemorySegment derivative = a.allocate(4L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            long n = Native.size(len, "len");
            MemorySegment out = a.allocate(4L * Math.max(n, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            MemorySegment out = a.allocate(4L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            MemorySegment value = a.allocate(4L * Math.max(1, 1), 8);
            MemorySegment derivative = a.allocate(4L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            long n = Native.size(len, "len");
            MemorySegment out = a.allocate(4L * Math.max(n, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            MemorySegment out = a.allocate(4L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            MemorySegment value = a.allocate(4L * Math.max(1, 1), 8);
            MemorySegment derivative = a.allocate(4L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            long n = Native.size(len, "len");
            MemorySegment out = a.allocate(4L * Math.max(n, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            MemorySegment out = a.allocate(4L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            MemorySegment value = a.allocate(4L * Math.max(1, 1), 8);
            MemorySegment derivative = a.allocate(4L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            long n = Native.size(len, "len");
            MemorySegment out = a.allocate(4L * Math.max(n, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            MemorySegment out = a.allocate(4L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            MemorySegment value = a.allocate(4L * Math.max(1, 1), 8);
            MemorySegment derivative = a.allocate(4L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            long n = Native.size(len, "len");
            MemorySegment out = a.allocate(4L * Math.max(n, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            MemorySegment out = a.allocate(4L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            MemorySegment value = a.allocate(4L * Math.max(1, 1), 8);
            MemorySegment derivative = a.allocate(4L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            long n = Native.size(len, "len");
            MemorySegment out = a.allocate(4L * Math.max(n, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            MemorySegment out = a.allocate(4L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            MemorySegment value = a.allocate(4L * Math.max(1, 1), 8);
            MemorySegment derivative = a.allocate(4L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            long n = Native.size(len, "len");
            MemorySegment out = a.allocate(4L * Math.max(n, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            MemorySegment out = a.allocate(4L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            MemorySegment value = a.allocate(4L * Math.max(1, 1), 8);
            MemorySegment derivative = a.allocate(4L * Math.max(1, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            long n = Native.size(len, "len");
            MemorySegment out = a.allocate(4L * Math.max(n, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            MemorySegment c = a.allocateFrom(ValueLayout.JAVA_FLOAT, coeffs);
            MemorySegment out = a.allocate(4, 4);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            MemorySegment c = a.allocateFrom(ValueLayout.JAVA_FLOAT, coeffs);
            MemorySegment out = a.allocate(4, 4);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = a.allocate(4L * Math.max(len, 1), 8);
            MemorySegment weights = a.allocate(4L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = a.allocate(4L * Math.max(len, 1), 8);
            MemorySegment weights = a.allocate(4L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = a.allocate(4L * Math.max(len, 1), 8);
            MemorySegment weights = a.allocate(4L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = a.allocate(4L * Math.max(len, 1), 8);
            MemorySegment weights = a.allocate(4L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = a.allocate(4L * Math.max(len, 1), 8);
            MemorySegment weights = a.allocate(4L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = a.allocate(4L * Math.max(len, 1), 8);
            MemorySegment weights = a.allocate(4L * Math.max(len, 1), 8);
            MemorySegment work = a.allocate(4L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = a.allocate(4L * Math.max(len, 1), 8);
            MemorySegment weights = a.allocate(4L * Math.max(len, 1), 8);
            MemorySegment work = a.allocate(4L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = a.allocate(4L * Math.max(len, 1), 8);
            MemorySegment weights = a.allocate(4L * Math.max(len, 1), 8);
            MemorySegment work = a.allocate(4L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = a.allocate(4L * Math.max(len, 1), 8);
            MemorySegment weights = a.allocate(4L * Math.max(len, 1), 8);
            MemorySegment work = a.allocate(4L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = a.allocate(4L * Math.max(len, 1), 8);
            MemorySegment weights = a.allocate(4L * Math.max(len, 1), 8);
            MemorySegment work = a.allocate(4L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            long len = Native.size(n, "n");
            MemorySegment nodes = a.allocate(4L * Math.max(len, 1), 8);
            MemorySegment weights = a.allocate(4L * Math.max(len, 1), 8);
            MemorySegment work = a.allocate(4L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            Native.same(alpha.length, beta.length, "beta");
            long len = alpha.length;
            MemorySegment al = a.allocateFrom(ValueLayout.JAVA_FLOAT, alpha);
            MemorySegment be = a.allocateFrom(ValueLayout.JAVA_FLOAT, beta);
            MemorySegment nodes = a.allocate(4L * Math.max(len, 1), 8);
            MemorySegment weights = a.allocate(4L * Math.max(len, 1), 8);
            MemorySegment work = a.allocate(4L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            Native.same(nodes.length, weights.length, "weights");
            long n = nodes.length;
            long mm = Native.size(m, "m");
            MemorySegment no = a.allocateFrom(ValueLayout.JAVA_FLOAT, nodes);
            MemorySegment we = a.allocateFrom(ValueLayout.JAVA_FLOAT, weights);
            MemorySegment alpha = a.allocate(4L * Math.max(mm, 1), 8);
            MemorySegment beta = a.allocate(4L * Math.max(mm, 1), 8);
            MemorySegment work = a.allocate(4L * Math.max(2 * n, 1), 8);
            MemorySegment err = Native.err(a);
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
        return Native.run(a -> {
            Native.same(nodes.length, weights.length, "weights");
            long n = nodes.length;
            long mm = Native.size(m, "m");
            MemorySegment no = a.allocateFrom(ValueLayout.JAVA_FLOAT, nodes);
            MemorySegment we = a.allocateFrom(ValueLayout.JAVA_FLOAT, weights);
            MemorySegment alpha = a.allocate(4L * Math.max(mm, 1), 8);
            MemorySegment beta = a.allocate(4L * Math.max(mm, 1), 8);
            MemorySegment work = a.allocate(4L * Math.max(2 * n, 1), 8);
            MemorySegment err = Native.err(a);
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

    private static final String[] IN_X = {"x"};
    private static final String[] IN_LAMBDA_X = {"lambda", "x"};
    private static final String[] IN_ALPHA_X = {"alpha", "x"};
    private static final String[] IN_JACOBI = {"alpha", "beta", "x"};

    /**
     * Propagates uncertainty through the Legendre P polynomial of order {@code n}. The inputs of
     * every method that ends in Propagate are given in the order of the plain method: the
     * parameters, then the point.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the row-major correlation matrix with one row for each input, or null for the identity
     * @return the value, its standard deviation, its gradient and its warnings
     * @throws OrthopolyException when the library rejects the input
     */
    public static Propagated legendrePPropagate(long n, double[] values, double[] stdDevs, double[][] corr) {
        return Uncertain.one("legendre_p_propagate", n, IN_X, values, stdDevs, corr);
    }

    /**
     * Propagates uncertainty through the Legendre P polynomial and its derivative.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the results for the value and for the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    public static PropagatedPair legendrePWithDerivativePropagate(long n, double[] values, double[] stdDevs,
        double[][] corr) {
        return Uncertain.two("legendre_p_with_derivative_propagate", n, IN_X, values, stdDevs, corr);
    }

    /**
     * Propagates uncertainty through the Chebyshev T polynomial.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the value, its standard deviation, its gradient and its warnings
     * @throws OrthopolyException when the library rejects the input
     */
    public static Propagated chebyshevTPropagate(long n, double[] values, double[] stdDevs, double[][] corr) {
        return Uncertain.one("chebyshev_t_propagate", n, IN_X, values, stdDevs, corr);
    }

    /**
     * Propagates uncertainty through the Chebyshev T polynomial and its derivative.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the results for the value and for the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    public static PropagatedPair chebyshevTWithDerivativePropagate(long n, double[] values, double[] stdDevs,
        double[][] corr) {
        return Uncertain.two("chebyshev_t_with_derivative_propagate", n, IN_X, values, stdDevs, corr);
    }

    /**
     * Propagates uncertainty through the Chebyshev U polynomial.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the value, its standard deviation, its gradient and its warnings
     * @throws OrthopolyException when the library rejects the input
     */
    public static Propagated chebyshevUPropagate(long n, double[] values, double[] stdDevs, double[][] corr) {
        return Uncertain.one("chebyshev_u_propagate", n, IN_X, values, stdDevs, corr);
    }

    /**
     * Propagates uncertainty through the Chebyshev U polynomial and its derivative.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the results for the value and for the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    public static PropagatedPair chebyshevUWithDerivativePropagate(long n, double[] values, double[] stdDevs,
        double[][] corr) {
        return Uncertain.two("chebyshev_u_with_derivative_propagate", n, IN_X, values, stdDevs, corr);
    }

    /**
     * Propagates uncertainty through the Hermite H polynomial (physicists).
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the value, its standard deviation, its gradient and its warnings
     * @throws OrthopolyException when the library rejects the input
     */
    public static Propagated hermiteHPropagate(long n, double[] values, double[] stdDevs, double[][] corr) {
        return Uncertain.one("hermite_h_propagate", n, IN_X, values, stdDevs, corr);
    }

    /**
     * Propagates uncertainty through the Hermite H polynomial and its derivative.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the results for the value and for the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    public static PropagatedPair hermiteHWithDerivativePropagate(long n, double[] values, double[] stdDevs,
        double[][] corr) {
        return Uncertain.two("hermite_h_with_derivative_propagate", n, IN_X, values, stdDevs, corr);
    }

    /**
     * Propagates uncertainty through the Hermite He polynomial (probabilists).
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the value, its standard deviation, its gradient and its warnings
     * @throws OrthopolyException when the library rejects the input
     */
    public static Propagated hermiteHePropagate(long n, double[] values, double[] stdDevs, double[][] corr) {
        return Uncertain.one("hermite_he_propagate", n, IN_X, values, stdDevs, corr);
    }

    /**
     * Propagates uncertainty through the Hermite He polynomial and its derivative.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the results for the value and for the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    public static PropagatedPair hermiteHeWithDerivativePropagate(long n, double[] values, double[] stdDevs,
        double[][] corr) {
        return Uncertain.two("hermite_he_with_derivative_propagate", n, IN_X, values, stdDevs, corr);
    }

    /**
     * Propagates uncertainty through the Laguerre L polynomial.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the value, its standard deviation, its gradient and its warnings
     * @throws OrthopolyException when the library rejects the input
     */
    public static Propagated laguerreLPropagate(long n, double[] values, double[] stdDevs, double[][] corr) {
        return Uncertain.one("laguerre_l_propagate", n, IN_X, values, stdDevs, corr);
    }

    /**
     * Propagates uncertainty through the Laguerre L polynomial and its derivative.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the results for the value and for the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    public static PropagatedPair laguerreLWithDerivativePropagate(long n, double[] values, double[] stdDevs,
        double[][] corr) {
        return Uncertain.two("laguerre_l_with_derivative_propagate", n, IN_X, values, stdDevs, corr);
    }

    /**
     * Propagates uncertainty through the Gegenbauer C polynomial. The inputs are lambda, then x.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the value, its standard deviation, its gradient and its warnings
     * @throws OrthopolyException when the library rejects the input
     */
    public static Propagated gegenbauerCPropagate(long n, double[] values, double[] stdDevs, double[][] corr) {
        return Uncertain.one("gegenbauer_c_propagate", n, IN_LAMBDA_X, values, stdDevs, corr);
    }

    /**
     * Propagates uncertainty through the Gegenbauer C polynomial and its derivative.
     *
     * @param n the order, 0 or more
     * @param values the input values: lambda, then x
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the results for the value and for the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    public static PropagatedPair gegenbauerCWithDerivativePropagate(long n, double[] values, double[] stdDevs,
        double[][] corr) {
        return Uncertain.two("gegenbauer_c_with_derivative_propagate", n, IN_LAMBDA_X, values, stdDevs, corr);
    }

    /**
     * Propagates uncertainty through the generalized Laguerre polynomial. The inputs are alpha, then x.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the value, its standard deviation, its gradient and its warnings
     * @throws OrthopolyException when the library rejects the input
     */
    public static Propagated genLaguerreLPropagate(long n, double[] values, double[] stdDevs, double[][] corr) {
        return Uncertain.one("gen_laguerre_l_propagate", n, IN_ALPHA_X, values, stdDevs, corr);
    }

    /**
     * Propagates uncertainty through the generalized Laguerre polynomial and its derivative.
     *
     * @param n the order, 0 or more
     * @param values the input values: alpha, then x
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the results for the value and for the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    public static PropagatedPair genLaguerreLWithDerivativePropagate(long n, double[] values, double[] stdDevs,
        double[][] corr) {
        return Uncertain.two("gen_laguerre_l_with_derivative_propagate", n, IN_ALPHA_X, values, stdDevs, corr);
    }

    /**
     * Propagates uncertainty through the Jacobi P polynomial. The inputs are alpha, beta, then x.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the value, its standard deviation, its gradient and its warnings
     * @throws OrthopolyException when the library rejects the input
     */
    public static Propagated jacobiPPropagate(long n, double[] values, double[] stdDevs, double[][] corr) {
        return Uncertain.one("jacobi_p_propagate", n, IN_JACOBI, values, stdDevs, corr);
    }

    /**
     * Propagates uncertainty through the Jacobi P polynomial and its derivative.
     *
     * @param n the order, 0 or more
     * @param values the input values: alpha, beta, then x
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the results for the value and for the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    public static PropagatedPair jacobiPWithDerivativePropagate(long n, double[] values, double[] stdDevs,
        double[][] corr) {
        return Uncertain.two("jacobi_p_with_derivative_propagate", n, IN_JACOBI, values, stdDevs, corr);
    }

    /**
     * Float form of {@link #legendrePPropagate(long, double[], double[], double[][])}. The results hold the
     * float values of the library widened to double.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the result of the library
     * @throws OrthopolyException when the library rejects the input
     */
    public static Propagated legendrePPropagate(long n, float[] values, float[] stdDevs, float[][] corr) {
        return Uncertain.oneF32("legendre_p_propagate", n, IN_X, values, stdDevs, corr);
    }

    /**
     * Float form of {@link #legendrePWithDerivativePropagate(long, double[], double[], double[][])}. The results hold the
     * float values of the library widened to double.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the result of the library
     * @throws OrthopolyException when the library rejects the input
     */
    public static PropagatedPair legendrePWithDerivativePropagate(long n, float[] values, float[] stdDevs, float[][] corr) {
        return Uncertain.twoF32("legendre_p_with_derivative_propagate", n, IN_X, values, stdDevs, corr);
    }

    /**
     * Float form of {@link #chebyshevTPropagate(long, double[], double[], double[][])}. The results hold the
     * float values of the library widened to double.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the result of the library
     * @throws OrthopolyException when the library rejects the input
     */
    public static Propagated chebyshevTPropagate(long n, float[] values, float[] stdDevs, float[][] corr) {
        return Uncertain.oneF32("chebyshev_t_propagate", n, IN_X, values, stdDevs, corr);
    }

    /**
     * Float form of {@link #chebyshevTWithDerivativePropagate(long, double[], double[], double[][])}. The results hold the
     * float values of the library widened to double.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the result of the library
     * @throws OrthopolyException when the library rejects the input
     */
    public static PropagatedPair chebyshevTWithDerivativePropagate(long n, float[] values, float[] stdDevs, float[][] corr) {
        return Uncertain.twoF32("chebyshev_t_with_derivative_propagate", n, IN_X, values, stdDevs, corr);
    }

    /**
     * Float form of {@link #chebyshevUPropagate(long, double[], double[], double[][])}. The results hold the
     * float values of the library widened to double.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the result of the library
     * @throws OrthopolyException when the library rejects the input
     */
    public static Propagated chebyshevUPropagate(long n, float[] values, float[] stdDevs, float[][] corr) {
        return Uncertain.oneF32("chebyshev_u_propagate", n, IN_X, values, stdDevs, corr);
    }

    /**
     * Float form of {@link #chebyshevUWithDerivativePropagate(long, double[], double[], double[][])}. The results hold the
     * float values of the library widened to double.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the result of the library
     * @throws OrthopolyException when the library rejects the input
     */
    public static PropagatedPair chebyshevUWithDerivativePropagate(long n, float[] values, float[] stdDevs, float[][] corr) {
        return Uncertain.twoF32("chebyshev_u_with_derivative_propagate", n, IN_X, values, stdDevs, corr);
    }

    /**
     * Float form of {@link #hermiteHPropagate(long, double[], double[], double[][])}. The results hold the
     * float values of the library widened to double.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the result of the library
     * @throws OrthopolyException when the library rejects the input
     */
    public static Propagated hermiteHPropagate(long n, float[] values, float[] stdDevs, float[][] corr) {
        return Uncertain.oneF32("hermite_h_propagate", n, IN_X, values, stdDevs, corr);
    }

    /**
     * Float form of {@link #hermiteHWithDerivativePropagate(long, double[], double[], double[][])}. The results hold the
     * float values of the library widened to double.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the result of the library
     * @throws OrthopolyException when the library rejects the input
     */
    public static PropagatedPair hermiteHWithDerivativePropagate(long n, float[] values, float[] stdDevs, float[][] corr) {
        return Uncertain.twoF32("hermite_h_with_derivative_propagate", n, IN_X, values, stdDevs, corr);
    }

    /**
     * Float form of {@link #hermiteHePropagate(long, double[], double[], double[][])}. The results hold the
     * float values of the library widened to double.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the result of the library
     * @throws OrthopolyException when the library rejects the input
     */
    public static Propagated hermiteHePropagate(long n, float[] values, float[] stdDevs, float[][] corr) {
        return Uncertain.oneF32("hermite_he_propagate", n, IN_X, values, stdDevs, corr);
    }

    /**
     * Float form of {@link #hermiteHeWithDerivativePropagate(long, double[], double[], double[][])}. The results hold the
     * float values of the library widened to double.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the result of the library
     * @throws OrthopolyException when the library rejects the input
     */
    public static PropagatedPair hermiteHeWithDerivativePropagate(long n, float[] values, float[] stdDevs, float[][] corr) {
        return Uncertain.twoF32("hermite_he_with_derivative_propagate", n, IN_X, values, stdDevs, corr);
    }

    /**
     * Float form of {@link #laguerreLPropagate(long, double[], double[], double[][])}. The results hold the
     * float values of the library widened to double.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the result of the library
     * @throws OrthopolyException when the library rejects the input
     */
    public static Propagated laguerreLPropagate(long n, float[] values, float[] stdDevs, float[][] corr) {
        return Uncertain.oneF32("laguerre_l_propagate", n, IN_X, values, stdDevs, corr);
    }

    /**
     * Float form of {@link #laguerreLWithDerivativePropagate(long, double[], double[], double[][])}. The results hold the
     * float values of the library widened to double.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the result of the library
     * @throws OrthopolyException when the library rejects the input
     */
    public static PropagatedPair laguerreLWithDerivativePropagate(long n, float[] values, float[] stdDevs, float[][] corr) {
        return Uncertain.twoF32("laguerre_l_with_derivative_propagate", n, IN_X, values, stdDevs, corr);
    }

    /**
     * Float form of {@link #gegenbauerCPropagate(long, double[], double[], double[][])}. The results hold the
     * float values of the library widened to double.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the result of the library
     * @throws OrthopolyException when the library rejects the input
     */
    public static Propagated gegenbauerCPropagate(long n, float[] values, float[] stdDevs, float[][] corr) {
        return Uncertain.oneF32("gegenbauer_c_propagate", n, IN_LAMBDA_X, values, stdDevs, corr);
    }

    /**
     * Float form of {@link #gegenbauerCWithDerivativePropagate(long, double[], double[], double[][])}. The results hold the
     * float values of the library widened to double.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the result of the library
     * @throws OrthopolyException when the library rejects the input
     */
    public static PropagatedPair gegenbauerCWithDerivativePropagate(long n, float[] values, float[] stdDevs, float[][] corr) {
        return Uncertain.twoF32("gegenbauer_c_with_derivative_propagate", n, IN_LAMBDA_X, values, stdDevs, corr);
    }

    /**
     * Float form of {@link #genLaguerreLPropagate(long, double[], double[], double[][])}. The results hold the
     * float values of the library widened to double.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the result of the library
     * @throws OrthopolyException when the library rejects the input
     */
    public static Propagated genLaguerreLPropagate(long n, float[] values, float[] stdDevs, float[][] corr) {
        return Uncertain.oneF32("gen_laguerre_l_propagate", n, IN_ALPHA_X, values, stdDevs, corr);
    }

    /**
     * Float form of {@link #genLaguerreLWithDerivativePropagate(long, double[], double[], double[][])}. The results hold the
     * float values of the library widened to double.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the result of the library
     * @throws OrthopolyException when the library rejects the input
     */
    public static PropagatedPair genLaguerreLWithDerivativePropagate(long n, float[] values, float[] stdDevs, float[][] corr) {
        return Uncertain.twoF32("gen_laguerre_l_with_derivative_propagate", n, IN_ALPHA_X, values, stdDevs, corr);
    }

    /**
     * Float form of {@link #jacobiPPropagate(long, double[], double[], double[][])}. The results hold the
     * float values of the library widened to double.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the result of the library
     * @throws OrthopolyException when the library rejects the input
     */
    public static Propagated jacobiPPropagate(long n, float[] values, float[] stdDevs, float[][] corr) {
        return Uncertain.oneF32("jacobi_p_propagate", n, IN_JACOBI, values, stdDevs, corr);
    }

    /**
     * Float form of {@link #jacobiPWithDerivativePropagate(long, double[], double[], double[][])}. The results hold the
     * float values of the library widened to double.
     *
     * @param n the order, 0 or more
     * @param values the input values
     * @param stdDevs the input standard deviations, finite and not negative
     * @param corr the correlation matrix, or null for the identity
     * @return the result of the library
     * @throws OrthopolyException when the library rejects the input
     */
    public static PropagatedPair jacobiPWithDerivativePropagate(long n, float[] values, float[] stdDevs, float[][] corr) {
        return Uncertain.twoF32("jacobi_p_with_derivative_propagate", n, IN_JACOBI, values, stdDevs, corr);
    }

    /**
     * Propagates uncertainty through legendreP and gives the value. Each plain input is one measured number, in the
     * order of the plain method; use {@link Measured#exact(double)} for an exact input.
     *
     * @param n the order, 0 or more
     * @param x the measured input x
     * @return the result, with its warnings
     * @throws OrthopolyException when the library rejects the input or no output is available
     */
    public static Propagated legendreP(long n, Measured x) {
        return Uncertain.oneMeasured("legendre_p_propagate", n, new String[] {"x"}, x);
    }

    /**
     * Propagates uncertainty through legendreP and gives the value and the derivative. Each plain input is one measured number, in the
     * order of the plain method; use {@link Measured#exact(double)} for an exact input.
     *
     * @param n the order, 0 or more
     * @param x the measured input x
     * @return the result, with its warnings
     * @throws OrthopolyException when the library rejects the input or no output is available
     */
    public static PropagatedPair legendrePWithDerivative(long n, Measured x) {
        return Uncertain.twoMeasured("legendre_p_with_derivative_propagate", n, new String[] {"x"}, x);
    }

    /**
     * Propagates uncertainty through chebyshevT and gives the value. Each plain input is one measured number, in the
     * order of the plain method; use {@link Measured#exact(double)} for an exact input.
     *
     * @param n the order, 0 or more
     * @param x the measured input x
     * @return the result, with its warnings
     * @throws OrthopolyException when the library rejects the input or no output is available
     */
    public static Propagated chebyshevT(long n, Measured x) {
        return Uncertain.oneMeasured("chebyshev_t_propagate", n, new String[] {"x"}, x);
    }

    /**
     * Propagates uncertainty through chebyshevT and gives the value and the derivative. Each plain input is one measured number, in the
     * order of the plain method; use {@link Measured#exact(double)} for an exact input.
     *
     * @param n the order, 0 or more
     * @param x the measured input x
     * @return the result, with its warnings
     * @throws OrthopolyException when the library rejects the input or no output is available
     */
    public static PropagatedPair chebyshevTWithDerivative(long n, Measured x) {
        return Uncertain.twoMeasured("chebyshev_t_with_derivative_propagate", n, new String[] {"x"}, x);
    }

    /**
     * Propagates uncertainty through chebyshevU and gives the value. Each plain input is one measured number, in the
     * order of the plain method; use {@link Measured#exact(double)} for an exact input.
     *
     * @param n the order, 0 or more
     * @param x the measured input x
     * @return the result, with its warnings
     * @throws OrthopolyException when the library rejects the input or no output is available
     */
    public static Propagated chebyshevU(long n, Measured x) {
        return Uncertain.oneMeasured("chebyshev_u_propagate", n, new String[] {"x"}, x);
    }

    /**
     * Propagates uncertainty through chebyshevU and gives the value and the derivative. Each plain input is one measured number, in the
     * order of the plain method; use {@link Measured#exact(double)} for an exact input.
     *
     * @param n the order, 0 or more
     * @param x the measured input x
     * @return the result, with its warnings
     * @throws OrthopolyException when the library rejects the input or no output is available
     */
    public static PropagatedPair chebyshevUWithDerivative(long n, Measured x) {
        return Uncertain.twoMeasured("chebyshev_u_with_derivative_propagate", n, new String[] {"x"}, x);
    }

    /**
     * Propagates uncertainty through hermiteH and gives the value. Each plain input is one measured number, in the
     * order of the plain method; use {@link Measured#exact(double)} for an exact input.
     *
     * @param n the order, 0 or more
     * @param x the measured input x
     * @return the result, with its warnings
     * @throws OrthopolyException when the library rejects the input or no output is available
     */
    public static Propagated hermiteH(long n, Measured x) {
        return Uncertain.oneMeasured("hermite_h_propagate", n, new String[] {"x"}, x);
    }

    /**
     * Propagates uncertainty through hermiteH and gives the value and the derivative. Each plain input is one measured number, in the
     * order of the plain method; use {@link Measured#exact(double)} for an exact input.
     *
     * @param n the order, 0 or more
     * @param x the measured input x
     * @return the result, with its warnings
     * @throws OrthopolyException when the library rejects the input or no output is available
     */
    public static PropagatedPair hermiteHWithDerivative(long n, Measured x) {
        return Uncertain.twoMeasured("hermite_h_with_derivative_propagate", n, new String[] {"x"}, x);
    }

    /**
     * Propagates uncertainty through hermiteHe and gives the value. Each plain input is one measured number, in the
     * order of the plain method; use {@link Measured#exact(double)} for an exact input.
     *
     * @param n the order, 0 or more
     * @param x the measured input x
     * @return the result, with its warnings
     * @throws OrthopolyException when the library rejects the input or no output is available
     */
    public static Propagated hermiteHe(long n, Measured x) {
        return Uncertain.oneMeasured("hermite_he_propagate", n, new String[] {"x"}, x);
    }

    /**
     * Propagates uncertainty through hermiteHe and gives the value and the derivative. Each plain input is one measured number, in the
     * order of the plain method; use {@link Measured#exact(double)} for an exact input.
     *
     * @param n the order, 0 or more
     * @param x the measured input x
     * @return the result, with its warnings
     * @throws OrthopolyException when the library rejects the input or no output is available
     */
    public static PropagatedPair hermiteHeWithDerivative(long n, Measured x) {
        return Uncertain.twoMeasured("hermite_he_with_derivative_propagate", n, new String[] {"x"}, x);
    }

    /**
     * Propagates uncertainty through laguerreL and gives the value. Each plain input is one measured number, in the
     * order of the plain method; use {@link Measured#exact(double)} for an exact input.
     *
     * @param n the order, 0 or more
     * @param x the measured input x
     * @return the result, with its warnings
     * @throws OrthopolyException when the library rejects the input or no output is available
     */
    public static Propagated laguerreL(long n, Measured x) {
        return Uncertain.oneMeasured("laguerre_l_propagate", n, new String[] {"x"}, x);
    }

    /**
     * Propagates uncertainty through laguerreL and gives the value and the derivative. Each plain input is one measured number, in the
     * order of the plain method; use {@link Measured#exact(double)} for an exact input.
     *
     * @param n the order, 0 or more
     * @param x the measured input x
     * @return the result, with its warnings
     * @throws OrthopolyException when the library rejects the input or no output is available
     */
    public static PropagatedPair laguerreLWithDerivative(long n, Measured x) {
        return Uncertain.twoMeasured("laguerre_l_with_derivative_propagate", n, new String[] {"x"}, x);
    }

    /**
     * Propagates uncertainty through gegenbauerC and gives the value. Each plain input is one measured number, in the
     * order of the plain method; use {@link Measured#exact(double)} for an exact input.
     *
     * @param n the order, 0 or more
     * @param lambdaIn the measured input lambda
     * @param x the measured input x
     * @return the result, with its warnings
     * @throws OrthopolyException when the library rejects the input or no output is available
     */
    public static Propagated gegenbauerC(long n, Measured lambdaIn, Measured x) {
        return Uncertain.oneMeasured("gegenbauer_c_propagate", n, new String[] {"lambda", "x"}, lambdaIn, x);
    }

    /**
     * Propagates uncertainty through gegenbauerC and gives the value and the derivative. Each plain input is one measured number, in the
     * order of the plain method; use {@link Measured#exact(double)} for an exact input.
     *
     * @param n the order, 0 or more
     * @param lambdaIn the measured input lambda
     * @param x the measured input x
     * @return the result, with its warnings
     * @throws OrthopolyException when the library rejects the input or no output is available
     */
    public static PropagatedPair gegenbauerCWithDerivative(long n, Measured lambdaIn, Measured x) {
        return Uncertain.twoMeasured("gegenbauer_c_with_derivative_propagate", n, new String[] {"lambda", "x"}, lambdaIn, x);
    }

    /**
     * Propagates uncertainty through genLaguerreL and gives the value. Each plain input is one measured number, in the
     * order of the plain method; use {@link Measured#exact(double)} for an exact input.
     *
     * @param n the order, 0 or more
     * @param alpha the measured input alpha
     * @param x the measured input x
     * @return the result, with its warnings
     * @throws OrthopolyException when the library rejects the input or no output is available
     */
    public static Propagated genLaguerreL(long n, Measured alpha, Measured x) {
        return Uncertain.oneMeasured("gen_laguerre_l_propagate", n, new String[] {"alpha", "x"}, alpha, x);
    }

    /**
     * Propagates uncertainty through genLaguerreL and gives the value and the derivative. Each plain input is one measured number, in the
     * order of the plain method; use {@link Measured#exact(double)} for an exact input.
     *
     * @param n the order, 0 or more
     * @param alpha the measured input alpha
     * @param x the measured input x
     * @return the result, with its warnings
     * @throws OrthopolyException when the library rejects the input or no output is available
     */
    public static PropagatedPair genLaguerreLWithDerivative(long n, Measured alpha, Measured x) {
        return Uncertain.twoMeasured("gen_laguerre_l_with_derivative_propagate", n, new String[] {"alpha", "x"}, alpha, x);
    }

    /**
     * Propagates uncertainty through jacobiP and gives the value. Each plain input is one measured number, in the
     * order of the plain method; use {@link Measured#exact(double)} for an exact input.
     *
     * @param n the order, 0 or more
     * @param alpha the measured input alpha
     * @param beta the measured input beta
     * @param x the measured input x
     * @return the result, with its warnings
     * @throws OrthopolyException when the library rejects the input or no output is available
     */
    public static Propagated jacobiP(long n, Measured alpha, Measured beta, Measured x) {
        return Uncertain.oneMeasured("jacobi_p_propagate", n, new String[] {"alpha", "beta", "x"}, alpha, beta, x);
    }

    /**
     * Propagates uncertainty through jacobiP and gives the value and the derivative. Each plain input is one measured number, in the
     * order of the plain method; use {@link Measured#exact(double)} for an exact input.
     *
     * @param n the order, 0 or more
     * @param alpha the measured input alpha
     * @param beta the measured input beta
     * @param x the measured input x
     * @return the result, with its warnings
     * @throws OrthopolyException when the library rejects the input or no output is available
     */
    public static PropagatedPair jacobiPWithDerivative(long n, Measured alpha, Measured beta, Measured x) {
        return Uncertain.twoMeasured("jacobi_p_with_derivative_propagate", n, new String[] {"alpha", "beta", "x"}, alpha, beta, x);
    }

    /**
     * Gives the recurrence pair of one index with its uncertainty and its gradient. The first result
     * is alpha and the second is beta; each gradient has the partial derivatives for a and b.
     *
     * @param family the family
     * @param k the index, 0 or more
     * @param values the values of the two parameters a and b
     * @param stdDevs the standard deviations of a and b, finite and not negative
     * @param corr the 2 by 2 correlation matrix, or null for the identity
     * @return the results alpha (first) and beta (second)
     * @throws OrthopolyException when the library rejects the input
     */
    public static PropagatedPair recurrenceCoefficientsPropagate(Family family, long k, double[] values,
        double[] stdDevs, double[][] corr) {
        return Uncertain.recurrence(family, k, values, stdDevs, corr);
    }

    /**
     * Float form of {@link #recurrenceCoefficientsPropagate(Family, long, double[], double[], double[][])}.
     *
     * @param family the family
     * @param k the index, 0 or more
     * @param values the values of the two parameters a and b
     * @param stdDevs the standard deviations of a and b, finite and not negative
     * @param corr the 2 by 2 correlation matrix, or null for the identity
     * @return the results alpha (first) and beta (second)
     * @throws OrthopolyException when the library rejects the input
     */
    public static PropagatedPair recurrenceCoefficientsPropagate(Family family, long k, float[] values,
        float[] stdDevs, float[][] corr) {
        return Uncertain.recurrenceF32(family, k, values, stdDevs, corr);
    }

    /**
     * Measured form of {@link #recurrenceCoefficients(Family, double, double, long)}. The first result
     * is alpha and the second is beta.
     *
     * @param family the family
     * @param a the first parameter of the family
     * @param b the second parameter of the family
     * @param k the index, 0 or more
     * @return the results alpha (first) and beta (second), with their warnings
     * @throws OrthopolyException when the library rejects the input or no output is available
     */
    public static PropagatedPair recurrenceCoefficients(Family family, Measured a, Measured b, long k) {
        return Uncertain.recurrenceMeasured(family, k, a, b);
    }

    /** Sign convention of the associated Legendre functions and spherical harmonics. */
    public enum Phase {
        /** With the Condon-Shortley phase (-1)^m. */
        CONDON_SHORTLEY(0),
        /** Without the Condon-Shortley phase. */
        OMITTED(1);

        private final int code;

        Phase(int code) {
            this.code = code;
        }

        int code() {
            return code;
        }
    }

    /** Normalisation of the Zernike polynomials. */
    public enum ZernikeNorm {
        /** Unit: the value is 1 at rho = 1, theta = 0 for m of 0 or more. */
        UNIT(0),
        /** Orthonormal over the unit disc. */
        ORTHONORMAL(1);

        private final int code;

        ZernikeNorm(int code) {
            this.code = code;
        }

        int code() {
            return code;
        }
    }

    /** Order of the single index of the Zernike terms. */
    public enum ZernikeOrder {
        /** OSA / ANSI index. */
        OSA(0),
        /** Noll index. */
        NOLL(1);

        private final int code;

        ZernikeOrder(int code) {
            this.code = code;
        }

        int code() {
            return code;
        }
    }

    /**
     * A complex value.
     *
     * @param re the real part
     * @param im the imaginary part
     */
    public record Spherical(double re, double im) {
    }

    /**
     * A complex value, single precision.
     *
     * @param re the real part
     * @param im the imaginary part
     */
    public record SphericalF32(float re, float im) {
    }

    /**
     * A value and its Cartesian gradient.
     *
     * @param value the value
     * @param dx the derivative in x
     * @param dy the derivative in y
     */
    public record Gradient(double value, double dx, double dy) {
    }

    /**
     * A value and its Cartesian gradient, single precision.
     *
     * @param value the value
     * @param dx the derivative in x
     * @param dy the derivative in y
     */
    public record GradientF32(float value, float dx, float dy) {
    }

    /**
     * The radial degree and the azimuthal order of a Zernike term.
     *
     * @param n the radial degree
     * @param m the azimuthal order
     */
    public record ZernikeIndex(long n, long m) {
    }

    /**
     * Value of the associated Legendre function of degree l and order m.
     *
     * @param l the degree, 0 or more
     * @param m the order, 0 to l
     * @param x the point x = cos(theta), -1 to 1
     * @param phase the sign convention
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    public static double assocLegendreP(long l, long m, double x, Phase phase) {
        return Native.run(a -> {
            MemorySegment out = a.allocate(8, 8);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("assoc_legendre_p", "i", "lldipp").invokeExact(l, m, x, phase.code(), out, err), err);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        });
    }

    /**
     * Value of the associated Legendre function and its derivative in theta.
     *
     * @param l the degree, 0 or more
     * @param m the order, 0 to l
     * @param theta the polar angle in radians
     * @param phase the sign convention
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    public static Derivative assocLegendrePWithDtheta(long l, long m, double theta, Phase phase) {
        return Native.run(a -> {
            MemorySegment v = a.allocate(8, 8);
            MemorySegment d = a.allocate(8, 8);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("assoc_legendre_p_with_dtheta", "i", "lldippp").invokeExact(l, m, theta, phase.code(), v, d, err), err);
            return new Derivative(v.get(ValueLayout.JAVA_DOUBLE, 0), d.get(ValueLayout.JAVA_DOUBLE, 0));
        });
    }

    /**
     * Table of the associated Legendre function for degrees 0 to lmax. The item (l, m) is at index l*(l+1)/2+m.
     *
     * @param lmax the largest degree, 0 or more
     * @param x the point x = cos(theta), -1 to 1
     * @param phase the sign convention
     * @return an array of (lmax+1)(lmax+2)/2 values
     * @throws OrthopolyException when the library rejects the input
     */
    public static double[] assocLegendrePAll(int lmax, double x, Phase phase) {
        return Native.run(a -> {
            long lm = Native.size(lmax, "lmax");
            long len = (lm + 1) * (lm + 2) / 2;
            MemorySegment out = a.allocate(8L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("assoc_legendre_p_all", "i", "ldiplp").invokeExact(lm, x, phase.code(), out, len, err), err);
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        });
    }

    /**
     * Value of the orthonormal associated Legendre function of degree l and order m.
     *
     * @param l the degree, 0 or more
     * @param m the order, 0 to l
     * @param x the point x = cos(theta), -1 to 1
     * @param phase the sign convention
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    public static double assocLegendrePOrthonormal(long l, long m, double x, Phase phase) {
        return Native.run(a -> {
            MemorySegment out = a.allocate(8, 8);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("assoc_legendre_p_orthonormal", "i", "lldipp").invokeExact(l, m, x, phase.code(), out, err), err);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        });
    }

    /**
     * Value of the orthonormal associated Legendre function and its derivative in theta.
     *
     * @param l the degree, 0 or more
     * @param m the order, 0 to l
     * @param theta the polar angle in radians
     * @param phase the sign convention
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    public static Derivative assocLegendrePOrthonormalWithDtheta(long l, long m, double theta, Phase phase) {
        return Native.run(a -> {
            MemorySegment v = a.allocate(8, 8);
            MemorySegment d = a.allocate(8, 8);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("assoc_legendre_p_orthonormal_with_dtheta", "i", "lldippp").invokeExact(l, m, theta, phase.code(), v, d, err), err);
            return new Derivative(v.get(ValueLayout.JAVA_DOUBLE, 0), d.get(ValueLayout.JAVA_DOUBLE, 0));
        });
    }

    /**
     * Table of the orthonormal associated Legendre function for degrees 0 to lmax. The item (l, m) is at index l*(l+1)/2+m.
     *
     * @param lmax the largest degree, 0 or more
     * @param x the point x = cos(theta), -1 to 1
     * @param phase the sign convention
     * @return an array of (lmax+1)(lmax+2)/2 values
     * @throws OrthopolyException when the library rejects the input
     */
    public static double[] assocLegendrePOrthonormalAll(int lmax, double x, Phase phase) {
        return Native.run(a -> {
            long lm = Native.size(lmax, "lmax");
            long len = (lm + 1) * (lm + 2) / 2;
            MemorySegment out = a.allocate(8L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("assoc_legendre_p_orthonormal_all", "i", "ldiplp").invokeExact(lm, x, phase.code(), out, len, err), err);
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        });
    }

    /**
     * Value of the Schmidt semi-normalised associated Legendre function of degree l and order m.
     *
     * @param l the degree, 0 or more
     * @param m the order, 0 to l
     * @param x the point x = cos(theta), -1 to 1
     * @param phase the sign convention
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    public static double assocLegendrePSchmidt(long l, long m, double x, Phase phase) {
        return Native.run(a -> {
            MemorySegment out = a.allocate(8, 8);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("assoc_legendre_p_schmidt", "i", "lldipp").invokeExact(l, m, x, phase.code(), out, err), err);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        });
    }

    /**
     * Value of the Schmidt semi-normalised associated Legendre function and its derivative in theta.
     *
     * @param l the degree, 0 or more
     * @param m the order, 0 to l
     * @param theta the polar angle in radians
     * @param phase the sign convention
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    public static Derivative assocLegendrePSchmidtWithDtheta(long l, long m, double theta, Phase phase) {
        return Native.run(a -> {
            MemorySegment v = a.allocate(8, 8);
            MemorySegment d = a.allocate(8, 8);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("assoc_legendre_p_schmidt_with_dtheta", "i", "lldippp").invokeExact(l, m, theta, phase.code(), v, d, err), err);
            return new Derivative(v.get(ValueLayout.JAVA_DOUBLE, 0), d.get(ValueLayout.JAVA_DOUBLE, 0));
        });
    }

    /**
     * Table of the Schmidt semi-normalised associated Legendre function for degrees 0 to lmax. The item (l, m) is at index l*(l+1)/2+m.
     *
     * @param lmax the largest degree, 0 or more
     * @param x the point x = cos(theta), -1 to 1
     * @param phase the sign convention
     * @return an array of (lmax+1)(lmax+2)/2 values
     * @throws OrthopolyException when the library rejects the input
     */
    public static double[] assocLegendrePSchmidtAll(int lmax, double x, Phase phase) {
        return Native.run(a -> {
            long lm = Native.size(lmax, "lmax");
            long len = (lm + 1) * (lm + 2) / 2;
            MemorySegment out = a.allocate(8L * Math.max(len, 1), 8);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("assoc_legendre_p_schmidt_all", "i", "ldiplp").invokeExact(lm, x, phase.code(), out, len, err), err);
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        });
    }

    /**
     * Complex spherical harmonic of degree l and order m.
     *
     * @param l the degree, 0 or more
     * @param m the order, -l to l
     * @param theta the polar angle in radians
     * @param phi the azimuth in radians
     * @param phase the sign convention
     * @return the real and imaginary parts
     * @throws OrthopolyException when the library rejects the input
     */
    public static Spherical complexSphericalHarmonic(long l, long m, double theta, double phi, Phase phase) {
        return Native.run(a -> {
            MemorySegment re = a.allocate(8, 8);
            MemorySegment im = a.allocate(8, 8);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("complex_spherical_harmonic", "i", "llddippp").invokeExact(l, m, theta, phi, phase.code(), re, im, err), err);
            return new Spherical(re.get(ValueLayout.JAVA_DOUBLE, 0), im.get(ValueLayout.JAVA_DOUBLE, 0));
        });
    }

    /**
     * Real spherical harmonic of degree l and order m.
     *
     * @param l the degree, 0 or more
     * @param m the order, -l to l
     * @param theta the polar angle in radians
     * @param phi the azimuth in radians
     * @param phase the sign convention
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    public static double realSphericalHarmonic(long l, long m, double theta, double phi, Phase phase) {
        return Native.run(a -> {
            MemorySegment out = a.allocate(8, 8);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("real_spherical_harmonic", "i", "llddipp").invokeExact(l, m, theta, phi, phase.code(), out, err), err);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        });
    }

    /**
     * Radial Zernike polynomial R(n, m) at rho.
     *
     * @param n the radial degree, 0 or more
     * @param m the azimuthal order, |m| at most n with n - |m| even
     * @param rho the radius, 0 to 1
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    public static double zernikeRadial(long n, long m, double rho) {
        return Native.run(a -> {
            MemorySegment out = a.allocate(8, 8);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("zernike_radial", "i", "lldpp").invokeExact(n, m, rho, out, err), err);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        });
    }

    /**
     * Radial Zernike polynomial and its derivative in rho.
     *
     * @param n the radial degree, 0 or more
     * @param m the azimuthal order, |m| at most n with n - |m| even
     * @param rho the radius, 0 to 1
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    public static Derivative zernikeRadialWithDerivative(long n, long m, double rho) {
        return Native.run(a -> {
            MemorySegment v = a.allocate(8, 8);
            MemorySegment d = a.allocate(8, 8);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("zernike_radial_with_derivative", "i", "lldppp").invokeExact(n, m, rho, v, d, err), err);
            return new Derivative(v.get(ValueLayout.JAVA_DOUBLE, 0), d.get(ValueLayout.JAVA_DOUBLE, 0));
        });
    }

    /**
     * Zernike polynomial at the polar point (rho, theta).
     *
     * @param n the radial degree, 0 or more
     * @param m the azimuthal order, |m| at most n with n - |m| even
     * @param rho the radius, 0 to 1
     * @param theta the angle in radians
     * @param norm the normalisation
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    public static double zernike(long n, long m, double rho, double theta, ZernikeNorm norm) {
        return Native.run(a -> {
            MemorySegment out = a.allocate(8, 8);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("zernike", "i", "llddipp").invokeExact(n, m, rho, theta, norm.code(), out, err), err);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        });
    }

    /**
     * Zernike polynomial and its Cartesian gradient at (x, y).
     *
     * @param n the radial degree, 0 or more
     * @param m the azimuthal order, |m| at most n with n - |m| even
     * @param x the x coordinate, inside the unit disc
     * @param y the y coordinate, inside the unit disc
     * @param norm the normalisation
     * @return the value and the gradient
     * @throws OrthopolyException when the library rejects the input
     */
    public static Gradient zernikeWithGradient(long n, long m, double x, double y, ZernikeNorm norm) {
        return Native.run(a -> {
            MemorySegment v = a.allocate(8, 8);
            MemorySegment dx = a.allocate(8, 8);
            MemorySegment dy = a.allocate(8, 8);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("zernike_with_gradient", "i", "llddipppp").invokeExact(n, m, x, y, norm.code(), v, dx, dy, err), err);
            return new Gradient(v.get(ValueLayout.JAVA_DOUBLE, 0), dx.get(ValueLayout.JAVA_DOUBLE, 0), dy.get(ValueLayout.JAVA_DOUBLE, 0));
        });
    }

    /**
     * Wavefront sum of the Zernike terms at the polar point (rho, theta).
     *
     * @param coeffs the coefficients, from index 0
     * @param order the index order
     * @param norm the normalisation
     * @param rho the radius, 0 to 1
     * @param theta the angle in radians
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    public static double zernikeWavefront(double[] coeffs, ZernikeOrder order, ZernikeNorm norm, double rho, double theta) {
        return Native.run(a -> {
            MemorySegment cf = a.allocateFrom(ValueLayout.JAVA_DOUBLE, coeffs);
            MemorySegment out = a.allocate(8, 8);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("zernike_wavefront", "i", "pliiddpp").invokeExact(cf, (long) coeffs.length, order.code(), norm.code(), rho, theta, out, err), err);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        });
    }

    /**
     * Wavefront sum and its Cartesian gradient at (x, y).
     *
     * @param coeffs the coefficients, from index 0
     * @param order the index order
     * @param norm the normalisation
     * @param x the x coordinate
     * @param y the y coordinate
     * @return the value and the gradient
     * @throws OrthopolyException when the library rejects the input
     */
    public static Gradient zernikeWavefrontWithGradient(double[] coeffs, ZernikeOrder order, ZernikeNorm norm, double x, double y) {
        return Native.run(a -> {
            MemorySegment cf = a.allocateFrom(ValueLayout.JAVA_DOUBLE, coeffs);
            MemorySegment v = a.allocate(8, 8);
            MemorySegment dx = a.allocate(8, 8);
            MemorySegment dy = a.allocate(8, 8);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("zernike_wavefront_with_gradient", "i", "pliiddpppp").invokeExact(cf, (long) coeffs.length, order.code(), norm.code(), x, y, v, dx, dy, err), err);
            return new Gradient(v.get(ValueLayout.JAVA_DOUBLE, 0), dx.get(ValueLayout.JAVA_DOUBLE, 0), dy.get(ValueLayout.JAVA_DOUBLE, 0));
        });
    }

    /**
     * Least-squares fit of ncoeffs Zernike coefficients to values at the points (xs, ys).
     *
     * @param order the index order
     * @param norm the normalisation
     * @param xs the x coordinates
     * @param ys the y coordinates
     * @param values the values at the points
     * @param ncoeffs the number of coefficients, 1 or more
     * @return an array of ncoeffs coefficients
     * @throws OrthopolyException when the library rejects the input
     */
    public static double[] zernikeFit(ZernikeOrder order, ZernikeNorm norm, double[] xs, double[] ys, double[] values, int ncoeffs) {
        return Native.run(a -> {
            Native.same(ys.length, xs.length, "ys");
            Native.same(values.length, xs.length, "values");
            long nc = Native.size(ncoeffs, "ncoeffs");
            long nw = (nc + 1) * (nc + 1);
            MemorySegment px = a.allocateFrom(ValueLayout.JAVA_DOUBLE, xs);
            MemorySegment py = a.allocateFrom(ValueLayout.JAVA_DOUBLE, ys);
            MemorySegment pv = a.allocateFrom(ValueLayout.JAVA_DOUBLE, values);
            MemorySegment pc = a.allocate(8L * Math.max(nc, 1), 8);
            MemorySegment pw = a.allocate(8L * Math.max(nw, 1), 8);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("zernike_fit", "i", "iippplplplp").invokeExact(order.code(), norm.code(), px, py, pv, (long) values.length, pc, nc, pw, nw, err), err);
            return pc.toArray(ValueLayout.JAVA_DOUBLE);
        });
    }

    /**
     * Rms wavefront error of the coefficients, piston left out.
     *
     * @param coeffs the coefficients, from index 0
     * @param order the index order
     * @param norm the normalisation
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    public static double zernikeRms(double[] coeffs, ZernikeOrder order, ZernikeNorm norm) {
        return Native.run(a -> {
            MemorySegment cf = a.allocateFrom(ValueLayout.JAVA_DOUBLE, coeffs);
            MemorySegment out = a.allocate(8, 8);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("zernike_rms", "i", "pliipp").invokeExact(cf, (long) coeffs.length, order.code(), norm.code(), out, err), err);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        });
    }

    /**
     * Rms wavefront error of the coefficients, piston kept.
     *
     * @param coeffs the coefficients, from index 0
     * @param order the index order
     * @param norm the normalisation
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    public static double zernikeRmsTotal(double[] coeffs, ZernikeOrder order, ZernikeNorm norm) {
        return Native.run(a -> {
            MemorySegment cf = a.allocateFrom(ValueLayout.JAVA_DOUBLE, coeffs);
            MemorySegment out = a.allocate(8, 8);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("zernike_rms_total", "i", "pliipp").invokeExact(cf, (long) coeffs.length, order.code(), norm.code(), out, err), err);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        });
    }

    /**
     * Value of the associated Legendre function of degree l and order m.
     *
     * @param l the degree, 0 or more
     * @param m the order, 0 to l
     * @param x the point x = cos(theta), -1 to 1
     * @param phase the sign convention
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    public static float assocLegendreP(long l, long m, float x, Phase phase) {
        return Native.run(a -> {
            MemorySegment out = a.allocate(4, 4);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("assoc_legendre_p_f32", "i", "llfipp").invokeExact(l, m, x, phase.code(), out, err), err);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        });
    }

    /**
     * Value of the associated Legendre function and its derivative in theta.
     *
     * @param l the degree, 0 or more
     * @param m the order, 0 to l
     * @param theta the polar angle in radians
     * @param phase the sign convention
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    public static DerivativeF32 assocLegendrePWithDtheta(long l, long m, float theta, Phase phase) {
        return Native.run(a -> {
            MemorySegment v = a.allocate(4, 4);
            MemorySegment d = a.allocate(4, 4);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("assoc_legendre_p_with_dtheta_f32", "i", "llfippp").invokeExact(l, m, theta, phase.code(), v, d, err), err);
            return new DerivativeF32(v.get(ValueLayout.JAVA_FLOAT, 0), d.get(ValueLayout.JAVA_FLOAT, 0));
        });
    }

    /**
     * Table of the associated Legendre function for degrees 0 to lmax. The item (l, m) is at index l*(l+1)/2+m.
     *
     * @param lmax the largest degree, 0 or more
     * @param x the point x = cos(theta), -1 to 1
     * @param phase the sign convention
     * @return an array of (lmax+1)(lmax+2)/2 values
     * @throws OrthopolyException when the library rejects the input
     */
    public static float[] assocLegendrePAll(int lmax, float x, Phase phase) {
        return Native.run(a -> {
            long lm = Native.size(lmax, "lmax");
            long len = (lm + 1) * (lm + 2) / 2;
            MemorySegment out = a.allocate(4L * Math.max(len, 1), 4);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("assoc_legendre_p_all_f32", "i", "lfiplp").invokeExact(lm, x, phase.code(), out, len, err), err);
            return out.toArray(ValueLayout.JAVA_FLOAT);
        });
    }

    /**
     * Value of the orthonormal associated Legendre function of degree l and order m.
     *
     * @param l the degree, 0 or more
     * @param m the order, 0 to l
     * @param x the point x = cos(theta), -1 to 1
     * @param phase the sign convention
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    public static float assocLegendrePOrthonormal(long l, long m, float x, Phase phase) {
        return Native.run(a -> {
            MemorySegment out = a.allocate(4, 4);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("assoc_legendre_p_orthonormal_f32", "i", "llfipp").invokeExact(l, m, x, phase.code(), out, err), err);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        });
    }

    /**
     * Value of the orthonormal associated Legendre function and its derivative in theta.
     *
     * @param l the degree, 0 or more
     * @param m the order, 0 to l
     * @param theta the polar angle in radians
     * @param phase the sign convention
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    public static DerivativeF32 assocLegendrePOrthonormalWithDtheta(long l, long m, float theta, Phase phase) {
        return Native.run(a -> {
            MemorySegment v = a.allocate(4, 4);
            MemorySegment d = a.allocate(4, 4);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("assoc_legendre_p_orthonormal_with_dtheta_f32", "i", "llfippp").invokeExact(l, m, theta, phase.code(), v, d, err), err);
            return new DerivativeF32(v.get(ValueLayout.JAVA_FLOAT, 0), d.get(ValueLayout.JAVA_FLOAT, 0));
        });
    }

    /**
     * Table of the orthonormal associated Legendre function for degrees 0 to lmax. The item (l, m) is at index l*(l+1)/2+m.
     *
     * @param lmax the largest degree, 0 or more
     * @param x the point x = cos(theta), -1 to 1
     * @param phase the sign convention
     * @return an array of (lmax+1)(lmax+2)/2 values
     * @throws OrthopolyException when the library rejects the input
     */
    public static float[] assocLegendrePOrthonormalAll(int lmax, float x, Phase phase) {
        return Native.run(a -> {
            long lm = Native.size(lmax, "lmax");
            long len = (lm + 1) * (lm + 2) / 2;
            MemorySegment out = a.allocate(4L * Math.max(len, 1), 4);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("assoc_legendre_p_orthonormal_all_f32", "i", "lfiplp").invokeExact(lm, x, phase.code(), out, len, err), err);
            return out.toArray(ValueLayout.JAVA_FLOAT);
        });
    }

    /**
     * Value of the Schmidt semi-normalised associated Legendre function of degree l and order m.
     *
     * @param l the degree, 0 or more
     * @param m the order, 0 to l
     * @param x the point x = cos(theta), -1 to 1
     * @param phase the sign convention
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    public static float assocLegendrePSchmidt(long l, long m, float x, Phase phase) {
        return Native.run(a -> {
            MemorySegment out = a.allocate(4, 4);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("assoc_legendre_p_schmidt_f32", "i", "llfipp").invokeExact(l, m, x, phase.code(), out, err), err);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        });
    }

    /**
     * Value of the Schmidt semi-normalised associated Legendre function and its derivative in theta.
     *
     * @param l the degree, 0 or more
     * @param m the order, 0 to l
     * @param theta the polar angle in radians
     * @param phase the sign convention
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    public static DerivativeF32 assocLegendrePSchmidtWithDtheta(long l, long m, float theta, Phase phase) {
        return Native.run(a -> {
            MemorySegment v = a.allocate(4, 4);
            MemorySegment d = a.allocate(4, 4);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("assoc_legendre_p_schmidt_with_dtheta_f32", "i", "llfippp").invokeExact(l, m, theta, phase.code(), v, d, err), err);
            return new DerivativeF32(v.get(ValueLayout.JAVA_FLOAT, 0), d.get(ValueLayout.JAVA_FLOAT, 0));
        });
    }

    /**
     * Table of the Schmidt semi-normalised associated Legendre function for degrees 0 to lmax. The item (l, m) is at index l*(l+1)/2+m.
     *
     * @param lmax the largest degree, 0 or more
     * @param x the point x = cos(theta), -1 to 1
     * @param phase the sign convention
     * @return an array of (lmax+1)(lmax+2)/2 values
     * @throws OrthopolyException when the library rejects the input
     */
    public static float[] assocLegendrePSchmidtAll(int lmax, float x, Phase phase) {
        return Native.run(a -> {
            long lm = Native.size(lmax, "lmax");
            long len = (lm + 1) * (lm + 2) / 2;
            MemorySegment out = a.allocate(4L * Math.max(len, 1), 4);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("assoc_legendre_p_schmidt_all_f32", "i", "lfiplp").invokeExact(lm, x, phase.code(), out, len, err), err);
            return out.toArray(ValueLayout.JAVA_FLOAT);
        });
    }

    /**
     * Complex spherical harmonic of degree l and order m.
     *
     * @param l the degree, 0 or more
     * @param m the order, -l to l
     * @param theta the polar angle in radians
     * @param phi the azimuth in radians
     * @param phase the sign convention
     * @return the real and imaginary parts
     * @throws OrthopolyException when the library rejects the input
     */
    public static SphericalF32 complexSphericalHarmonic(long l, long m, float theta, float phi, Phase phase) {
        return Native.run(a -> {
            MemorySegment re = a.allocate(4, 4);
            MemorySegment im = a.allocate(4, 4);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("complex_spherical_harmonic_f32", "i", "llffippp").invokeExact(l, m, theta, phi, phase.code(), re, im, err), err);
            return new SphericalF32(re.get(ValueLayout.JAVA_FLOAT, 0), im.get(ValueLayout.JAVA_FLOAT, 0));
        });
    }

    /**
     * Real spherical harmonic of degree l and order m.
     *
     * @param l the degree, 0 or more
     * @param m the order, -l to l
     * @param theta the polar angle in radians
     * @param phi the azimuth in radians
     * @param phase the sign convention
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    public static float realSphericalHarmonic(long l, long m, float theta, float phi, Phase phase) {
        return Native.run(a -> {
            MemorySegment out = a.allocate(4, 4);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("real_spherical_harmonic_f32", "i", "llffipp").invokeExact(l, m, theta, phi, phase.code(), out, err), err);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        });
    }

    /**
     * Radial Zernike polynomial R(n, m) at rho.
     *
     * @param n the radial degree, 0 or more
     * @param m the azimuthal order, |m| at most n with n - |m| even
     * @param rho the radius, 0 to 1
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    public static float zernikeRadial(long n, long m, float rho) {
        return Native.run(a -> {
            MemorySegment out = a.allocate(4, 4);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("zernike_radial_f32", "i", "llfpp").invokeExact(n, m, rho, out, err), err);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        });
    }

    /**
     * Radial Zernike polynomial and its derivative in rho.
     *
     * @param n the radial degree, 0 or more
     * @param m the azimuthal order, |m| at most n with n - |m| even
     * @param rho the radius, 0 to 1
     * @return the value and the derivative
     * @throws OrthopolyException when the library rejects the input
     */
    public static DerivativeF32 zernikeRadialWithDerivative(long n, long m, float rho) {
        return Native.run(a -> {
            MemorySegment v = a.allocate(4, 4);
            MemorySegment d = a.allocate(4, 4);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("zernike_radial_with_derivative_f32", "i", "llfppp").invokeExact(n, m, rho, v, d, err), err);
            return new DerivativeF32(v.get(ValueLayout.JAVA_FLOAT, 0), d.get(ValueLayout.JAVA_FLOAT, 0));
        });
    }

    /**
     * Zernike polynomial at the polar point (rho, theta).
     *
     * @param n the radial degree, 0 or more
     * @param m the azimuthal order, |m| at most n with n - |m| even
     * @param rho the radius, 0 to 1
     * @param theta the angle in radians
     * @param norm the normalisation
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    public static float zernike(long n, long m, float rho, float theta, ZernikeNorm norm) {
        return Native.run(a -> {
            MemorySegment out = a.allocate(4, 4);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("zernike_f32", "i", "llffipp").invokeExact(n, m, rho, theta, norm.code(), out, err), err);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        });
    }

    /**
     * Zernike polynomial and its Cartesian gradient at (x, y).
     *
     * @param n the radial degree, 0 or more
     * @param m the azimuthal order, |m| at most n with n - |m| even
     * @param x the x coordinate, inside the unit disc
     * @param y the y coordinate, inside the unit disc
     * @param norm the normalisation
     * @return the value and the gradient
     * @throws OrthopolyException when the library rejects the input
     */
    public static GradientF32 zernikeWithGradient(long n, long m, float x, float y, ZernikeNorm norm) {
        return Native.run(a -> {
            MemorySegment v = a.allocate(4, 4);
            MemorySegment dx = a.allocate(4, 4);
            MemorySegment dy = a.allocate(4, 4);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("zernike_with_gradient_f32", "i", "llffipppp").invokeExact(n, m, x, y, norm.code(), v, dx, dy, err), err);
            return new GradientF32(v.get(ValueLayout.JAVA_FLOAT, 0), dx.get(ValueLayout.JAVA_FLOAT, 0), dy.get(ValueLayout.JAVA_FLOAT, 0));
        });
    }

    /**
     * Wavefront sum of the Zernike terms at the polar point (rho, theta).
     *
     * @param coeffs the coefficients, from index 0
     * @param order the index order
     * @param norm the normalisation
     * @param rho the radius, 0 to 1
     * @param theta the angle in radians
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    public static float zernikeWavefront(float[] coeffs, ZernikeOrder order, ZernikeNorm norm, float rho, float theta) {
        return Native.run(a -> {
            MemorySegment cf = a.allocateFrom(ValueLayout.JAVA_FLOAT, coeffs);
            MemorySegment out = a.allocate(4, 4);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("zernike_wavefront_f32", "i", "pliiffpp").invokeExact(cf, (long) coeffs.length, order.code(), norm.code(), rho, theta, out, err), err);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        });
    }

    /**
     * Wavefront sum and its Cartesian gradient at (x, y).
     *
     * @param coeffs the coefficients, from index 0
     * @param order the index order
     * @param norm the normalisation
     * @param x the x coordinate
     * @param y the y coordinate
     * @return the value and the gradient
     * @throws OrthopolyException when the library rejects the input
     */
    public static GradientF32 zernikeWavefrontWithGradient(float[] coeffs, ZernikeOrder order, ZernikeNorm norm, float x, float y) {
        return Native.run(a -> {
            MemorySegment cf = a.allocateFrom(ValueLayout.JAVA_FLOAT, coeffs);
            MemorySegment v = a.allocate(4, 4);
            MemorySegment dx = a.allocate(4, 4);
            MemorySegment dy = a.allocate(4, 4);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("zernike_wavefront_with_gradient_f32", "i", "pliiffpppp").invokeExact(cf, (long) coeffs.length, order.code(), norm.code(), x, y, v, dx, dy, err), err);
            return new GradientF32(v.get(ValueLayout.JAVA_FLOAT, 0), dx.get(ValueLayout.JAVA_FLOAT, 0), dy.get(ValueLayout.JAVA_FLOAT, 0));
        });
    }

    /**
     * Least-squares fit of ncoeffs Zernike coefficients to values at the points (xs, ys).
     *
     * @param order the index order
     * @param norm the normalisation
     * @param xs the x coordinates
     * @param ys the y coordinates
     * @param values the values at the points
     * @param ncoeffs the number of coefficients, 1 or more
     * @return an array of ncoeffs coefficients
     * @throws OrthopolyException when the library rejects the input
     */
    public static float[] zernikeFit(ZernikeOrder order, ZernikeNorm norm, float[] xs, float[] ys, float[] values, int ncoeffs) {
        return Native.run(a -> {
            Native.same(ys.length, xs.length, "ys");
            Native.same(values.length, xs.length, "values");
            long nc = Native.size(ncoeffs, "ncoeffs");
            long nw = (nc + 1) * (nc + 1);
            MemorySegment px = a.allocateFrom(ValueLayout.JAVA_FLOAT, xs);
            MemorySegment py = a.allocateFrom(ValueLayout.JAVA_FLOAT, ys);
            MemorySegment pv = a.allocateFrom(ValueLayout.JAVA_FLOAT, values);
            MemorySegment pc = a.allocate(4L * Math.max(nc, 1), 4);
            MemorySegment pw = a.allocate(4L * Math.max(nw, 1), 4);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("zernike_fit_f32", "i", "iippplplplp").invokeExact(order.code(), norm.code(), px, py, pv, (long) values.length, pc, nc, pw, nw, err), err);
            return pc.toArray(ValueLayout.JAVA_FLOAT);
        });
    }

    /**
     * Rms wavefront error of the coefficients, piston left out.
     *
     * @param coeffs the coefficients, from index 0
     * @param order the index order
     * @param norm the normalisation
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    public static float zernikeRms(float[] coeffs, ZernikeOrder order, ZernikeNorm norm) {
        return Native.run(a -> {
            MemorySegment cf = a.allocateFrom(ValueLayout.JAVA_FLOAT, coeffs);
            MemorySegment out = a.allocate(4, 4);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("zernike_rms_f32", "i", "pliipp").invokeExact(cf, (long) coeffs.length, order.code(), norm.code(), out, err), err);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        });
    }

    /**
     * Rms wavefront error of the coefficients, piston kept.
     *
     * @param coeffs the coefficients, from index 0
     * @param order the index order
     * @param norm the normalisation
     * @return the value
     * @throws OrthopolyException when the library rejects the input
     */
    public static float zernikeRmsTotal(float[] coeffs, ZernikeOrder order, ZernikeNorm norm) {
        return Native.run(a -> {
            MemorySegment cf = a.allocateFrom(ValueLayout.JAVA_FLOAT, coeffs);
            MemorySegment out = a.allocate(4, 4);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("zernike_rms_total_f32", "i", "pliipp").invokeExact(cf, (long) coeffs.length, order.code(), norm.code(), out, err), err);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        });
    }

    /**
     * Length of the work buffer of the fit, (ncoeffs + 1)^2.
     *
     * @param ncoeffs the number of coefficients
     * @return the length
     * @throws OrthopolyException when the library rejects the input
     */
    public static long zernikeFitWorkLen(long ncoeffs) {
        return Native.run(a -> {
            return (long) Native.fn("zernike_fit_work_len", "l", "l").invokeExact(ncoeffs);
        });
    }

    /**
     * Converts the Osa index j to (n, m).
     *
     * @param j the index, 0 or more for Osa, 1 or more for Noll
     * @return n and m
     * @throws OrthopolyException when the library rejects the input
     */
    public static ZernikeIndex zernikeOsaToNm(long j) {
        return Native.run(a -> {
            MemorySegment n = a.allocate(8, 8);
            MemorySegment m = a.allocate(8, 8);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("zernike_osa_to_nm", "i", "lppp").invokeExact(j, n, m, err), err);
            return new ZernikeIndex(n.get(ValueLayout.JAVA_LONG, 0), m.get(ValueLayout.JAVA_LONG, 0));
        });
    }

    /**
     * Converts the Noll index j to (n, m).
     *
     * @param j the index, 0 or more for Osa, 1 or more for Noll
     * @return n and m
     * @throws OrthopolyException when the library rejects the input
     */
    public static ZernikeIndex zernikeNollToNm(long j) {
        return Native.run(a -> {
            MemorySegment n = a.allocate(8, 8);
            MemorySegment m = a.allocate(8, 8);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("zernike_noll_to_nm", "i", "lppp").invokeExact(j, n, m, err), err);
            return new ZernikeIndex(n.get(ValueLayout.JAVA_LONG, 0), m.get(ValueLayout.JAVA_LONG, 0));
        });
    }

    /**
     * Converts (n, m) to the Osa index j.
     *
     * @param n the radial degree, 0 or more
     * @param m the azimuthal order
     * @return the index j
     * @throws OrthopolyException when the library rejects the input
     */
    public static long zernikeNmToOsa(long n, long m) {
        return Native.run(a -> {
            MemorySegment j = a.allocate(8, 8);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("zernike_nm_to_osa", "i", "llpp").invokeExact(n, m, j, err), err);
            return j.get(ValueLayout.JAVA_LONG, 0);
        });
    }

    /**
     * Converts (n, m) to the Noll index j.
     *
     * @param n the radial degree, 0 or more
     * @param m the azimuthal order
     * @return the index j
     * @throws OrthopolyException when the library rejects the input
     */
    public static long zernikeNmToNoll(long n, long m) {
        return Native.run(a -> {
            MemorySegment j = a.allocate(8, 8);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn("zernike_nm_to_noll", "i", "llpp").invokeExact(n, m, j, err), err);
            return j.get(ValueLayout.JAVA_LONG, 0);
        });
    }
}
