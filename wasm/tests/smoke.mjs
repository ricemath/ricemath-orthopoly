import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, OrthopolyError } from '../js/orthopoly.js';

let checks = 0;
function equal(actual, expected, label) {
  assert.deepEqual(actual, expected, label);
  checks++;
}
function near(actual, expected, tol, label) {
  assert.ok(Number.isFinite(actual) && Math.abs(actual - expected) <= tol,
    `${label}: ${actual} differs from ${expected} by more than ${tol}`);
  checks++;
}
function raises(action, fields, label) {
  assert.throws(action, error => {
    assert.ok(error instanceof OrthopolyError, `${label}: expected OrthopolyError`);
    for (const [key, value] of Object.entries(fields)) assert.equal(error[key], value, `${label}: ${key}`);
    return true;
  }, label);
  checks++;
}
function bits(array) {
  return new Uint8Array(array.buffer, array.byteOffset, array.byteLength).slice();
}
try {
  assert.equal(process.argv.length, 3, 'usage: node wasm/tests/smoke.mjs <module.wasm>');
  const module = await WebAssembly.compile(await readFile(process.argv[2]));
  equal(WebAssembly.Module.imports(module), [], 'module imports');
  const o = await load(module);
  const cargo = await readFile(new URL('../../Cargo.toml', import.meta.url), 'utf8');
  const version = cargo.match(/^version\s*=\s*"([^"]+)"/m);
  assert.ok(version, 'root Cargo.toml version missing');
  equal(o.version, version[1], 'version');
  equal(o.maxOrder, 1048576, 'maxOrder');
  for (const [precision, ArrayType, tol] of [['f64', Float64Array, 1e-12], ['f32', Float32Array, 1e-5]]) {
    const r = o[precision];
    equal(Object.keys(r).length, 174, `${precision} routine count`);
    const evaluations = [
      ['legendreP', [], -0.4375], ['chebyshevT', [], -1], ['chebyshevU', [], -1],
      ['hermiteH', [], -5], ['hermiteHe', [], -1.375], ['laguerreL', [], -0.875 / 6],
      ['genLaguerreL', [0], r.laguerreL(3, 0.5)],
      ['gegenbauerC', [1], r.chebyshevU(3, 0.5)],
      ['jacobiP', [0, 0], r.legendreP(3, 0.5)],
    ];
    for (const [name, params, expected] of evaluations) {
      const value = r[name](3, ...params, 0.5);
      near(value, expected, tol, `${precision} ${name}`);
      near(r[name + 'WithDerivative'](3, ...params, 0.5)[0], value, tol, `${name} derivative value`);
      const all = r[name + 'All'](...params, 0.5, 4);
      assert.ok(all instanceof ArrayType, `${name}All array type`);
      equal(all.length, 4, `${name}All count`);
      near(all[3], value, tol, `${name}All value`);
    }
    near(r.legendrePWithDerivative(3, 0.5)[1], 0.375, tol, 'Legendre derivative');
    const legendre = { name: 'legendre' };
    const rules = [
      ['gaussLegendre', [], legendre],
      ['gaussChebyshevT', [], { name: 'chebyshevT' }],
      ['gaussChebyshevU', [], { name: 'chebyshevU' }],
      ['gaussLobattoLegendre', [], legendre], ['gaussRadauLegendre', [], legendre],
      ['gaussHermite', [], { name: 'hermiteH' }], ['gaussHermiteE', [], { name: 'hermiteHe' }],
      ['gaussLaguerre', [], { name: 'laguerre', alpha: 0 }],
      ['gaussGenLaguerre', [0.5], { name: 'laguerre', alpha: 0.5 }],
      ['gaussGegenbauer', [0.75], { name: 'gegenbauer', lambda: 0.75 }],
      ['gaussJacobi', [0.5, -0.25], { name: 'jacobi', alpha: 0.5, beta: -0.25 }],
    ];
    for (const [name, params, family] of rules) {
      const { nodes, weights } = r[name](...params, 5);
      assert.ok(nodes instanceof ArrayType && weights instanceof ArrayType, `${name} array types`);
      checks++;
      equal(nodes.length, 5, `${name} nodes length`);
      equal(weights.length, 5, `${name} weights length`);
      for (let i = 0; i < 5; i++) {
        assert.ok(Number.isFinite(nodes[i]) && (i === 0 || nodes[i] > nodes[i - 1]), `${name} rising nodes`);
        assert.ok(weights[i] > 0, `${name} positive weights`);
        checks += 2;
      }
      const mass = r.recurrenceCoefficients(family, 0).beta;
      near(weights.reduce((a, b) => a + b, 0), mass, 8 * tol * Math.abs(mass), `${name} mass`);
    }
    const table = r.recurrenceTable(legendre, 5);
    const from = r.gaussFromRecurrence(table.alpha, table.beta);
    const reference = r.gaussLegendre(5);
    for (const key of ['nodes', 'weights']) {
      for (let i = 0; i < 5; i++) near(from[key][i], reference[key][i], 8 * tol, `recurrence ${key}`);
    }
    near(r.chebyshevSeries([1, 2, 3], 0.5), 0.5, tol, 'Chebyshev series');
    near(r.legendreSeries([1, 2, 3], 0.5), 1.625, tol, 'Legendre series');
    for (const name of ['stieltjes', 'lanczos']) {
      const result = r[name]([-1, 1], [1, 1], 2);
      for (let i = 0; i < 2; i++) {
        near(result.alpha[i], 0, tol, `${name} alpha`);
        near(result.beta[i], 2 - i, tol, `${name} beta`);
      }
    }
    equal(r.familySupport({ name: 'laguerre', alpha: 0 }), [0, Infinity], 'Laguerre support');
    equal(r.familyIsSymmetric({ name: 'jacobi', alpha: 2, beta: 2 }), true, 'Jacobi symmetry');
    equal(r.familyCheck(legendre), undefined, 'familyCheck');
    const failures = [
      [() => r.gegenbauerC(3, 0, 0.5), { status: 1, code: 'invalid_input', input: 'lambda' }],
      [() => r.legendreP(3, NaN), { status: 1, input: 'x' }],
      [() => r.legendreP(o.maxOrder + 1, 0.5), { status: 2, value: o.maxOrder + 1, limit: o.maxOrder }],
      [() => r.gaussLegendre(0), { status: 4 }],
      [() => r.gaussLobattoLegendre(1), { status: 1 }],
      [() => r.familyCheck({ name: 'other' }), { status: 9 }],
      [() => r.stieltjes([-1, 1], [1, 1], 3), { status: 3 }],
      [() => r.legendreP(1.5, 0.5), { status: 1 }],
      [() => r.legendrePAll(0.5, -1), { status: 1 }],
      [() => r.legendrePAll(0.5, o.maxOrder + 2), { status: 2 }],
    ];
    failures.forEach(([action, fields], i) => raises(action, fields, `${precision} error ${i}`));
    // SVERIF D5: payload of each reachable status, utility shapes, independent calls.
    const first = r.legendreP(2, 0.5);
    equal([typeof first, typeof o.version, typeof o.maxOrder], ['number', 'string', 'number'], 'utility shapes');
    equal(r.familySupport(legendre), [-1, 1], `${precision} support shape`);
    equal(r.familyIsSymmetric(legendre), true, `${precision} symmetry shape`);
    for (const fields of [
      [() => r.legendreP(2, NaN), { status: 1, code: 'invalid_input', input: 'x', reason: 'must be finite', value: 0, limit: 0 }],
      [() => r.legendreP(o.maxOrder + 1, 0.5), { status: 2, code: 'order_too_large', input: 'n' }],
      [() => r.stieltjes([-1, 1], [1, 1], 3), { status: 3, code: 'length_mismatch' }],
      [() => r.gaussLegendre(0), { status: 4, code: 'empty_slice' }],
      [() => r.stieltjes([0, 0], [1, 1], 2), { status: 5, code: 'no_convergence' }],
      [() => r.familyCheck({ name: 'other' }), { status: 9, code: 'unknown_family' }],
    ]) {
      raises(fields[0], fields[1], `${precision} payload ${fields[1].status}`);
      equal(r.legendreP(2, 0.5), first, `${precision} call after error`);
    }
    const before = { nodes: bits(reference.nodes), weights: bits(reference.weights) };
    const round = () => {
      r.gaussJacobi(0.5, -0.25, 64);
      raises(() => r.gaussLobattoLegendre(1), { status: 1 }, 'memory loop error');
    };
    for (let i = 0; i < 100; i++) round();
    const warmedBytes = o.exports.memory.buffer.byteLength;
    for (let i = 0; i < 20000; i++) round();
    equal(o.exports.memory.buffer.byteLength, warmedBytes, `${precision} memory stable after warmup`);
    const after = r.gaussLegendre(5);
    for (const key of ['nodes', 'weights']) equal(bits(after[key]), before[key], `${precision} ${key} bits after loop`);
    const large = r.gaussLegendre(2000);
    equal(large.nodes.length, 2000, `${precision} large nodes`);
    equal(large.weights.length, 2000, `${precision} large weights`);
    assert.ok(large.nodes instanceof ArrayType && large.weights instanceof ArrayType, 'large rule array types');
    near(large.weights.reduce((a, b) => a + b, 0), 2, 8 * tol * 2, 'large rule mass');
  }
  console.log(`wasm smoke: ${checks} checks passed`);
} catch (error) {
  console.error(`wasm smoke failed: ${error.message}`);
  process.exitCode = 1;
}
