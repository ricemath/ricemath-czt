<?php

declare(strict_types=1);

namespace RiceMath\Czt;

/** The outputs of a call with uncertainty, and the variance of each output. */
final readonly class Uncertain
{
    /**
     * @param list<float> $values   outputs as pairs: real part, imaginary part
     * @param list<float> $variance triples: real part, imaginary part, covariance
     */
    public function __construct(
        public array $values,
        public array $variance,
    ) {
    }
}
