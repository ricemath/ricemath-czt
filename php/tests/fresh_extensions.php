<?php

declare(strict_types=1);

require_once __DIR__ . '/bootstrap.php';

use RiceMath\Czt\Czt;

// Given independent mpmath rows, when each extension runs, then every numeric field agrees.
foreach ([false, true] as $single) {
    $counts = [];
    foreach (file(repoRoot() . '/tests/sverif/generated/fresh_points.tsv', FILE_IGNORE_NEW_LINES) as $line) {
        $row = explode("\t", $line);
        $name = $row[0];
        if (!str_ends_with($name, '_u')) {
            continue;
        }
        $a = explode(';', $row[1]);
        $want = array_map('floatval', explode(',', $row[2]));
        $method = phpName($name) . ($single ? 'F32' : '');
        $epsilon = 2 ** ($single ? -23 : -52);
        if ($name === 'amplitude_phase_u') {
            $p = Czt::$method(...array_map('floatval', $a));
            $got = [$p->amplitude, $p->phase];
            $bound = 64 * $epsilon;
        } else {
            $start = (float) $a[0];
            $step = (float) $a[1];
            $m = (int) $a[2];
            $x = array_map('floatval', explode(',', $a[3]));
            $sd = array_map('floatval', explode(',', $a[4]));
            $n = count($x) / 2;
            if (in_array($name, ['dtft_band_real_u', 'zoom_fft_u'], true)) {
                $x = array_values(array_filter($x, static fn ($i) => $i % 2 === 0, ARRAY_FILTER_USE_KEY));
                $sd = array_values(array_filter($sd, static fn ($i) => $i % 2 === 0, ARRAY_FILTER_USE_KEY));
            }
            $args = match ($name) {
                'frft_u' => [$x, $sd, $step],
                'zoom_fft_u' => [$x, $sd, $start, $start + $m * $step, 1.0, false, $m],
                default => [$x, $sd, $start, $step, $m],
            };
            $u = Czt::$method(...$args);
            $got = [...$u->values, ...$u->variance];
            $bound = max(1, (float) $row[4]) * 32 * ($n + 1) * ($m + 1) * $epsilon;
        }
        check(count($got) === count($want), "size of {$name}");
        foreach ($want as $i => $value) {
            check(abs($got[$i] - $value) <= $bound, "mpmath {$name} field {$i}");
        }
        $counts[$name] = ($counts[$name] ?? 0) + 1;
    }
    check(count($counts) === 6 && min($counts) === 20 && max($counts) === 20, 'all extension rows');
}
echo "PHP independent extensions PASS\n";
