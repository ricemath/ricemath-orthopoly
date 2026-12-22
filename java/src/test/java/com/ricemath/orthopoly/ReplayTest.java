package com.ricemath.orthopoly;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.lang.reflect.RecordComponent;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

/**
 * Given the results of the core library (a transcript made by the gate), when each call is made
 * through the Java binding, then the result is bit for bit the same, or the same error kind.
 * Run: java ReplayTest transcript.tsv
 */
public final class ReplayTest {
    private ReplayTest() {
    }

    private static double d(String hex) {
        return hex.equals("nan") ? Double.NaN : Double.longBitsToDouble(Long.parseUnsignedLong(hex, 16));
    }

    private static float f(String hex) {
        return hex.equals("nan") ? Float.NaN : Float.intBitsToFloat((int) Long.parseLong(hex, 16));
    }

    private static String camel(String name) {
        StringBuilder sb = new StringBuilder();
        boolean up = false;
        for (char c : name.toCharArray()) {
            if (c == '_') {
                up = true;
            } else {
                sb.append(up ? Character.toUpperCase(c) : c);
                up = false;
            }
        }
        return sb.toString();
    }

    private static Family family(String name) {
        return Family.valueOf(name.toUpperCase(java.util.Locale.ROOT));
    }

    /** Turns the tokens of a row into the arguments of the Java method. */
    private static List<Object> arguments(String text, boolean single) {
        List<Object> args = new ArrayList<>();
        for (String token : text.split(" ")) {
            String body = token.substring(1);
            switch (token.charAt(0)) {
                case 'i' -> args.add(Long.parseLong(body));
                case 'x' -> args.add(single ? (Object) f(body) : (Object) d(body));
                case 'a' -> {
                    String[] parts = body.isEmpty() ? new String[0] : body.split(",");
                    if (single) {
                        float[] v = new float[parts.length];
                        for (int i = 0; i < v.length; i++) {
                            v[i] = f(parts[i]);
                        }
                        args.add(v);
                    } else {
                        double[] v = new double[parts.length];
                        for (int i = 0; i < v.length; i++) {
                            v[i] = d(parts[i]);
                        }
                        args.add(v);
                    }
                }
                default -> {
                    String[] parts = body.split(":");
                    args.add(family(parts[0]));
                    for (int i = 1; i <= 2; i++) {
                        String h = i < parts.length ? parts[i] : null;
                        if (single) {
                            args.add(h == null ? 0f : f(h));
                        } else {
                            args.add(h == null ? 0.0 : d(h));
                        }
                    }
                }
            }
        }
        return args;
    }

    private static boolean fits(Class<?> type, Object arg, boolean single) {
        if (type == long.class || type == int.class) {
            return arg instanceof Long;
        }
        if (type == double.class) {
            return arg instanceof Double;
        }
        if (type == float.class) {
            return arg instanceof Float;
        }
        return type.isInstance(arg);
    }

    private static Method find(String name, List<Object> args, boolean single) {
        for (Method m : Orthopoly.class.getMethods()) {
            if (!(m.getName().equals(name) || (single && m.getName().equals(name + "F32"))) || m.getParameterCount() != args.size()) {
                continue;
            }
            boolean floatResult = m.getReturnType() == float.class
                || m.getReturnType() == float[].class || m.getReturnType().getSimpleName().endsWith("F32");
            if (m.getReturnType() != void.class && m.getReturnType() != boolean.class
                && floatResult != single) {
                continue;
            }
            boolean ok = true;
            for (int i = 0; i < args.size(); i++) {
                Class<?> p = m.getParameterTypes()[i];
                ok &= p == double[].class ? args.get(i) instanceof double[]
                    : p == float[].class ? args.get(i) instanceof float[] : fits(p, args.get(i), single);
            }
            if (ok) {
                return m;
            }
        }
        return null;
    }

    private static String hex(Object v) {
        if (v instanceof Double x) {
            return x.isNaN() ? "nan" : String.format("%016x", Double.doubleToRawLongBits(x));
        }
        if (v instanceof Float x) {
            return x.isNaN() ? "nan" : String.format("%08x", Float.floatToRawIntBits(x));
        }
        return String.valueOf(v);
    }

    private static String array(Object v) {
        StringBuilder sb = new StringBuilder("a");
        int n = java.lang.reflect.Array.getLength(v);
        for (int i = 0; i < n; i++) {
            sb.append(i == 0 ? "" : ",").append(hex(java.lang.reflect.Array.get(v, i)));
        }
        return sb.toString();
    }

    private static String format(Object v) throws ReflectiveOperationException {
        if (v == null) {
            return "";
        }
        if (v instanceof Boolean b) {
            return b ? "i1" : "i0";
        }
        if (v.getClass().isArray()) {
            return array(v);
        }
        if (v instanceof Record r) {
            List<String> parts = new ArrayList<>();
            for (RecordComponent c : r.getClass().getRecordComponents()) {
                Object x = c.getAccessor().invoke(r);
                parts.add(x.getClass().isArray() ? array(x) : "x" + hex(x));
            }
            return String.join(" ", parts);
        }
        return "x" + hex(v);
    }

    private static ErrorKind kind(String status) {
        return ErrorKind.fromStatus(Integer.parseInt(status));
    }

    /**
     * Runs the replay.
     *
     * @param argv the path of the transcript
     * @throws Exception when the transcript cannot be read
     */
    public static void main(String[] argv) throws Exception {
        List<String> bad = new ArrayList<>();
        int done = 0;
        for (String line : Files.readAllLines(Path.of(argv[0]))) {
            String[] f = line.split("\t", -1);
            if (!f[0].equals("CALL")) {
                continue;
            }
            boolean single = f[1].equals("f32");
            List<Object> args = arguments(f[3], single);
            Method m = find(camel(f[2]), args, single);
            if (m == null) {
                bad.add("no method for " + line);
                continue;
            }
            String got;
            try {
                Object[] values = args.toArray();
                for (int i = 0; i < values.length; i++) {
                    if (m.getParameterTypes()[i] == int.class) {
                        values[i] = Math.toIntExact((Long) values[i]);
                    }
                }
                got = format(m.invoke(null, values));
                if (!f[4].equals("0")) {
                    got = "no error";
                }
            } catch (InvocationTargetException e) {
                got = e.getCause() instanceof OrthopolyException x ? "error " + x.kind() : e.getCause().toString();
                if (!f[4].equals("0") && got.equals("error " + kind(f[4]))) {
                    got = f[5];
                }
            }
            if (!got.equals(f[5])) {
                bad.add(line + " -> " + got);
            }
            done++;
        }
        for (int i = 0; i < Math.min(bad.size(), 8); i++) {
            System.out.println("MISMATCH " + bad.get(i));
        }
        System.out.println("replay: " + done + " calls, " + bad.size() + " differ");
        if (!bad.isEmpty() || done == 0) {
            System.exit(1);
        }
    }
}
