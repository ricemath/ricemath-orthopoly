package com.ricemath.orthopoly;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.Locale;
import java.util.concurrent.ConcurrentHashMap;

/** Loader of the C library and helpers for the calls. Not part of the public interface. */
// FFM downcalls and library loading require native access from the caller.
@SuppressWarnings("restricted")
final class Native {
    /** Name of the system property that holds the path of the library file. */
    static final String PROPERTY = "ricemath.orthopoly.lib";
    /** Name of the environment variable that holds the path of the library file. */
    static final String ENVIRONMENT = "RICEMATH_ORTHOPOLY_LIB";
    private static final String LIBRARY = "ricemath_orthopoly_capi";
    private static final long ERROR_SIZE = 104;
    private static final Linker LINKER = Linker.nativeLinker();
    private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
    private static SymbolLookup lookup;

    private Native() {
    }

    /** A body that runs with the confined arena of one call. */
    interface Body<R> {
        R run(Arena arena) throws Throwable;
    }

    /** Runs one call with a confined arena that is closed when the call ends. */
    static <R> R run(Body<R> body) {
        try (Arena arena = Arena.ofConfined()) {
            return body.run(arena);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable t) {
            throw new IllegalStateException("native call failed", t);
        }
    }

    static String fileName() {
        return System.mapLibraryName(LIBRARY);
    }

    private static UnsatisfiedLinkError notFound(String detail) {
        return new UnsatisfiedLinkError("ricemath orthopoly library not loaded (" + detail
            + "). Set the system property " + PROPERTY + " or the environment variable " + ENVIRONMENT
            + " to the path of the file " + fileName() + ", or put that file on the system library path.");
    }

    /** Gives the platform name os-arch (os: linux, macos, windows; arch: x86_64, aarch64) or the raw names. */
    static String platform(String osName, String osArch) {
        String name = osName.toLowerCase(Locale.ROOT);
        String os = name.contains("linux") ? "linux"
            : name.contains("mac") || name.contains("darwin") ? "macos"
            : name.contains("windows") ? "windows" : name.replace(" ", "");
        String a = osArch.toLowerCase(Locale.ROOT);
        String arch = a.equals("amd64") || a.equals("x86_64") ? "x86_64"
            : a.equals("aarch64") || a.equals("arm64") ? "aarch64" : a;
        return os + "-" + arch;
    }

    private static String libraryFile(String platform) {
        String prefix = platform.startsWith("windows-") ? "" : "lib";
        String suffix = platform.startsWith("windows-") ? ".dll" : platform.startsWith("macos-") ? ".dylib" : ".so";
        return prefix + LIBRARY + suffix;
    }

    private static String resourceName(String platform) {
        return "/native/" + platform + "/" + libraryFile(platform);
    }

    /** True when the jar holds the library file of the platform. */
    static boolean jarHolds(String platform) {
        return Native.class.getResource(resourceName(platform)) != null;
    }

