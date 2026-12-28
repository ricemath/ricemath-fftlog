<?php

declare(strict_types=1);

namespace RiceMath\Fftlog;

/** Mellin values and their covariance: for each value three numbers, in squared output units. */
final readonly class MellinUncertainty
{
    /**
     * @param list<Complex> $values
     * @param list<float> $covariance triples (varRe, varIm, covReIm), one for each value
     */
    public function __construct(
        public array $values,
        public array $covariance,
    ) {
    }
}
