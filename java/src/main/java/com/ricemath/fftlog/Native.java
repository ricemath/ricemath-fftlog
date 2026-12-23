package com.ricemath.fftlog;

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
import java.util.Arrays;
import java.util.concurrent.ConcurrentHashMap;

final class Native {
    static final ValueLayout.OfDouble D = ValueLayout.JAVA_DOUBLE;
    static final ValueLayout.OfFloat F = ValueLayout.JAVA_FLOAT;
    static final ValueLayout.OfInt I = ValueLayout.JAVA_INT;
    static final ValueLayout SIZE = (ValueLayout) Linker.nativeLinker().canonicalLayouts().get("size_t");
    static final MemoryLayout Z = MemoryLayout.structLayout(D, D);
    static final MemoryLayout ZF = MemoryLayout.structLayout(F, F);
    private static final SymbolLookup LIBRARY = load();
    private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();

    private Native() { }

    // The platform name is os-arch, for example linux-x86_64. The property is a test override.
    private static String platform() {
        String forced = System.getProperty("ricemath.fftlog.platform");
        if (forced != null && !forced.isBlank()) {
            return forced;
        }
        String os = System.getProperty("os.name", "").toLowerCase(java.util.Locale.ROOT);
        String arch = System.getProperty("os.arch", "").toLowerCase(java.util.Locale.ROOT);
        String osName = os.contains("win") ? "windows" : os.contains("mac") || os.contains("darwin") ? "macos" : "linux";
        String archName = arch.equals("aarch64") || arch.equals("arm64") ? "aarch64"
                : arch.equals("amd64") || arch.equals("x86_64") ? "x86_64" : arch;
        return osName + "-" + archName;
    }

    private static InputStream bundled(String name, String platform) {
        InputStream stream = Native.class.getResourceAsStream("/native/" + platform + "/" + name);
        return stream != null ? stream : Native.class.getResourceAsStream("/com/ricemath/fftlog/_lib/" + name);
    }

    // These FFM entry points require the documented native-access opt-in.
    @SuppressWarnings("restricted")
    private static SymbolLookup load() {
        String name = System.mapLibraryName("ricemath_fftlog_capi");
        String platform = platform();
        String explicit = System.getProperty("ricemath.fftlog.lib");
        if (explicit == null || explicit.isBlank()) {
            explicit = System.getenv("RICEMATH_FFTLOG_LIB");
        }
        try {
            if (explicit != null && !explicit.isBlank()) {
                return SymbolLookup.libraryLookup(Path.of(explicit).toAbsolutePath(), Arena.global());
            }
            try (InputStream stream = bundled(name, platform)) {
                if (stream != null) {
                    Path directory = Files.createTempDirectory("ricemath-fftlog-");
                    Path file = directory.resolve(name);
                    // Registered first: deleteOnExit removes the entries in reverse order.
                    directory.toFile().deleteOnExit();
                    file.toFile().deleteOnExit();
                    Files.copy(stream, file);
                    return SymbolLookup.libraryLookup(file, Arena.global());
                }
            }
            System.loadLibrary("ricemath_fftlog_capi");
            return SymbolLookup.loaderLookup();
        } catch (IOException | IllegalArgumentException | UnsatisfiedLinkError error) {
            throw new FftlogException(FftlogException.Kind.INTERNAL, "library",
                    "Cannot load " + name + " for platform " + platform
                    + " (the jar holds no native/" + platform + "/" + name + "); set -Dricemath.fftlog.lib=/path/" + name
                    + " or RICEMATH_FFTLOG_LIB. " + error.getMessage());
        }
    }

