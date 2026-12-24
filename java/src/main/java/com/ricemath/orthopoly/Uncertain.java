package com.ricemath.orthopoly;

import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;

/** Calls of the C functions that end in _propagate. Not part of the public interface. */
final class Uncertain {
    private Uncertain() {
    }

    /**
     * Runs one C propagation.
     *
     * @param name the C name without the prefix, for example legendre_p_propagate
     * @param n the order
     * @param inputs the names of the inputs, in the order of the C function
     * @param outputs the names of the outputs
     * @param values the input values
     * @param stdDevs the input standard deviations
     * @param corr the correlation matrix, or null for the identity
     * @return one result for each output
     */
    static Propagated[] call(String name, long n, String[] inputs, String[] outputs, double[] values,
        double[] stdDevs, double[][] corr) {
        int count = inputs.length;
        Native.same(values.length, count, "value");
        Native.same(stdDevs.length, count, "std_dev");
        double[] flat = null;
        if (corr != null) {
            Native.same(corr.length, count, "corr");
            flat = new double[count * count];
            for (int i = 0; i < count; i++) {
                Native.same(corr[i].length, count, "corr");
                System.arraycopy(corr[i], 0, flat, i * count, count);
            }
        }
        double[] matrix = flat;
        int k = outputs.length;
        return Native.run(a -> {
            MemorySegment v = a.allocateFrom(ValueLayout.JAVA_DOUBLE, values);
            MemorySegment s = a.allocateFrom(ValueLayout.JAVA_DOUBLE, stdDevs);
            MemorySegment c = matrix == null ? MemorySegment.NULL : a.allocateFrom(ValueLayout.JAVA_DOUBLE, matrix);
            MemorySegment outValue = a.allocate(8L * k, 8);
            MemorySegment outStd = a.allocate(8L * k, 8);
            MemorySegment outNote = a.allocate(4L * k, 4);
            MemorySegment outGrad = a.allocate(8L * k * count, 8);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn(name, "i", "lpppppppp")
                .invokeExact(n, v, s, c, outValue, outStd, outNote, outGrad, err), err);
            Propagated[] result = new Propagated[k];
            for (int j = 0; j < k; j++) {
                int note = outNote.getAtIndex(ValueLayout.JAVA_INT, j);
                double[] grad = new double[count];
                for (int i = 0; i < count; i++) {
                    grad[i] = outGrad.getAtIndex(ValueLayout.JAVA_DOUBLE, (long) j * count + i);
                }
                String text = ((MemorySegment) Native.fn("note_text", "s", "i").invokeExact(note)).getString(0);
                result[j] = Propagated.fromNative(outValue.getAtIndex(ValueLayout.JAVA_DOUBLE, j),
                    outStd.getAtIndex(ValueLayout.JAVA_DOUBLE, j), grad, note, text, inputs, outputs[j]);
            }
            return result;
        });
    }

    /** Runs a function with one output. */
    static Propagated one(String name, long n, String[] inputs, double[] values, double[] stdDevs,
        double[][] corr) {
        return call(name, n, inputs, new String[] {"value"}, values, stdDevs, corr)[0];
    }

    /** Runs a function with the outputs value and derivative. */
    static PropagatedPair two(String name, long n, String[] inputs, double[] values, double[] stdDevs,
        double[][] corr) {
        Propagated[] r = call(name, n, inputs, new String[] {"value", "derivative"}, values, stdDevs, corr);
        return new PropagatedPair(r[0], r[1]);
    }

    /**
     * Runs one C propagation of the float form. Every float widens to double without loss, so the
     * results hold the exact float values of the library.
     */
    static Propagated[] callF32(String name, long n, String[] inputs, String[] outputs, float[] values,
        float[] stdDevs, float[][] corr) {
        int count = inputs.length;
        Native.same(values.length, count, "value");
        Native.same(stdDevs.length, count, "std_dev");
        float[] flat = null;
        if (corr != null) {
            Native.same(corr.length, count, "corr");
            flat = new float[count * count];
            for (int i = 0; i < count; i++) {
                Native.same(corr[i].length, count, "corr");
                System.arraycopy(corr[i], 0, flat, i * count, count);
            }
        }
        float[] matrix = flat;
        int k = outputs.length;
        return Native.run(a -> {
            MemorySegment v = a.allocateFrom(ValueLayout.JAVA_FLOAT, values);
            MemorySegment s = a.allocateFrom(ValueLayout.JAVA_FLOAT, stdDevs);
            MemorySegment c = matrix == null ? MemorySegment.NULL : a.allocateFrom(ValueLayout.JAVA_FLOAT, matrix);
            MemorySegment outValue = a.allocate(4L * k, 4);
            MemorySegment outStd = a.allocate(4L * k, 4);
            MemorySegment outNote = a.allocate(4L * k, 4);
            MemorySegment outGrad = a.allocate(4L * k * count, 4);
            MemorySegment err = Native.err(a);
            Native.check((int) Native.fn(name + "_f32", "i", "lpppppppp")
                .invokeExact(n, v, s, c, outValue, outStd, outNote, outGrad, err), err);
            Propagated[] result = new Propagated[k];
            for (int j = 0; j < k; j++) {
                int note = outNote.getAtIndex(ValueLayout.JAVA_INT, j);
                double[] grad = new double[count];
                for (int i = 0; i < count; i++) {
                    grad[i] = outGrad.getAtIndex(ValueLayout.JAVA_FLOAT, (long) j * count + i);
                }
                String text = ((MemorySegment) Native.fn("note_text", "s", "i").invokeExact(note)).getString(0);
                result[j] = Propagated.fromNative(outValue.getAtIndex(ValueLayout.JAVA_FLOAT, j),
                    outStd.getAtIndex(ValueLayout.JAVA_FLOAT, j), grad, note, text, inputs, outputs[j]);
            }
            return result;
        });
    }

    /** Runs a float function with one output. */
    static Propagated oneF32(String name, long n, String[] inputs, float[] values, float[] stdDevs,
        float[][] corr) {
        return callF32(name, n, inputs, new String[] {"value"}, values, stdDevs, corr)[0];
    }

    /** Runs a float function with the outputs value and derivative. */
    static PropagatedPair twoF32(String name, long n, String[] inputs, float[] values, float[] stdDevs,
        float[][] corr) {
        Propagated[] r = callF32(name, n, inputs, new String[] {"value", "derivative"}, values, stdDevs, corr);
        return new PropagatedPair(r[0], r[1]);
    }

    private static final System.Logger LOG = System.getLogger("com.ricemath.orthopoly");

    private static void warn(String name, Propagated... results) {
        for (Propagated r : results) {
            if (!r.warnings().isEmpty()) {
                LOG.log(System.Logger.Level.WARNING, "{0}: {1}", name, r);
                return;
            }
        }
    }

    /** Runs a function with one output from measured inputs; logs one warning when a warning is set. */
    static Propagated oneMeasured(String name, long n, String[] inputs, Measured... in) {
        Propagated r = one(name, n, inputs, Measured.values(in), Measured.stdDevs(in), null);
        r.value();
        warn(name, r);
        return r;
    }

    /** Runs a function with value and derivative from measured inputs; logs one warning when a warning is set. */
    static PropagatedPair twoMeasured(String name, long n, String[] inputs, Measured... in) {
        PropagatedPair r = two(name, n, inputs, Measured.values(in), Measured.stdDevs(in), null);
        if (!r.value().isAvailable() && !r.derivative().isAvailable()) {
            r.value().value();
        }
        warn(name, r.value(), r.derivative());
        return r;
    }
}
