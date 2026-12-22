package com.ricemath.orthopoly;

import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * Given each function of the C header, when this test runs, then the function has a Java method,
 * or it is named with a reason in the README. Run: java CoverageTest header.h README.md
 */
public final class CoverageTest {
    private CoverageTest() {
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

    /**
     * Runs the check.
     *
     * @param argv the header path and the README path
     * @throws Exception when a file cannot be read
     */
    public static void main(String[] argv) throws Exception {
        String header = Files.readString(Path.of(argv[0]));
        String readme = Files.readString(Path.of(argv[1]));
        Matcher m = Pattern.compile("^(?:int32_t|size_t|const char \\*)\\s*rm_orthopoly_([a-z0-9_]+)\\(",
            Pattern.MULTILINE).matcher(header);
        List<String> missing = new ArrayList<>();
        int count = 0;
        while (m.find()) {
            count++;
            String c = m.group(1);
            boolean single = c.endsWith("_f32");
            String base = single ? c.substring(0, c.length() - 4) : c;
            boolean found = false;
            for (Method method : Orthopoly.class.getMethods()) {
                if (!(method.getName().equals(camel(base)) || (single && method.getName().equals(camel(base) + "F32")))) {
                    continue;
                }
                boolean hasFloat = false;
                for (Class<?> p : method.getParameterTypes()) {
                    hasFloat |= p == float.class || p == float[].class;
                }
                found |= !single || hasFloat || method.getName().endsWith("F32");
            }
            boolean named = readme.contains("`rm_orthopoly_" + c + "`");
            if (!found && !named) {
                missing.add(c);
            }
            if (found && !readme.contains("### " + camel(base))) {
                missing.add(c + " (no section in README)");
            }
        }
        System.out.println("coverage: " + count + " functions, " + missing.size() + " missing " + missing);
        if (count < 100 || !missing.isEmpty()) {
            System.exit(1);
        }
    }
}
