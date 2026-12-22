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
        String os = System.getProperty("os.name", "").toLowerCase(Locale.ROOT).replace(" ", "");
        String arch = System.getProperty("os.arch", "").toLowerCase(Locale.ROOT);
        String resource = "/native/" + os + "-" + arch + "/" + fileName();
        try (InputStream in = Native.class.getResourceAsStream(resource)) {
            if (in != null) {
                Path temp = Files.createTempFile("ricemath-orthopoly", fileName());
                temp.toFile().deleteOnExit();
                Files.copy(in, temp, StandardCopyOption.REPLACE_EXISTING);
                return SymbolLookup.libraryLookup(temp, global);
            }
        } catch (IOException | IllegalArgumentException e) {
            throw notFound("cannot load the library packed in the jar");
        }
        try {
            return SymbolLookup.libraryLookup(fileName(), global);
        } catch (IllegalArgumentException e) {
            throw notFound("not on the system library path");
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
