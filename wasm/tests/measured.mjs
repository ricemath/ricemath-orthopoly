// Measured (value, stdDev) calls of the JavaScript wrapper. Given/When/Then comments name each check.
// The references are tests/data/uncertain_reference.tsv, written by tools/oracle/uncertain_reference.py.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, OrthopolyError } from '../js/orthopoly.js';

const wasmPath = process.argv[2];
const o = await load(wasmPath ? await readFile(wasmPath) : undefined);
const camel = { legendre_p: 'legendreP', chebyshev_t: 'chebyshevT', chebyshev_u: 'chebyshevU', hermite_h: 'hermiteH',
  hermite_he: 'hermiteHe', laguerre_l: 'laguerreL', gen_laguerre_l: 'genLaguerreL', gegenbauer_c: 'gegenbauerC', jacobi_p: 'jacobiP' };
const bits = x => new BigUint64Array(new Float64Array([x]).buffer)[0];
const close = (a, b) => Math.abs(a - b) <= 1e-9 * Math.max(1, Math.abs(b));
const warned = [];
const realWarn = console.warn;
console.warn = m => warned.push(m);
let checks = 0;
const ok = (c, m) => { assert.ok(c, m); checks++; };
const fails = (action, test) => { assert.throws(action, e => e instanceof OrthopolyError && test(e)); checks++; };

// Given the reference rows, when each same-name function runs with measured inputs mixed with plain numbers,
// then the value bits equal the plain result and the gradient agrees with the reference.
const text = await readFile(new URL('../../tests/data/uncertain_reference.tsv', import.meta.url), 'utf8');
for (const line of text.split('\n').filter(l => l && !l.startsWith('#') && !l.startsWith('recurrence_'))) {
  const [name, output, n, inputs, grad] = line.split('\t');
  const xs = inputs.split(',').map(Number), want = grad.split(',').map(Number);
  const fn = camel[name] + (output === 'value' ? '' : 'WithDerivative');
  const plainAll = o.f64[fn](+n, ...xs);
  const plain = output === 'value' ? plainAll : plainAll[1];
  // The first parameter stays a plain number (mixed call); the others are records.
  const mixed = xs.map((v, i) => (i === 0 && xs.length > 1 ? v : { value: v, stdDev: i === xs.length - 1 ? 1e-3 : 0 }));
  const got = o.f64[fn](+n, ...mixed);
  const r = output === 'value' ? got : got[1];
  ok(r !== null && bits(r.value) === bits(plain), `${line}: value bits`);
  r.gradient.forEach((g, i) => ok(close(g, want[i]), `${line}: partial ${i}: ${g} vs ${want[i]}`));
  const exact = o.f64[fn](+n, ...xs.map(v => ({ value: v, stdDev: 0 })));
  const e = output === 'value' ? exact : exact[1];
  ok(e.stdDev === 0 && bits(e.value) === bits(plain), `${line}: all exact`);
}
// Given one measured x, then stdDev is |slope| times stdDev (independent inputs).
{
  const r = o.f64.legendreP(3, { value: 0.3, stdDev: 0.01 });
  ok(close(r.stdDev, Math.abs(r.gradient[0]) * 0.01), 'stdDev from gradient');
  const f32 = o.f32.legendreP(3, { value: 0.3, stdDev: 0.01 });
  ok(Math.fround(f32.value) === f32.value, 'f32 result is single precision');
}
// Given plain numbers, then the plain call keeps its return types and errors.
ok(typeof o.f64.legendreP(3, 0.3) === 'number' && Array.isArray(o.f64.legendrePWithDerivative(3, 0.3)), 'plain types');
fails(() => o.f64.legendreP(3, NaN), e => e.status === 1);
// Given bad stdDev, an Uncertain-like object or a bad nominal value, then the matching error.
for (const sd of [-1, NaN, Infinity]) fails(() => o.f64.legendreP(3, { value: 0.3, stdDev: sd }), e => e.status === 10 && e.input === 'std_dev');
fails(() => o.f64.legendreP(3, { value: 0.3, stdDev: 1, gradient: [1] }), e => /correlation/.test(e.reason));
fails(() => o.f64.legendreP(3, { value: NaN, stdDev: 1 }), e => e.status === 1);
fails(() => o.f64.legendreP(3, { value: 0.3 }), e => e.status === 1);
// Given an interval that reaches the excluded lambda = 0, then near_limit is in warnings and in console.warn
// and the full result is returned.
warned.length = 0;
const w = o.f64.gegenbauerC(4, { value: 0.001, stdDev: 0.01 }, 0.25);
ok(w.warnings.some(x => x.kind === 'near_limit' && x.input === 'lambda') && Number.isFinite(w.stdDev) && w.gradient.length === 2, 'warning');
ok(warned.some(m => m.startsWith('near_limit')), 'console.warn');
// Given a pair result, then each output is a record or null with its reason in unavailable.
const p = o.f64.gegenbauerCWithDerivative(4, { value: 0.001, stdDev: 0.01 }, 0.25);
ok(p.length === 2 && p.every((v, i) => v === null ? p.unavailable.some(u => u.output === ['value', 'derivative'][i]) : v.warnings.length > 0), 'pair');
console.warn = realWarn;

// Given each recurrence row, when the family parameters are measured, then the value and each gradient agree.
{
  let rows = 0;
  for (const line of text.split('\n').filter(l => l.startsWith('recurrence_'))) {
    const [name, output, k, inputs, grad] = line.split('\t');
    const p = inputs.split(',').map(Number), want = grad.split(',').map(Number);
    const kind = name.split('_')[1], which = name.endsWith('_alpha') ? 'alpha' : 'beta';
    const m = v => ({ value: v, stdDev: 1e-3 });
    const family = kind === 'laguerre' ? { name: 'laguerre', alpha: m(p[0]) }
      : kind === 'gegenbauer' ? { name: 'gegenbauer', lambda: m(p[0]) }
        : { name: 'jacobi', alpha: m(p[0]), beta: m(p[1]) };
    const plainFamily = kind === 'laguerre' ? { name: 'laguerre', alpha: p[0] }
      : kind === 'gegenbauer' ? { name: 'gegenbauer', lambda: p[0] } : { name: 'jacobi', alpha: p[0], beta: p[1] };
    const got = o.f64.recurrenceCoefficients(family, +k)[which];
    const plain = o.f64.recurrenceCoefficients(plainFamily, +k)[which];
    ok(got !== null && bits(got.value) === bits(plain), `${line}: value bits`);
    if (output === 'value') ok(close(got.value, want[0]), `${line}: value`);
    else want.forEach((g, i) => ok(close(got.gradient[i], g), `${line}: partial ${i}`));
    rows++;
  }
  ok(rows === 198, `recurrence rows ${rows}`);
}
// Given an invalid measured parameter, then the same error as the other measured calls.
fails(() => o.f64.recurrenceCoefficients({ name: 'jacobi', alpha: { value: -2, stdDev: 0.1 }, beta: 0.5 }, 2), e => e.status === 1);
fails(() => o.f64.recurrenceCoefficients({ name: 'gegenbauer', lambda: { value: 0.5, stdDev: -1 } }, 2), e => e.status === 10);
console.warn = realWarn;
console.log(`measured.mjs: ${checks} checks passed`);
