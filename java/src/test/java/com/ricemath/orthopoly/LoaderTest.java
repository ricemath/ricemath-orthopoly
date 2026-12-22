package com.ricemath.orthopoly;

/**
 * Given a platform that the jar does not hold, when the loader runs, then the error names the platform
 * and the property; given the names of the JVM, then the platform names are the jar folder names.
 * Run: java LoaderTest
 */
public final class LoaderTest {
    private LoaderTest() {
    }

    private static void check(boolean ok, String what) {
        if (!ok) {
            System.out.println("FAIL " + what);
            System.exit(1);
        }
    }

    /**
     * Runs the checks.
     *
     * @param argv not used
     */
    public static void main(String[] argv) {
        check(Native.platform("Linux", "amd64").equals("linux-x86_64"), "linux amd64");
        check(Native.platform("Linux", "aarch64").equals("linux-aarch64"), "linux aarch64");
        check(Native.platform("Mac OS X", "x86_64").equals("macos-x86_64"), "macos x86_64");
        check(Native.platform("Mac OS X", "aarch64").equals("macos-aarch64"), "macos aarch64");
        check(Native.platform("Windows 11", "amd64").equals("windows-x86_64"), "windows amd64");
        check(!Native.jarHolds("plan9-riscv64"), "no such platform in the jar");
        try {
            Native.extract("plan9-riscv64");
            check(false, "missing platform must throw");
        } catch (UnsatisfiedLinkError e) {
            String m = e.getMessage();
            check(m.contains("plan9-riscv64"), "message names the platform: " + m);
            check(m.contains("ricemath.orthopoly.lib"), "message names the property: " + m);
        }
        System.out.println("LoaderTest ok");
    }
}
