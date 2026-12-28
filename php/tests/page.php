<?php

declare(strict_types=1);

// Given php/README.md, then it has no "in preparation" line, it names each wrapped function
// and each reason, and its example gives the output that the page shows.

require __DIR__ . '/bootstrap.php';

$page = (string) file_get_contents(dirname(__DIR__) . '/README.md');
check(!str_contains($page, '<!-- package: in preparation -->'), 'the page is still in preparation');
check(!str_contains($page, 'composer require ricemath/'), 'the page has a composer require command');
check(str_contains($page, "\n## Release notes"), 'the page has no release notes');

$reasons = notInThisPackage();
foreach (headerFunctions() as $name) {
    if (isset($reasons[$name])) {
        check(str_contains($page, "`rm_czt_{$name}`"), "the page does not name rm_czt_{$name} and its reason");
        continue;
    }
    $base = phpName((string) preg_replace('/_f32$/', '', $name));
    check(str_contains($page, "`{$base}") , "the page has no line for {$base}");
    if (str_ends_with($name, '_f32')) {
        check(str_contains($page, "`{$base}F32`"), "the page does not name {$base}F32");
    }
}

check(preg_match('/```php\n(.*?)```\s*Output:\s*```text\n(.*?)```/s', $page, $found) === 1, 'no example with output');
$line = "require __DIR__ . '/vendor/autoload.php';";
check(str_contains($found[1], $line), 'the example must load the package with the Composer autoloader');
$dir = dirname(__DIR__, 2) . '/target/php';
if (!is_dir($dir)) {
    mkdir($dir, 0o777, true);
}
$file = $dir . '/page-example.php';
file_put_contents($file, str_replace($line, "require '" . __DIR__ . "/bootstrap.php';", $found[1]));
[$out, $code] = runPhp($file);
check($code === 0, "the example failed: {$out}");
check(trim($out) === trim($found[2]), "the example output differs. Page: {$found[2]} Got: {$out}");
echo "page: ok\n";
