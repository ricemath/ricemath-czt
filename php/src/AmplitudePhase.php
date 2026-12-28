<?php

declare(strict_types=1);

namespace RiceMath\Czt;

/** The uncertainty of the amplitude and of the phase of a value. */
final readonly class AmplitudePhase
{
    public function __construct(
        public float $amplitude,
        public float $phase,
    ) {
    }
}
