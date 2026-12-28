<?php

declare(strict_types=1);

namespace RiceMath\Orthopoly;

/** Make one call of the C library from a spec of Specs.php. */
final class Runtime
{
    /** @var array<string, array<mixed>>|null */
    private static ?array $specs = null;

    /**
     * Call a C function.
     *
     * @param list<mixed> $args the PHP arguments, in the order of the PHP method
     */
    public static function call(string $name, array $args): mixed
    {
        self::$specs ??= require __DIR__ . '/Specs.php';
        [$status, $kind, $cls, $roles] = self::$specs[$name];
        $ffi = Library::ffi();
        $vars = [];
        $vals = self::consume($name, $roles, $args, $vars);
        $c = [];
        $outs = [];
        $detail = null;
        foreach ($roles as $i => $r) {
            $arg = self::argument($ffi, $name, $r, $vals[$i] ?? null, $vars, $outs);
            if ($r[0] === 'detail') {
                $detail = $arg;
            }
            array_push($c, ...($r[0] === 'prop' ? $arg : [$arg]));
        }
        $result = $ffi->$name(...$c);
        if ($status === 'string') {
            return \FFI::string($result);
        }
        if ($status === 'size') {
            return (int) $result;
        }
        if ($result !== 0) {
            throw self::error($name, $result, $detail);
        }
        return self::collect($kind, $cls, $outs, $vars);
    }

    /**
     * Read the PHP arguments, check them and compute the lengths.
     *
     * @param array<mixed> $roles
     * @param array<mixed> $args
     * @param array<string, int|float> $vars
     * @return array<int, mixed>
     */
    private static function consume(string $name, array $roles, array $args, array &$vars): array
    {
        $vals = [];
        $at = 0;
        foreach ($roles as $i => $r) {
            if ($r[0] === 'prop') {
                $vals[$i] = array_slice($args, $at, 4);
                $at += 4;
            } elseif (in_array($r[0], ['in', 'ulen', 'arrin', 'min'], true)) {
                $vals[$i] = $args[$at++];
            }
            if (in_array($r[0], ['in', 'ulen'], true)) {
                self::checkCount($name, $r, $vals[$i]);
                $vars[$r[count($r) - 1]] = $vals[$i];
            }
            if ($r[0] === 'arrin') {
                $n = count($vals[$i]);
                if (isset($vars[$r[3]]) && $vars[$r[3]] !== $n) {
                    throw new OrthopolyException(
                        ErrorKind::LengthMismatch,
                        "$name: the arrays have different lengths",
                        $r[2],
                        '',
                        $n,
                        $vars[$r[3]],
                    );
                }
                $vars[$r[3]] = $n;
            }
        }
        foreach ($roles as $r) {
            if ($r[0] === 'clen') {
                $vars[$r[1]] = self::evaluate($r[2], $vars);
            }
        }
        return $vals;
    }

    private static function checkCount(string $name, array $role, mixed $value): void
    {
        $unsigned = ['size_t', 'uint32_t'];
        if (is_int($value) && $value < 0 && ($role[0] === 'ulen' || in_array($role[1], $unsigned, true))) {
            throw new OrthopolyException(
                ErrorKind::InvalidInput,
                "$name: the number {$role[count($role) - 1]} must be 0 or more",
                $role[count($role) - 1],
                'negative count',
            );
        }
    }

    /** @param array<string, int|float> $vars */
    private static function evaluate(string $expr, array $vars): int
    {
        if (isset($vars[$expr])) {
            return (int) $vars[$expr];
        }
        return match (true) {
            $expr === '2*n' => 2 * (int) $vars['n'],
            $expr === 'tri:lmax' => ((int) $vars['lmax'] + 1) * ((int) $vars['lmax'] + 2) >> 1,
            default => ((int) $vars['ncoeffs'] + 1) ** 2,
        };
    }

    /**
     * Build the C argument of one role.
     *
     * @param array<mixed> $r
     * @param array<string, int|float> $vars
     * @param list<array<mixed>> $outs
     */
    private static function argument(\FFI $ffi, string $name, array $r, mixed $val, array $vars, array &$outs): mixed
    {
        switch ($r[0]) {
            case 'in':
            case 'ulen':
                return $val;
            case 'clen':
                return $vars[$r[1]];
            case 'arrin':
                $buf = $ffi->new($r[1] . '[' . max(1, count($val)) . ']');
                foreach (array_values($val) as $k => $v) {
                    $buf[$k] = $v;
                }
                return $buf;
            case 'min':
                $s = $ffi->new($r[1]);
                $s->value = $val->value;
                $s->std_dev = $val->stdDev;
                return $s;
            case 'out':
            case 'mout':
                $buf = $ffi->new($r[1] . '[1]');
                $outs[] = [$r, $buf, 1];
                return $buf;
            case 'arrout':
            case 'work':
                $n = self::evaluate($r[0] === 'work' ? $r[2] : $r[3], $vars);
                $buf = $ffi->new($r[1] . '[' . max(1, $n) . ']');
                if ($r[0] === 'arrout') {
                    $outs[] = [$r, $buf, $n];
                }
                return $buf;
            case 'prop':
                return self::propagate($ffi, $name, $r, $val, $outs);
            default:
                return $ffi->new('rm_orthopoly_error[1]');
        }
    }

