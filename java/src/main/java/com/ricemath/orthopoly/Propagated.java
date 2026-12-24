package com.ricemath.orthopoly;

import java.util.List;

/**
 * One output of a propagation: the nominal value, the standard deviation, the gradient with
 * respect to the inputs, the warnings and the availability. When the output is not available,
 * {@link #isAvailable()} gives false and every other reader throws {@link OrthopolyException}
 * with the reason of the library.
 */
public final class Propagated {
    /**
     * A warning of the library about one input.
     *
     * @param input the 1-based index of the input, or 0 when no input is named
     * @param name the name of the input, or of the output when no input is named
     * @param text the text of the library
     */
    public record Warning(int input, String name, String text) {
    }

    private final double value;
    private final double stdDev;
    private final double[] gradient;
    private final List<Warning> warnings;
    private final OrthopolyException failure;

    private Propagated(double value, double stdDev, double[] gradient, List<Warning> warnings,
        OrthopolyException failure) {
        this.value = value;
        this.stdDev = stdDev;
        this.gradient = gradient;
        this.warnings = warnings;
        this.failure = failure;
    }

    /**
     * Converts the native fields of one output. The low 8 bits of the note are the kind (0 none,
     * 1 near limit, 2 unavailable); the higher bits are the 1-based input index.
     */
    static Propagated fromNative(double value, double stdDev, double[] gradient, int note, String text,
        String[] inputs, String output) {
        int kind = note & 0xff;
        int input = note >>> 8;
        String name = input >= 1 && input <= inputs.length ? inputs[input - 1] : output;
        if (kind == 2) {
            return new Propagated(Double.NaN, Double.NaN, gradient.clone(), List.of(),
                new OrthopolyException(ErrorKind.UNAVAILABLE, input, 0, name, text));
        }
        List<Warning> warnings = kind == 0 ? List.of() : List.of(new Warning(input, name, text));
        return new Propagated(value, stdDev, gradient.clone(), warnings, null);
    }

    private void need() {
        if (failure != null) {
            throw new OrthopolyException(failure.kind(), failure.value(), failure.limit(), failure.field(),
                failure.reason());
        }
    }

    /**
     * Tells whether the output is available.
     *
     * @return false when the library gives no valid standard deviation for this output
     */
    public boolean isAvailable() {
        return failure == null;
    }

    /**
     * Gives the nominal value, bit for bit the result of the plain method.
     *
     * @return the value
     * @throws OrthopolyException when the output is not available
     */
    public double value() {
        need();
        return value;
    }

    /**
     * Gives the standard deviation of the output.
     *
     * @return the standard deviation
     * @throws OrthopolyException when the output is not available
     */
    public double stdDev() {
        need();
        return stdDev;
    }

    /**
     * Gives the gradient of the output, one slope per input, in the order of the inputs.
     *
     * @return a copy of the gradient
     * @throws OrthopolyException when the output is not available
     */
    public double[] gradient() {
        need();
        return gradient.clone();
    }

    /**
     * Gives the warnings of the library for this output.
     *
     * @return the warnings; empty when there is none
     */
    public List<Warning> warnings() {
        return warnings;
    }

    /**
     * Describes the output: value, standard deviation, gradient and warnings, or the reason it is
     * not available.
     *
     * @return the text
     */
    @Override
    public String toString() {
        if (failure != null) {
            return "Propagated[unavailable: " + failure.reason() + "]";
        }
        StringBuilder sb = new StringBuilder("Propagated[value=").append(value).append(", stdDev=")
            .append(stdDev).append(", gradient=").append(java.util.Arrays.toString(gradient));
        for (Warning w : warnings) {
            sb.append(", warning=").append(w.text()).append(" (input ").append(w.name()).append(')');
        }
        return sb.append(']').toString();
    }
}