    // Only header-derived layouts and owned, aligned buffers reach this downcall.
    @SuppressWarnings("restricted")
    static void call(Arena arena, String name, MemoryLayout[] types, Object... values) {
        MemorySegment detail = arena.allocate(116, 4);
        Object[] arguments = Arrays.copyOf(values, values.length + 1);
        arguments[values.length] = detail;
        MemoryLayout[] signature = Arrays.copyOf(types, types.length + 1);
        signature[types.length] = ValueLayout.ADDRESS;
        MethodHandle handle = HANDLES.computeIfAbsent(name, symbol -> Linker.nativeLinker().downcallHandle(
                LIBRARY.find("rm_fftlog_" + symbol).orElseThrow(() ->
                        new FftlogException(FftlogException.Kind.INTERNAL, "symbol", symbol)),
                FunctionDescriptor.of(I, signature)));
        int status;
        try {
            status = (int) handle.invokeWithArguments(arguments);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new FftlogException(FftlogException.Kind.INTERNAL, name, error.toString());
        }
        if (status != 0) {
            int kind = detail.get(I, 0);
            FftlogException.Kind category = switch (kind) {
                case 1 -> FftlogException.Kind.INVALID;
                case 2 -> FftlogException.Kind.LENGTH;
                case 3 -> FftlogException.Kind.OVERFLOW;
                case 4 -> FftlogException.Kind.NULL;
                default -> FftlogException.Kind.INTERNAL;
            };
            throw new FftlogException(category, detail.asSlice(4, 32).getString(0),
                    detail.asSlice(36, 80).getString(0));
        }
    }

    static Object size(long value) {
        if (value < 0) {
            throw new FftlogException(FftlogException.Kind.INVALID, "n", "must not be negative");
        }
        if (SIZE.byteSize() == 4) {
            if (value > 0xffff_ffffL) {
                throw new FftlogException(FftlogException.Kind.OVERFLOW, "n", "does not fit size_t");
            }
            return (int) value;
        }
        return value;
    }

    static long readSize(MemorySegment segment) {
        return SIZE.byteSize() == 4 ? Integer.toUnsignedLong(segment.get(I, 0))
                : segment.get(ValueLayout.JAVA_LONG, 0);
    }

    static int count(long n) {
        if (n < 0 || n > Integer.MAX_VALUE - 8L) {
            throw new FftlogException(n < 0 ? FftlogException.Kind.INVALID : FftlogException.Kind.OVERFLOW,
                    "n", "must fit a Java array length");
        }
        return (int) n;
    }

    static MemorySegment buffer(Arena arena, MemoryLayout type, long n) {
        return arena.allocate(type, Math.max(1, n));
    }

    static MemorySegment input(Arena arena, double[] values) {
        return values.length == 0 ? buffer(arena, D, 0) : arena.allocateFrom(D, values);
    }

    static MemorySegment input(Arena arena, float[] values) {
        return values.length == 0 ? buffer(arena, F, 0) : arena.allocateFrom(F, values);
    }

    static MemorySegment input(Arena arena, Fftlog.Complex[] values) {
        MemorySegment segment = buffer(arena, Z, values.length);
        for (int i = 0; i < values.length; i++) {
            segment.set(D, 16L * i, values[i].re());
            segment.set(D, 16L * i + 8, values[i].im());
        }
        return segment;
    }

    static MemorySegment input(Arena arena, Fftlog.ComplexF32[] values) {
        MemorySegment segment = buffer(arena, ZF, values.length);
        for (int i = 0; i < values.length; i++) {
            segment.set(F, 8L * i, values[i].re());
            segment.set(F, 8L * i + 4, values[i].im());
        }
        return segment;
    }

    static Fftlog.Complex[] complex(MemorySegment segment, int n) {
        Fftlog.Complex[] values = new Fftlog.Complex[n];
        for (int i = 0; i < n; i++) {
            values[i] = new Fftlog.Complex(segment.get(D, i * 16L), segment.get(D, i * 16L + 8));
        }
        return values;
    }

    static Fftlog.ComplexF32[] complexF32(MemorySegment segment, int n) {
        Fftlog.ComplexF32[] values = new Fftlog.ComplexF32[n];
        for (int i = 0; i < n; i++) {
            values[i] = new Fftlog.ComplexF32(segment.get(F, i * 8L), segment.get(F, i * 8L + 4));
        }
        return values;
    }
}
