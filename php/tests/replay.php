<?php

declare(strict_types=1);

// Given the fixtures that the Java tests replay, when PHP replays them in double and in float,
// then each value agrees at the tolerance of the Java test.

require __DIR__ . '/bootstrap.php';

use RiceMath\Czt\Czt;

/** @return list<float> */
function numbers(string $text): array
{
    return $text === '' ? [] : array_map('floatval', explode(',', $text));
}

/** @param list<float> $pairs @return list<float> */
function realParts(array $pairs): array
{
    $out = [];
    for ($i = 0; $i < intdiv(count($pairs), 2); $i++) {
        $out[] = $pairs[2 * $i];
    }
    return $out;
}

$lines = file(repoRoot() . '/tests/fixtures/values.tsv', FILE_IGNORE_NEW_LINES);
check($lines !== false, 'cannot read tests/fixtures/values.tsv');
$rows = 0;
$replayed = [];
foreach ([false, true] as $f32) {
    $epsilon = 2.0 ** ($f32 ? -23 : -52);
    foreach (array_slice($lines, 2) as $line) {
        if ($line === '') {
            continue;
        }
        $row = explode("\t", $line);
        check($row[2] === '', 'error rows are not replayed');
        $a = explode(';', $row[1]);
        $v = [];
        foreach ($a as $token) {
            if (!str_contains($token, ',') && $token !== '') {
                $v[] = (float) $token;
            }
        }
        $scale = $row[4] === '' ? 0.0 : (float) $row[4];
        $expected = numbers($row[3]);
        switch ($row[0]) {
            case 'czt':
                $x = numbers($a[3]);
                $got = $f32 ? Czt::cztF32($x, $v[0], $v[1], (int) $v[2]) : Czt::czt($x, $v[0], $v[1], (int) $v[2]);
                $bound = $scale * 32 * (intdiv(count($x), 2) + 1);
                break;
            case 'czt_spiral':
                $x = numbers($a[5]);
                $m = (int) $v[4];
                $got = $f32
                    ? Czt::cztSpiralF32($x, $v[0], $v[1], $v[2], $v[3], $m)
                    : Czt::cztSpiral($x, $v[0], $v[1], $v[2], $v[3], $m);
                $bound = $scale * 16 * intdiv(count($x), 2) * ($m + 1);
                break;
            case 'zoom_fft':
                $x = realParts(numbers($a[5]));
                $m = (int) $v[3];
                $include = $v[4] === 1.0;
                $got = $f32
                    ? Czt::zoomFftF32($x, $v[0], $v[1], $v[2], $include, $m)
                    : Czt::zoomFft($x, $v[0], $v[1], $v[2], $include, $m);
                $bound = $scale * 32 * (count($x) + 1);
                break;
            case 'band_frequencies':
                $m = (int) $v[2];
                $include = (int) $a[3] === 1;
                $got = $f32
                    ? Czt::bandFrequenciesF32($v[0], $v[1], $include, $m)
                    : Czt::bandFrequencies($v[0], $v[1], $include, $m);
                $bound = $v[1] * 4;
                break;
            default:
                check(false, "unknown function {$row[0]}");
        }
        $replayed[$row[0]] = true;
        check(count($got) === count($expected), "length of row {$row[0]}");
        foreach ($got as $i => $value) {
            check(
                abs($value - $expected[$i]) <= $bound * $epsilon,
                "{$row[0]} differs at {$i}: {$value} and {$expected[$i]}"
            );
        }
        $rows++;
    }
}
check($rows > 180, "too few rows replayed: {$rows}");
foreach (headerFunctions() as $name) {
    $base = preg_replace('/_f32$/', '', $name);
    if (!isset($replayed[$base])) {
        echo "no replay data: rm_czt_{$name}: tests/fixtures/values.tsv has no rows for it\n";
    }
}
echo "replay: {$rows} rows agree\n";

require __DIR__ . '/fresh_extensions.php';
