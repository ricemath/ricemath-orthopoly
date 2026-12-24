package com.ricemath.orthopoly;

/**
 * A measured number: a value and its standard uncertainty.
 *
 * @param value the value
 * @param stdDev the standard deviation, finite and not negative (0 means exact)
 */
public record Measured(double value, double stdDev) {
    /**
     * Makes a measured number.
     *
     * @param value the value
     * @param stdDev the standard deviation, finite and not negative
     * @throws OrthopolyException with kind {@link ErrorKind#BAD_STD_DEV} and field {@code std_dev}
     *     when the standard deviation is negative, infinite or NaN
     */
    public Measured {
        if (!(stdDev >= 0.0) || Double.isInfinite(stdDev)) {
            throw new OrthopolyException(ErrorKind.BAD_STD_DEV, 0, 0, "std_dev",
                "the standard deviation must be finite and not negative");
        }
    }

    /**
     * Makes an exact number: its standard deviation is 0.
     *
     * @param x the value
     * @return the exact number
     */
    public static Measured exact(double x) {
        return new Measured(x, 0.0);
    }

    /**
     * Gives the values of an array of measured numbers.
     *
     * @param inputs the numbers
     * @return the values, in order
     */
    public static double[] values(Measured... inputs) {
        double[] out = new double[inputs.length];
        for (int i = 0; i < out.length; i++) {
            out[i] = inputs[i].value();
        }
        return out;
    }

    /**
     * Gives the standard deviations of an array of measured numbers.
     *
     * @param inputs the numbers
     * @return the standard deviations, in order
     */
    public static double[] stdDevs(Measured... inputs) {
        double[] out = new double[inputs.length];
        for (int i = 0; i < out.length; i++) {
            out[i] = inputs[i].stdDev();
        }
        return out;
    }
}
