<?php

declare(strict_types=1);

namespace RiceMath\Fftlog;

/** Real transform values and the standard deviation of each value, in output units. */
final readonly class RealUncertainty
{
    /**
     * @param list<float> $values
     * @param list<float> $stdDev
     */
    public function __construct(
        public array $values,
        public array $stdDev,
    ) {
    }
}
