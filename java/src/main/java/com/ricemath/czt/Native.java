package com.ricemath.czt;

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
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Locale;
import java.util.concurrent.ConcurrentHashMap;

/** The loader of the C library and the generic caller of its functions. */
final class Native {
    /**
     * A struct that is passed by value.
     *
     * @param segment the memory of the struct
     * @param layout the layout of the struct
     */
    record Struct(MemorySegment segment, MemoryLayout layout) {
    }

    /** The size of the detail record in bytes. */
    private static final long DETAIL_SIZE = 100;
    /** The offset of the argument name in the detail record. */
    private static final long NAME_OFFSET = 4;
    /** The offset of the reason text in the detail record. */
    private static final long REASON_OFFSET = 36;
    /** The size of the name field. */
    private static final int NAME_SIZE = 32;
    /** The size of the reason field. */
    private static final int REASON_SIZE = 64;

    /** The handles that are made already. */
    private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
    /** The symbols of the library, loaded when first needed. */
    private static volatile SymbolLookup lookup;

    private Native() {
    }

    /**
     * The operating system name of the jar folder.
     *
     * @param osName the value of the property os.name
     * @return linux, macos or windows; any other system gives its lower-case name
     */
    static String osKey(String osName) {
        String os = osName.toLowerCase(Locale.ROOT);
        if (os.contains("win")) {
            return "windows";
        }
        if (os.contains("mac") || os.contains("darwin")) {
            return "macos";
        }
        if (os.contains("linux")) {
            return "linux";
        }
        return os.replace(' ', '_');
    }

    /**
     * The processor name of the jar folder.
     *
     * @param archName the value of the property os.arch
     * @return x86_64, aarch64; any other processor gives its lower-case name
     */
    static String archKey(String archName) {
        String arch = archName.toLowerCase(Locale.ROOT);
        if (arch.equals("amd64") || arch.equals("x86_64") || arch.equals("x64")) {
            return "x86_64";
        }
        if (arch.equals("arm64") || arch.equals("aarch64")) {
            return "aarch64";
        }
        return arch;
    }

    /**
     * The file name of the C library.
     *
     * @param os the operating system name from {@link #osKey}
     * @return the file name
     */
    static String fileName(String os) {
        if (os.equals("windows")) {
            return "ricemath_czt_capi.dll";
        }
        if (os.equals("macos")) {
            return "libricemath_czt_capi.dylib";
        }
        return "libricemath_czt_capi.so";
    }

    /**
     * The message for a platform that no file serves.
     *
     * @param platform the platform name, for example linux-x86_64
     * @param file the file name of the C library
     * @return the message
     */
    static String missingMessage(String platform, String file) {
        return "Cannot load the C library for the platform " + platform + ". The jar holds no file"
                + " native/" + platform + "/" + file + ". Set the system property ricemath.czt.lib"
                + " or the environment variable RICEMATH_CZT_LIB to the file " + file + ".";
    }

    /**
     * Load the C library.
     *
     * @param path the path from the property or the environment, or null
     * @param osName the value of os.name
     * @param archName the value of os.arch
     * @return the symbols of the library
     */
    @SuppressWarnings("restricted")
    static SymbolLookup load(String path, String osName, String archName) {
        String os = osKey(osName);
        String platform = os + "-" + archKey(archName);
        String file = fileName(os);
        try {
            if (path != null && !path.isEmpty()) {
                return SymbolLookup.libraryLookup(Path.of(path), Arena.global());
            }
            try (InputStream in = Native.class.getResourceAsStream("/native/" + platform + "/" + file)) {
                if (in != null) {
                    Path dir = Files.createTempDirectory("ricemath-czt");
                    Path target = dir.resolve(file);
                    // The exit hook removes the last registered path first: the folder goes first in the list.
                    dir.toFile().deleteOnExit();
                    target.toFile().deleteOnExit();
                    Files.copy(in, target);
                    return SymbolLookup.libraryLookup(target, Arena.global());
                }
            }
            return SymbolLookup.libraryLookup(file, Arena.global());
        } catch (IOException | IllegalArgumentException error) {
            throw new IllegalStateException(missingMessage(platform, file), error);
        }
    }

    private static SymbolLookup load() {
        String path = System.getProperty("ricemath.czt.lib");
        if (path == null || path.isEmpty()) {
            path = System.getenv("RICEMATH_CZT_LIB");
        }
        return load(path, System.getProperty("os.name", ""), System.getProperty("os.arch", ""));
    }

    private static MemoryLayout layoutOf(Object arg) {
        if (arg instanceof Struct s) {
            return s.layout();
        } else if (arg instanceof Long) {
            return ValueLayout.JAVA_LONG;
        } else if (arg instanceof Integer) {
            return ValueLayout.JAVA_INT;
        } else if (arg instanceof Double) {
            return ValueLayout.JAVA_DOUBLE;
        } else if (arg instanceof Float) {
            return ValueLayout.JAVA_FLOAT;
        }
        return ValueLayout.ADDRESS;
    }

    private static Object plain(Object arg) {
        return arg instanceof Struct s ? s.segment() : arg;
    }

    @SuppressWarnings("restricted")
    private static MethodHandle handle(String symbol, Object[] args) {
        MethodHandle found = HANDLES.get(symbol);
        if (found != null) {
            return found;
        }
        synchronized (Native.class) {
            if (lookup == null) {
                lookup = load();
            }
        }
        MemoryLayout[] layouts = new MemoryLayout[args.length];
        for (int i = 0; i < args.length; i++) {
            layouts[i] = layoutOf(args[i]);
        }
        MemorySegment address = lookup.find(symbol).orElseThrow(
                () -> new IllegalStateException("The C library has no symbol " + symbol));
        MethodHandle made = Linker.nativeLinker().downcallHandle(address,
                FunctionDescriptor.of(ValueLayout.JAVA_INT, layouts));
        HANDLES.putIfAbsent(symbol, made);
        return made;
    }

    /**
     * Call a function of the library that returns a status, and map an error to an exception.
     * This method adds the detail pointer as the last argument.
     *
     * @param arena the arena of the call
     * @param symbol the name of the C function
     * @param args the arguments before the detail pointer
     */
    static void call(Arena arena, String symbol, Object... args) {
        MemorySegment detail = arena.allocate(DETAIL_SIZE, 4);
        Object[] all = new Object[args.length + 1];
        System.arraycopy(args, 0, all, 0, args.length);
        all[args.length] = detail;
        MethodHandle target = handle(symbol, all);
        Object[] plainArgs = new Object[all.length];
        for (int i = 0; i < all.length; i++) {
            plainArgs[i] = plain(all[i]);
        }
        int status;
        try {
            status = (int) target.invokeWithArguments(plainArgs);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException("The call of " + symbol + " failed", error);
        }
        if (status != 0) {
            throw new CztException(ErrorKind.fromStatus(status),
                    text(detail, NAME_OFFSET, NAME_SIZE), text(detail, REASON_OFFSET, REASON_SIZE));
        }
    }

    private static String text(MemorySegment detail, long offset, int size) {
        byte[] bytes = new byte[size];
        MemorySegment.copy(detail, ValueLayout.JAVA_BYTE, offset, bytes, 0, size);
        int end = 0;
        while (end < size && bytes[end] != 0) {
            end++;
        }
        return new String(bytes, 0, end, StandardCharsets.UTF_8);
    }
}
