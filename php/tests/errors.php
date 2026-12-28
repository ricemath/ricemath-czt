<?php

declare(strict_types=1);

// Given input that the C library rejects, then CztException names the kind and its fields.
// Also: other calls give known values.

require __DIR__ . '/bootstrap.php';

use RiceMath\Czt\Czt;
use RiceMath\Czt\CztException;
use RiceMath\Czt\ErrorKind;

function rejects(callable $call, ErrorKind $kind, string $argument): void
{
    try {
        $call();
    } catch (CztException $error) {
        check(
            $error->kind === $kind && $error->argument === $argument && $error->reason !== '',
            'wrong error: ' . $error->getMessage()
        );
        check(str_contains($error->getMessage(), $argument), 'the message lacks the argument');
        return;
    }
    check(false, "no error for {$argument}");
}

rejects(static fn () => Czt::cztDirect([1, 0], NAN, 0.0, 1), ErrorKind::InvalidInput, 'start');
rejects(static fn () => Czt::czt([1, 0], 0.0, 2.0, 1), ErrorKind::InvalidInput, 'step');
rejects(static fn () => Czt::cztF32([1, 0], 0.0, 2.0, 1), ErrorKind::InvalidInput, 'step');
rejects(static fn () => Czt::cztSpiral([1, 0], 0, 0, 1, 0, 1), ErrorKind::InvalidInput, 'a');
rejects(static fn () => Czt::bandFrequencies(-1.0, 1.0, true, 3), ErrorKind::InvalidInput, 'low');
rejects(static fn () => Czt::zoomFft([1.0], 0.0, 1.0, 0.0, false, 3), ErrorKind::InvalidInput, 'rate');
rejects(static fn () => Czt::czt([1, 0], 0.0, 0.5, -1), ErrorKind::InvalidInput, 'm');
rejects(static fn () => Czt::czt([1], 0.0, 0.5, 1), ErrorKind::Length, 'x');
rejects(static fn () => Czt::cztBatch([1, 0], 0, 0.0, 0.5, 1), ErrorKind::InvalidInput, 'n');
check(Czt::cztScratchLen(1 << 62, 1 << 62) === null, 'overflow gives null');
check(Czt::cztScratchLen(5, 4) === 16, 'scratch of 5 and 4');

$x = [];
for ($i = 0; $i < 16; $i++) {
    array_push($x, (float) ($i % 3), (float) -$i);
}
$direct = Czt::cztDirect($x, 0.0, 0.0625, 16);
$fast = Czt::czt($x, 0.0, 0.0625, 16);
foreach ($direct as $i => $value) {
    check(abs($value - $fast[$i]) < 1e-12, 'direct and fast differ');
}

$u = Czt::cztU([1, 0, 1, 0], [0.5, 0.5, 0.5, 0.5], 0.0, 0.25, 2);
check(count($u->values) === 4 && count($u->variance) === 6, 'sizes of cztU');
check(abs($u->variance[0] - 0.5) < 1e-12, 'variance of the real part is 0.5');
$w = Czt::cztUF32([1, 0, 1, 0], [0.5, 0.5, 0.5, 0.5], 0.0, 0.25, 2);
check(abs($w->variance[0] - 0.5) < 1e-5, 'float variance');
$y = [1, 0, 2, 0, 3, 0, 4, 0];
$back = Czt::frftInverse(Czt::frft($y, 0.25));
foreach ($y as $i => $value) {
    check(abs($back[$i] - $value) < 1e-9, 'frft inverse');
}
check(count(Czt::cztBatch($y, 2, 0.0, 0.25, 2)) === 8, 'batch length');
check(count(Czt::dtftBandReal([1, 2, 3], 0.0, 0.1, 4)) === 8, 'real band');
check(count(Czt::dtftBand($y, 0.0, 0.1, 3)) === 6, 'complex band');
check(count(Czt::dtftBandRealU([1, 2], [0.1, 0.1], 0.0, 0.1, 2)->variance) === 6, 'real band variance');
check(count(Czt::dtftBandU($y, array_fill(0, 8, 0.0), 0.0, 0.1, 2)->values) === 4, 'band variance');
check(count(Czt::frftU($y, array_fill(0, 8, 0.0), 0.25)->values) === 8, 'frftU');
check(count(Czt::zoomFftU([1, 2, 3, 4], array_fill(0, 4, 0.0), 0.0, 0.25, 1.0, false, 2)->values) === 4, 'zoomFftU');
$p = Czt::amplitudePhaseU(10.0, 0.0, 0.01, 0.04, 0.0);
check(abs($p->amplitude - 0.1) < 1e-12 && abs($p->phase - 0.02) < 1e-12, 'uncertainty of 10');
check(abs(Czt::amplitudePhaseUF32(10.0, 0.0, 0.01, 0.04, 0.0)->amplitude - 0.1) < 1e-5, 'float amplitude');
echo "errors: ok\n";
