<?php

declare(strict_types=1);

namespace RiceMath\Orthopoly;

/** The error of a call: the kind and the fields of the C error detail. */
final class OrthopolyException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        string $message,
        public readonly string $field = '',
        public readonly string $reason = '',
        public readonly int $value = 0,
        public readonly int $limit = 0,
    ) {
        parent::__construct($message, $kind->value);
    }
}
