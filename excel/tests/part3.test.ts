import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/orthopoly.js";
import { setEngine } from "../src/engine.ts";
import * as f from "../src/functions.ts";

const path = process.env.RICEMATH_ORTHOPOLY_WASM;
assert.ok(path, "RICEMATH_ORTHOPOLY_WASM must name the wasm module");
const w = (await load(await readFile(path))).f64;
setEngine(await load(await readFile(path)));
type Rows = number[][];
const zeros = (n: number): Rows => Array.from({ length: n }, (): number[] => [0]);
const col = (v: ArrayLike<number>): Rows => Array.from(v, (x: number): number[] => [x]);
const two = (r: { nodes: ArrayLike<number>; weights: ArrayLike<number> }): Rows =>
  Array.from(r.nodes, (x: number, i: number): number[] => [x, r.weights[i] ?? NaN]);

await test("Given two inputs, when scalar functions run, then they equal the wrapper bits", (): void => {
  for (const [n, x] of [
    [3, 0.3],
    [9, -1.25],
  ] as const) {
    assert.equal(f.laguerre_l(n, x), w.laguerreL(n, x));
    assert.equal(f.gen_laguerre_l(n, 0.5, x), w.genLaguerreL(n, 0.5, x));
    assert.deepEqual(f.gen_laguerre_l_with_derivative(n, 0.5, x), [
      w.genLaguerreLWithDerivative(n, 0.5, x),
    ]);
    assert.equal(f.legendre_p(n, x), w.legendreP(n, x));
    assert.deepEqual(f.legendre_p_with_derivative(n, x), [w.legendrePWithDerivative(n, x)]);
    assert.deepEqual(f.legendre_p_all(x, zeros(n)), col(w.legendrePAll(x, n)));
    assert.deepEqual(f.laguerre_l_all(x, zeros(n)), col(w.laguerreLAll(x, n)));
    assert.deepEqual(f.gen_laguerre_l_all(0.5, x, zeros(n)), col(w.genLaguerreLAll(0.5, x, n)));
    assert.equal(f.chebyshev_series(col([1, 2, n]), x), w.chebyshevSeries([1, 2, n], x));
    assert.equal(f.legendre_series(col([1, 2, n]), x), w.legendreSeries([1, 2, n], x));
  }
});

await test("Given two sizes, when rules are built, then they equal the wrapper bits", (): void => {
  for (const n of [3, 8]) {
    const [z, y, v] = [zeros(n), zeros(n), zeros(n)];
    assert.deepEqual(f.gauss_legendre(z, y), two(w.gaussLegendre(n)));
    assert.deepEqual(f.gauss_lobatto_legendre(z, y), two(w.gaussLobattoLegendre(n)));
    assert.deepEqual(f.gauss_radau_legendre(z, y), two(w.gaussRadauLegendre(n)));
    assert.deepEqual(f.gauss_hermite(z, y, v), two(w.gaussHermite(n)));
    assert.deepEqual(f.gauss_hermite_e(z, y, v), two(w.gaussHermiteE(n)));
    assert.deepEqual(f.gauss_laguerre(z, y, v), two(w.gaussLaguerre(n)));
    assert.deepEqual(f.gauss_gen_laguerre(0.5, z, y, v), two(w.gaussGenLaguerre(0.5, n)));
    assert.deepEqual(f.gauss_gegenbauer(1.5, z, y, v), two(w.gaussGegenbauer(1.5, n)));
    assert.deepEqual(f.gauss_jacobi(0.5, 1.5, z, y, v), two(w.gaussJacobi(0.5, 1.5, n)));
    const t = w.recurrenceTable({ name: "jacobi", alpha: 0.5, beta: 1.5 }, n);
    assert.deepEqual(
      f.recurrence_table(7, z, y, 0.5, 1.5),
      two({ nodes: t.alpha, weights: t.beta }),
    );
  }
  const c = w.recurrenceCoefficients({ name: "laguerre", alpha: 0.5 }, 4);
  assert.deepEqual(f.recurrence_coefficients(5, 4, 0.5), [[c.alpha, c.beta]]);
  const d = w.recurrenceCoefficients({ name: "hermiteHe" }, 2);
  assert.deepEqual(f.recurrence_coefficients(4, 2), [[d.alpha, d.beta]]);
});

await test("Given one bad input per module, when called, then Excel errors appear", (): void => {
  assert.throws((): number => f.legendre_p(-1, 0), /#NUM!.*n/);
  assert.throws((): number => f.gen_laguerre_l(1, -2, 0), /#NUM!/);
  assert.throws((): Rows => f.laguerre_l_all(0, []), /#VALUE!/);
  assert.throws((): Rows => f.gauss_legendre(zeros(2), zeros(3)), /#VALUE!.*weights/);
  assert.throws((): Rows => f.gauss_lobatto_legendre(zeros(1), zeros(1)), /#NUM!/);
  assert.throws((): Rows => f.recurrence_coefficients(9, 1), /#VALUE!.*family/);
  assert.throws((): Rows => f.gauss_jacobi(-2, 0, zeros(2), zeros(2), zeros(2)), /#NUM!/);
  assert.throws((): number => f.chebyshev_series([], 0), /#VALUE!/);
});
