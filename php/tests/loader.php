<?php

declare(strict_types=1);

// Given a library path that does not exist, then the exception names what was tried.
// Given the built library, then the loader finds it with RICEMATH_CZT_LIB.

require __DIR__ . '/bootstrap.php';

use RiceMath\Czt\CztException;
use RiceMath\Czt\ErrorKind;

$probe = sys_get_temp_dir() . '/czt_loader_probe_' . getmypid() . '.php';
$source = '<?php require ' . var_export(__DIR__ . '/bootstrap.php', true) . ';'
    . 'try { RiceMath\Czt\Native::ffi(); echo "LOADED"; }'
    . 'catch (RiceMath\Czt\CztException $e) { echo $e->kind->name, "|", $e->getMessage(); }';
file_put_contents($probe, $source);

[$out, $code] = runPhp($probe, ['RICEMATH_CZT_LIB' => '/nonexistent/libricemath_czt_capi.so', 'LD_LIBRARY_PATH' => '']);
check(str_starts_with($out, 'Library|'), "a missing library gives the kind Library: {$out}");
foreach (['RICEMATH_CZT_LIB', '/nonexistent/libricemath_czt_capi.so', 'php/lib', 'system search'] as $part) {
    check(str_contains($out, $part), "the message does not name {$part}: {$out}");
}

$real = getenv('RICEMATH_CZT_LIB');
check($real !== false && is_file($real), 'RICEMATH_CZT_LIB must name the built library');
[$out, $code] = runPhp($probe, ['RICEMATH_CZT_LIB' => $real]);
check($out === 'LOADED' && $code === 0, "the loader did not find the library: {$out}");
unlink($probe);
echo "loader: ok\n";
