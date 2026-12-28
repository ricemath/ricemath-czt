<?php

declare(strict_types=1);

// Shared helpers of the test programs. Each test exits with code 1 on a failure.

error_reporting(E_ALL);
set_error_handler(static function (int $level, string $message, string $file, int $line): bool {
    throw new ErrorException($message, 0, $level, $file, $line);
});

foreach (['ErrorKind', 'CztException', 'Uncertain', 'AmplitudePhase', 'Native', 'Czt'] as $name) {
    require_once dirname(__DIR__) . "/src/{$name}.php";
}

/** The root of the repository. */
function repoRoot(): string
{
    return dirname(__DIR__, 2);
}

/** Stop the test with exit code 1 when the condition is false. */
function check(bool $ok, string $message): void
{
    if (!$ok) {
        fwrite(STDERR, "FAIL: {$message}\n");
        exit(1);
    }
}

/** @return list<string> the names of the C functions, without the prefix rm_czt_ */
function headerFunctions(): array
{
    $header = (string) file_get_contents(repoRoot() . '/capi/include/ricemath_czt.h');
    preg_match_all('/^\w+\s+\**rm_czt_(\w+)\(/m', $header, $found);
    return $found[1];
}

/** The PHP method name of a C function name, for example czt_batch_f32 gives cztBatchF32. */
function phpName(string $cName): string
{
    $parts = explode('_', $cName);
    $name = array_shift($parts);
    foreach ($parts as $part) {
        $name .= ucfirst($part === 'f32' ? 'F32' : $part);
    }
    return $name;
}

/** @return array<string, string> the functions that the package does not wrap, with the reason */
function notInThisPackage(): array
{
    $out = [];
    $lines = file(dirname(__DIR__) . '/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES);
    foreach ($lines === false ? [] : $lines as $line) {
        $cells = explode("\t", $line);
        check(count($cells) === 2 && $cells[1] !== '', "bad line in not-in-this-package.tsv: {$line}");
        $out[$cells[0]] = $cells[1];
    }
    return $out;
}

/** Run a PHP program with ffi enabled and return its output and exit code. @param array<string,string> $env */
function runPhp(string $file, array $env = []): array
{
    $command = escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 ' . escapeshellarg($file) . ' 2>&1';
    $spec = [1 => ['pipe', 'w']];
    $process = proc_open($command, $spec, $pipes, null, $env + getenv());
    check(is_resource($process), 'cannot start php');
    $output = (string) stream_get_contents($pipes[1]);
    fclose($pipes[1]);
    return [$output, proc_close($process)];
}
