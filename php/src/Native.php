<?php

declare(strict_types=1);

namespace RiceMath\Czt;

/** Load the C library once and keep the FFI object. */
final class Native
{
    private static ?\FFI $ffi = null;

    /** The file name of the C library on this platform. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_czt_capi.dylib',
            'Windows' => 'ricemath_czt_capi.dll',
            default => 'libricemath_czt_capi.so',
        };
    }

    /** Return the FFI object. Search: RICEMATH_CZT_LIB, then php/lib/, then the system. */
    public static function ffi(): \FFI
    {
        if (self::$ffi !== null) {
            return self::$ffi;
        }
        if (!extension_loaded('ffi')) {
            throw new CztException(
                ErrorKind::Library,
                'ffi',
                'the PHP extension ffi is not loaded; set ffi.enable to 1 (or preload) in php.ini'
            );
        }
        $code = (string) file_get_contents(__DIR__ . '/declarations.h');
        $file = self::fileName();
        $tries = [];
        $env = getenv('RICEMATH_CZT_LIB');
        if ($env !== false && $env !== '') {
            $tries['RICEMATH_CZT_LIB'] = $env;
        }
        $tries['php/lib'] = dirname(__DIR__) . DIRECTORY_SEPARATOR . 'lib' . DIRECTORY_SEPARATOR . $file;
        $tries['system search'] = $file;
        $failed = [];
        foreach ($tries as $label => $path) {
            if ($label !== 'system search' && !is_file($path)) {
                $failed[] = "{$label}: {$path} (no file)";
                continue;
            }
            try {
                self::$ffi = \FFI::cdef($code, $path);
                return self::$ffi;
            } catch (\FFI\Exception $error) {
                $failed[] = "{$label}: {$path} ({$error->getMessage()})";
            }
        }
        throw new CztException(
            ErrorKind::Library,
            $file,
            'the C library did not load; tried ' . implode('; ', $failed)
        );
    }
}
