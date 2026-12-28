<?php

declare(strict_types=1);

namespace RiceMath\Fftlog;

/** An error of the library, with the fields of the C error detail. */
final class FftlogException extends \RuntimeException
{
    public function __construct(
        public readonly Kind $kind,
        public readonly string $argument,
        public readonly string $reason,
    ) {
        parent::__construct($kind->name . ': ' . $argument . ': ' . $reason);
    }
}