    /**
     * Build the C arguments of a propagate call.
     *
     * @param array<mixed> $r
     * @param array<mixed> $val
     * @param list<array<mixed>> $outs
     * @return list<mixed>
     */
    private static function propagate(\FFI $ffi, string $name, array $r, array $val, array &$outs): array
    {
        [$value, $sd, $corr, $grad] = $val;
        $t = $r[1];
        $n = count($value);
        $k = (int) $r[2];
        if (count($sd) !== $n || ($corr !== null && count($corr) !== $n * $n)) {
            throw new OrthopolyException(
                ErrorKind::LengthMismatch,
                "$name: value, stdDev and corr have lengths that do not fit",
                'corr',
                '',
                count($corr ?? $sd),
                $corr === null ? $n : $n * $n,
            );
        }
        $in = [$ffi->new($t . '[' . max(1, $n) . ']'), $ffi->new($t . '[' . max(1, $n) . ']')];
        foreach (array_values($value) as $i => $v) {
            $in[0][$i] = $v;
            $in[1][$i] = $sd[$i];
        }
        $c = null;
        if ($corr !== null) {
            $c = $ffi->new($t . '[' . max(1, $n * $n) . ']');
            foreach (array_values($corr) as $i => $v) {
                $c[$i] = $v;
            }
        }
        $ov = $ffi->new($t . '[' . $k . ']');
        $os = $ffi->new($t . '[' . $k . ']');
        $on = $ffi->new('uint32_t[' . $k . ']');
        $og = $grad ? $ffi->new($t . '[' . ($k * max(1, $n)) . ']') : null;
        $outs[] = [['prop', $k, $grad ? $k * $n : 0], [$ov, $os, $on, $og], $k];
        return [$in[0], $in[1], $c, $ov, $os, $on, $og];
    }

    /** @param list<array<mixed>> $outs */
    private static function collect(string $kind, string $cls, array $outs, array $vars): mixed
    {
        if ($kind === 'void') {
            return null;
        }
        $values = [];
        foreach ($outs as [$r, $buf, $n]) {
            $values[] = match ($r[0]) {
                'out' => $buf[0],
                'mout' => self::measured($buf[0], str_contains($r[1], 'pair')),
                'prop' => self::gradient($r, $buf),
                default => self::listOf($buf, $n),
            };
        }
        if (in_array($kind, ['mpair', 'mone', 'prop', 'one'], true)) {
            return $values[0];
        }
        $class = __NAMESPACE__ . '\\' . $cls;
        return new $class(...$values);
    }

    private static function measured(mixed $cell, bool $pair): MeasuredPair|MeasuredResult
    {
        if ($pair) {
            return new MeasuredPair(self::measured($cell->value, false), self::measured($cell->derivative, false));
        }
        return new MeasuredResult($cell->value, $cell->std_dev, $cell->note);
    }

    /** @return list<float|int> */
    private static function listOf(mixed $buf, int $n): array
    {
        $out = [];
        for ($i = 0; $i < $n; ++$i) {
            $out[] = $buf[$i];
        }
        return $out;
    }

    private static function gradient(array $r, array $bufs): Propagated
    {
        $k = $r[1];
        $grad = $r[2] > 0 ? self::listOf($bufs[3], $r[2]) : null;
        return new Propagated(
            self::listOf($bufs[0], $k),
            self::listOf($bufs[1], $k),
            self::listOf($bufs[2], $k),
            $grad,
        );
    }

    private static function error(string $name, int $status, mixed $detail): OrthopolyException
    {
        $kind = ErrorKind::fromStatus($status);
        $d = $detail === null ? null : $detail[0];
        $field = $d === null ? '' : \FFI::string($d->name);
        $reason = $d === null ? '' : \FFI::string($d->reason);
        $label = $kind->name . ($field === '' ? '' : " ($field)") . ($reason === '' ? '' : ": $reason");
        return new OrthopolyException(
            $kind,
            "$name failed with status $status, $label",
            $field,
            $reason,
            $d === null ? 0 : (int) $d->value,
            $d === null ? 0 : (int) $d->limit,
        );
    }
}
