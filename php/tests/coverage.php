<?php

declare(strict_types=1);

// Given each function of the C headers, then the wrapper has a method or the file
// not-in-this-package.tsv has a reason. The names come from the headers when the test runs.

require __DIR__ . '/bootstrap.php';

$names = headerFunctions();
check($names !== [], 'the headers have no function');
$reasons = notInThisPackage();
$missing = [];
foreach ($names as $name) {
    $method = phpName($name);
    if (method_exists(RiceMath\Czt\Czt::class, $method)) {
        continue;
    }
    if (!isset($reasons[$name])) {
        $missing[] = $name;
    }
}
check($missing === [], 'no PHP method and no reason in not-in-this-package.tsv for: ' . implode(', ', $missing));
foreach (array_keys($reasons) as $name) {
    check(in_array($name, $names, true), "not-in-this-package.tsv names an unknown function: {$name}");
    check(!method_exists(RiceMath\Czt\Czt::class, phpName($name)), "{$name} has a method and a reason");
}
echo 'coverage: ', count($names), " functions checked, ", count($reasons), " with a reason\n";
