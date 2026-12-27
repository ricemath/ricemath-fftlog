<?php

declare(strict_types=1);

namespace RiceMath\Fftlog;

/** Finds and loads the C library. */
final class Library
{
    public const SCOPE = 'ricemath_fftlog';

    private static ?\FFI $ffi = null;

    /** The file name of the C library on this system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_fftlog_capi.dylib',
            'Windows' => 'ricemath_fftlog_capi.dll',
            default => 'libricemath_fftlog_capi.so',
        };
    }

    /** Forget the loaded library, so that the next call loads it again. */
    public static function reset(): void
    {
        self::$ffi = null;
    }

    /** The FFI object of the C library. */
    public static function ffi(): \FFI
    {
        return self::$ffi ??= self::load();
    }

    private static function load(): \FFI
    {
        if (!extension_loaded('ffi')) {
            throw new FftlogException(Kind::Library, 'ffi', 'the PHP extension ffi is not loaded');
        }
        if (ini_get('ffi.enable') === 'preload') {
            try {
                return \FFI::scope(self::SCOPE);
            } catch (\Throwable $error) {
                throw new FftlogException(
                    Kind::Library,
                    'ffi.enable',
                    'preload is set but the scope ' . self::SCOPE . ' was not preloaded: ' . $error->getMessage(),
                );
            }
        }
        $declarations = (string) file_get_contents(__DIR__ . '/declarations.h');
        $tried = [];
        $explicit = getenv('RICEMATH_FFTLOG_LIB');
        if (is_string($explicit) && $explicit !== '') {
            $ffi = self::open($declarations, $explicit, 'RICEMATH_FFTLOG_LIB', $tried);
            if ($ffi === null) {
                throw self::notFound($tried);
            }
            return $ffi;
        }
        $bundled = dirname(__DIR__) . '/lib/' . self::fileName();
        $steps = [['php/lib', $bundled], ['system search', self::fileName()]];
        foreach ($steps as [$label, $name]) {
            if ($label === 'php/lib' && !is_file($name)) {
                $tried[] = $label . ': ' . $name . ' (no such file)';
                continue;
            }
            $ffi = self::open($declarations, $name, $label, $tried);
            if ($ffi !== null) {
                return $ffi;
            }
        }
        throw self::notFound($tried);
    }

    /** @param list<string> $tried */
    private static function open(string $declarations, string $name, string $label, array &$tried): ?\FFI
    {
        try {
            return \FFI::cdef($declarations, $name);
        } catch (\Throwable $error) {
            $tried[] = $label . ': ' . $name . ' (' . $error->getMessage() . ')';
            return null;
        }
    }

    /** @param list<string> $tried */
    private static function notFound(array $tried): FftlogException
    {
        $reason = 'the C library ' . self::fileName() . ' was not loaded; tried, in this order: '
            . implode('; ', $tried) . '. Set RICEMATH_FFTLOG_LIB to the library file.';
        return new FftlogException(Kind::Library, 'RICEMATH_FFTLOG_LIB', $reason);
    }
}
