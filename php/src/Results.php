<?php
// DO NOT EDIT: made by tools/gen_php.py from the C headers.
declare(strict_types=1);

namespace RiceMath\Orthopoly;

/** The kind of an error. */
enum ErrorKind: int
{
    case OK = 0;
    case INVALIDINPUT = 1;
    case ORDERTOOLARGE = 2;
    case LENGTHMISMATCH = 3;
    case EMPTYSLICE = 4;
    case NOCONVERGENCE = 5;
    case NULLPOINTER = 6;
    case PANIC = 7;
    case UNKNOWNERROR = 8;
    case UNKNOWNFAMILY = 9;
    case BADSTDDEV = 10;
    case BADCORRELATION = 11;
    case UNAVAILABLE = 12;
    case LibraryNotFound = -1;

    /** Return the kind of a C status. */
    public static function fromStatus(int $status): self
    {
        return self::tryFrom($status) ?? self::UnknownError;
    }
}

/** The family codes of the C library. */
final class Family
{
    public const LEGENDRE = 0;
    public const CHEBYSHEV_T = 1;
    public const CHEBYSHEV_U = 2;
    public const HERMITE_H = 3;
    public const HERMITE_HE = 4;
    public const LAGUERRE = 5;
    public const GEGENBAUER = 6;
    public const JACOBI = 7;
}

/** A result with more than one number. */
final readonly class ValueDerivative
{
    public function __construct(public float $value, public float $derivative)
    {
    }
}

/** A result with more than one number. */
final readonly class LoHi
{
    public function __construct(public float $lo, public float $hi)
    {
    }
}

/** A result with more than one number. */
final readonly class AlphaBeta
{
    public function __construct(public array|float $alpha, public array|float $beta)
    {
    }
}

/** A result with more than one number. */
final readonly class NodesWeights
{
    public function __construct(public array $nodes, public array $weights)
    {
    }
}

/** A result with more than one number. */
final readonly class ValueDtheta
{
    public function __construct(public float $value, public float $dtheta)
    {
    }
}

/** A result with more than one number. */
final readonly class ReIm
{
    public function __construct(public float $re, public float $im)
    {
    }
}

/** A result with more than one number. */
final readonly class ValueDxDy
{
    public function __construct(public float $value, public float $dx, public float $dy)
    {
    }
}

/** A result with more than one number. */
final readonly class NM
{
    public function __construct(public int $n, public int $m)
    {
    }
}

/** A number with its standard deviation. */
final readonly class Measured
{
    public function __construct(public float $value, public float $stdDev = 0.0)
    {
    }
}

/** A result with a standard deviation and a note. */
final readonly class MeasuredResult
{
    public function __construct(public float $value, public float $stdDev, public int $note)
    {
    }

    /** Return the kind of the note: 0 none, 1 near a limit, 2 unavailable. */
    public function noteKind(): int
    {
        return $this->note & 0xFF;
    }

    /** Return the one-based position of the input of the note, or 0. */
    public function noteInput(): int
    {
        return $this->note >> 8;
    }
}

/** A value and a derivative, each with a standard deviation. */
final readonly class MeasuredPair
{
    public function __construct(public MeasuredResult $value, public MeasuredResult $derivative)
    {
    }
}

/** The result of a propagate call. */
final readonly class Propagated
{
    /**
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<int> $note
     * @param list<float>|null $gradient
     */
    public function __construct(
        public array $value,
        public array $stdDev,
        public array $note,
        public ?array $gradient,
    ) {
    }
}
