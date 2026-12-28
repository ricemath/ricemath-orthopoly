<?php

declare(strict_types=1);

// Errors of the calls, the fields of the exception, and one call of the groups with no replay data.
// E_ALL is on and a notice, a warning or a deprecation stops the program (see lib.php).
require __DIR__ . '/lib.php';

use RiceMath\Orthopoly\ErrorKind;
use RiceMath\Orthopoly\Measured;
use RiceMath\Orthopoly\Orthopoly;
use RiceMath\Orthopoly\OrthopolyException;

/** Run a call that must fail. */
function expectError(callable $call, ErrorKind $kind, string $label): OrthopolyException
{
    try {
        $call();
    } catch (OrthopolyException $e) {
        check($e->kind === $kind, "$label: kind {$e->kind->name}, expected {$kind->name}");
        return $e;
    }
    fail("$label: no error");
}

$e = expectError(static fn () => Orthopoly::legendreP(Orthopoly::maxOrder() + 1, 0.5), ErrorKind::OrderTooLarge, 'order');
check($e->field === 'n' && $e->limit === Orthopoly::maxOrder(), 'order: the fields of the detail');
expectError(static fn () => Orthopoly::legendreP(1, NAN), ErrorKind::InvalidInput, 'nan');
expectError(static fn () => Orthopoly::legendreP(-1, 0.5), ErrorKind::InvalidInput, 'negative order');
expectError(static fn () => Orthopoly::legendrePAll(0.5, 0), ErrorKind::EmptySlice, 'empty');
expectError(static fn () => Orthopoly::familyCheck(99, 0.0, 0.0), ErrorKind::UnknownFamily, 'family');
expectError(static fn () => Orthopoly::stieltjes([0.0, 1.0], [1.0], 1), ErrorKind::LengthMismatch, 'lengths');
expectError(static fn () => Orthopoly::legendrePU(2, new Measured(0.5, -1.0)), ErrorKind::BadStdDev, 'std dev');
expectError(static fn () => Orthopoly::legendrePPropagate(2, [0.5], [0.1], [1.0, 2.0]), ErrorKind::LengthMismatch, 'corr');
expectError(static fn () => Orthopoly::chebyshevSeries([], 0.5), ErrorKind::EmptySlice, 'series');
check(ErrorKind::fromStatus(1234) === ErrorKind::UnknownError, 'an unknown status has the kind UnknownError');

// A call of each group that the transcript does not have.
check(abs(Orthopoly::legendreP(2, 0.5) + 0.125) < 1e-15, 'legendre');
$m = Orthopoly::legendrePU(3, new Measured(0.3, 0.01));
check($m->value === Orthopoly::legendreP(3, 0.3) && $m->stdDev > 0.0 && $m->noteKind() === 0, 'measured');
$p = Orthopoly::legendrePWithDerivativeU(3, new Measured(0.3, 0.01));
check($p->value->value === $m->value, 'measured pair');
$q = Orthopoly::legendrePPropagate(3, [0.3], [0.01], null, true);
check($q->gradient !== null && count($q->gradient) === 1 && $q->stdDev[0] === $m->stdDev, 'propagate');
check(Orthopoly::noteText(1) !== '', 'note text');
check(Orthopoly::statusName(2) !== '' && Orthopoly::version() !== '', 'status name and version');
check(abs(Orthopoly::assocLegendreP(2, 1, 0.5, 0) - Orthopoly::assocLegendreP(2, 1, 0.5, 0)) === 0.0, 'assoc');
check(count(Orthopoly::assocLegendrePAll(3, 0.5, 0, )) === 10, 'assoc table');
$h = Orthopoly::complexSphericalHarmonic(2, 1, 0.5, 0.25, 0);
check(is_finite($h->re) && is_finite($h->im), 'harmonic');
check(abs(Orthopoly::zernikeRadial(2, 0, 1.0) - 1.0) < 1e-12, 'zernike radial');
$nm = Orthopoly::zernikeOsaToNm(4);
check(Orthopoly::zernikeNmToOsa($nm->n, $nm->m) === 4, 'zernike index');
$xs = [0.1, 0.5, -0.4, 0.3, -0.2, 0.6, 0.0, -0.7];
$ys = [0.2, -0.3, 0.4, 0.6, -0.5, 0.0, 0.1, 0.2];
$coeffs = [0.0, 0.5, -0.25, 0.1];
$vals = [];
foreach ($xs as $i => $x) {
    $vals[] = Orthopoly::zernikeWavefront($coeffs, 0, 0, hypot($x, $ys[$i]), atan2($ys[$i], $x));
}
$fit = Orthopoly::zernikeFit(0, 0, $xs, $ys, $vals, 4);
check(abs($fit[1] - 0.5) < 1e-9 && Orthopoly::zernikeFitWorkLen(4) === 25, 'zernike fit');
check(Orthopoly::zernikeRms($coeffs, 0, 0) >= 0.0, 'zernike rms');
echo "errors: all checks passed\n";
