<?php

declare(strict_types=1);

namespace RiceMath\Czt;

/** The error of a rejected call: the kind, the argument and the reason. */
final class CztException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly string $argument,
        public readonly string $reason,
    ) {
        parent::__construct(
            $argument === '' ? $reason : "{$argument}: {$reason}"
        );
    }
}
