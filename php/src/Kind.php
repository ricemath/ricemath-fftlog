<?php

declare(strict_types=1);

namespace RiceMath\Fftlog;

/** The kind of an error: the first five are the C status codes, Library is a loader fault. */
enum Kind: int
{
    case Invalid = 1;
    case Length = 2;
    case Overflow = 3;
    case Null = 4;
    case Internal = 5;
    case Library = 6;
}