    /**
     * Writes the library of the platform from the jar to a private temporary folder and returns the
     * path of the file. The file and the folder are removed when the process ends.
     */
    static Path extract(String platform) {
        try (InputStream in = Native.class.getResourceAsStream(resourceName(platform))) {
            if (in == null) {
                throw new UnsatisfiedLinkError("ricemath orthopoly library not loaded: the jar holds no library"
                    + " for the platform " + platform + ". Set the system property " + PROPERTY
                    + " or the environment variable " + ENVIRONMENT + " to the path of a library file.");
            }
            Path dir = Files.createTempDirectory("ricemath-orthopoly");
            Path file = dir.resolve(libraryFile(platform));
            Files.copy(in, file, StandardCopyOption.REPLACE_EXISTING);
            Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                file.toFile().delete();
                dir.toFile().delete();
            }));
            return file;
        } catch (IOException e) {
            throw notFound("cannot write the library of " + platform + " to a temporary folder");
        }
    }

    private static synchronized SymbolLookup lookup() {
        if (lookup == null) {
            lookup = load();
        }
        return lookup;
    }

    private static SymbolLookup load() {
        Arena global = Arena.global();
        String path = System.getProperty(PROPERTY);
        if (path == null || path.isBlank()) {
            path = System.getenv(ENVIRONMENT);
        }
        if (path != null && !path.isBlank()) {
            try {
                return SymbolLookup.libraryLookup(Path.of(path), global);
            } catch (IllegalArgumentException e) {
                throw notFound("cannot load " + path);
            }
        }
        String platform = platform(System.getProperty("os.name", ""), System.getProperty("os.arch", ""));
        if (jarHolds(platform)) {
            Path temp = extract(platform);
            try {
                return SymbolLookup.libraryLookup(temp, global);
            } catch (IllegalArgumentException e) {
                throw notFound("cannot load the library packed in the jar for " + platform);
            }
        }
        try {
            return SymbolLookup.libraryLookup(fileName(), global);
        } catch (IllegalArgumentException e) {
            throw notFound("the jar holds no library for the platform " + platform
                + " and the file is not on the system library path");
        }
    }

    private static MemoryLayout layout(char c) {
        return switch (c) {
            case 'l' -> ValueLayout.JAVA_LONG;
            case 'd' -> ValueLayout.JAVA_DOUBLE;
            case 'f' -> ValueLayout.JAVA_FLOAT;
            case 'i' -> ValueLayout.JAVA_INT;
            default -> ValueLayout.ADDRESS;
        };
    }

    /** Returns the handle of a C function; ret is i, l or s (text), sig has one letter per argument. */
    static MethodHandle fn(String name, String ret, String sig) {
        return HANDLES.computeIfAbsent(name, key -> {
            String symbol = "rm_orthopoly_" + key;
            MemorySegment address = lookup().find(symbol)
                .orElseThrow(() -> notFound("symbol " + symbol + " not found"));
            MemoryLayout[] args = new MemoryLayout[sig.length()];
            for (int i = 0; i < args.length; i++) {
                args[i] = layout(sig.charAt(i));
            }
            MemoryLayout result = ret.equals("s")
                ? ValueLayout.ADDRESS.withTargetLayout(MemoryLayout.sequenceLayout(256, ValueLayout.JAVA_BYTE))
                : layout(ret.charAt(0));
            return LINKER.downcallHandle(address, FunctionDescriptor.of(result, args));
        });
    }

    static String text(String name) {
        return run(a -> ((MemorySegment) fn(name, "s", "").invokeExact()).getString(0));
    }

    static long number(String name) {
        return run(a -> (long) fn(name, "l", "").invokeExact());
    }

    /** Gives a zeroed error slot of the C struct. */
    static MemorySegment err(Arena arena) {
        return arena.allocate(ERROR_SIZE, 8);
    }

    /** Throws the exception of a status that is not 0. A null slot means no detail. */
    static void check(int status, MemorySegment err) {
        if (status == 0) {
            return;
        }
        if (err == null) {
            throw new OrthopolyException(ErrorKind.fromStatus(status), 0, 0, "", "");
        }
        throw new OrthopolyException(ErrorKind.fromStatus(status), err.get(ValueLayout.JAVA_LONG, 0),
            err.get(ValueLayout.JAVA_LONG, 8), text(err, 20, 20), text(err, 40, 64));
    }

    private static String text(MemorySegment err, int from, int size) {
        int end = from;
        while (end < from + size && err.get(ValueLayout.JAVA_BYTE, end) != 0) {
            end++;
        }
        return new String(err.asSlice(from, end - from).toArray(ValueLayout.JAVA_BYTE),
            java.nio.charset.StandardCharsets.UTF_8);
    }

    /** Checks a Java count and gives the size for the C call. */
    static long size(int count, String name) {
        if (count < 0) {
            throw new OrthopolyException(ErrorKind.INVALID_INPUT, count, 0, name, "negative count");
        }
        return count;
    }

    /** Checks that two arrays have the same length. */
    static void same(int found, int expected, String name) {
        if (found != expected) {
            throw new OrthopolyException(ErrorKind.LENGTH_MISMATCH, found, expected, name, "");
        }
    }
}
