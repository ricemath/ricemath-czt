<?php

declare(strict_types=1);

namespace RiceMath\Czt;

/** The kind of a failed call. */
enum ErrorKind: int
{
    /** The C library file did not load. */
    case Library = 100;
    /** An input breaks a rule. */
    case InvalidInput = 1;
    /** A length is wrong. */
    case Length = 2;
    /** A result does not fit. */
    case Overflow = 3;
    /** A pointer is null. */
    case NullPointer = 4;
    /** Any other failure. */
    case Internal = 5;
}
