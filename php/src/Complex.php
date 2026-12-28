<?php

declare(strict_types=1);

namespace RiceMath\Fftlog;

/** A complex number: real part and imaginary part. */
final readonly class Complex
{
    public function __construct(
        public float $re,
        public float $im,
    ) {
    }
}
