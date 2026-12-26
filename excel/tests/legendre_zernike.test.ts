import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/orthopoly.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import * as f from "../src/legendre_zernike.ts";

const wasmPath = process.env.RICEMATH_ORTHOPOLY_WASM;
assert.ok(wasmPath, "RICEMATH_ORTHOPOLY_WASM must name the wasm module");
setEngine(await load(await readFile(wasmPath)));
setErrorFactory((code, message): Error => Object.assign(new Error(message), { code }));

const fixture = (name: string, kind: string): string[][] =>
  readFileSync(new URL(`../../tests/fixtures/${name}.tsv`, import.meta.url), "utf8")
    .split("\n")
    .filter((line: string): boolean => line !== "" && !line.startsWith("#"))
    .map((line: string): string[] => line.split("\t"))
    .filter((fields: string[]): boolean => fields[0] === kind);
const number = (text: string | undefined): number => (text === "pi" ? Math.PI : Number(text));
/** Take an item of a list or fail the test. */
function need<T>(list: T[], at: number): T {
  const item = list[at];
  assert.ok(item !== undefined);
  return item;
}
let compared = 0;
const failures: string[] = [];
/** Compare with the tolerance of the Rust test: relative `rel` plus absolute `abs`, widened by `slack`. */
function near(what: string, got: number, want: number, rel: number, abs: number, slack = 1): void {
  compared++;
  if (!(Math.abs(got - want) / (Math.abs(want) * rel + abs) / slack <= 1)) {
    failures.push(`${what}: got ${String(got)}, want ${String(want)}`);
  }
}

// Scenario 'legendre and zernike replay'
await test("Given the Legendre reference file, when each Excel function replays it, then values match", (): void => {
  const plain = [f.assoc_legendre_p, f.assoc_legendre_p_orthonormal, f.assoc_legendre_p_schmidt];
  const slope = [
    f.assoc_legendre_p_with_dtheta,
    f.assoc_legendre_p_orthonormal_with_dtheta,
    f.assoc_legendre_p_schmidt_with_dtheta,
  ];
  for (const kind of ["val", "dth"]) {
    for (const row of fixture("assoc_legendre", kind)) {
      const l = Number(row[1]);
      const m = Number(row[2]);
      const arg = number(row[3]);
      for (let k = 0; k < 3; k++) {
        if (row[4 + k] === "NA") continue;
        for (const phase of [0, 1]) {
          const want = number(row[4 + k]) * (phase === 1 && m % 2 === 1 ? -1 : 1);
          const slack =
            kind === "val" ? (l >= 200 && Math.abs(arg) > 0.99 ? 50 : 1) : l >= 200 ? 50 : 1;
          const got =
            kind === "val"
              ? need(plain, k)(l, m, arg, phase)
              : (need(slope, k)(l, m, arg, phase)[0]?.[1] ?? NaN);
          near(
            `legendre ${kind} ${String(k)} ${String(l)} ${String(m)} ${row[3] ?? ""}`,
            got,
            want,
            2e-11,
            1e-14,
            slack,
          );
        }
      }
    }
  }
});

await test("Given the Zernike reference file, when each Excel function replays it, then values match", (): void => {
  for (const row of fixture("zernike", "rad")) {
    const n = Number(row[1]);
    const m = Number(row[2]);
    const rho = number(row[3]);
    const [value = NaN, slopeValue = NaN] = f.zernike_radial_with_derivative(n, m, rho)[0] ?? [];
    near(`radial ${String(n)} ${String(m)}`, value, number(row[4]), 1e-10, 1e-12);
    near(`radial slope ${String(n)} ${String(m)}`, slopeValue, number(row[5]), 1e-10, 1e-12);
    assert.equal(f.zernike_radial(n, -m, rho), value);
  }
  for (const row of fixture("zernike", "xy")) {
    const n = Number(row[1]);
    const m = Number(row[2]);
    const x = number(row[3]);
    const y = number(row[4]);
    for (const norm of [0, 1]) {
      const want = row.slice(5 + 3 * norm, 8 + 3 * norm).map(number);
      const got = f.zernike_with_gradient(n, m, x, y, norm)[0] ?? [];
      got.forEach((v: number, i: number): void => {
        near(
          `zernike ${String(norm)} ${String(n)} ${String(m)} #${String(i)}`,
          v,
          want[i] ?? NaN,
          1e-10,
          1e-12,
        );
      });
      near(
        `zernike polar ${String(n)} ${String(m)}`,
        f.zernike(n, m, Math.hypot(x, y), Math.atan2(y, x), norm),
        want[0] ?? NaN,
        1e-10,
        1e-12,
      );
    }
  }
  for (const row of fixture("zernike", "ms")) {
    const n = Number(row[1]);
    const m = Number(row[2]);
    const j = f.zernike_nm_to_osa(n, m);
    const coeffs = Array.from({ length: j + 1 }, (_: unknown, i: number): number[] => [
      i === j ? 1 : 0,
    ]);
    near(
      `mean square ${String(n)} ${String(m)}`,
      f.zernike_rms_total(coeffs, 0, 0) ** 2,
      number(row[4]),
      1e-12,
      0,
    );
  }
  assert.deepEqual(failures.slice(0, 10), []);
  assert.ok(compared > 1000);
});

await test("Given the other functions, when called, then they agree with the plain ones", (): void => {
  const table = f.assoc_legendre_p_all(4, 0.3);
  assert.equal(table.length, 15);
  assert.equal(table[7]?.[0], f.assoc_legendre_p(3, 1, 0.3));
  assert.equal(f.assoc_legendre_p_schmidt_all(3, 0.3, 1).length, 10);
  assert.equal(f.assoc_legendre_p_orthonormal_all(3, 0.3).length, 10);
  const [re = NaN, im = NaN] = f.complex_spherical_harmonic(3, 2, 0.7, 0.4)[0] ?? [];
  assert.ok(Number.isFinite(re) && Number.isFinite(im));
  assert.ok(Number.isFinite(f.real_spherical_harmonic(3, -2, 0.7, 0.4)));
  assert.deepEqual(f.zernike_osa_to_nm(4), [[2, 0]]);
  assert.equal(f.zernike_nm_to_osa(2, 0), 4);
  assert.deepEqual(f.zernike_noll_to_nm(4), [[2, 0]]);
  assert.equal(f.zernike_nm_to_noll(2, 0), 4);
  const coeffs = [[0], [0], [0], [0], [0.5]];
  const value = f.zernike_wavefront(coeffs, 0.5, 0.2, 0, 0);
  const grad = f.zernike_wavefront_with_gradient(coeffs, 0.5, 0, 0, 0)[0] ?? [];
  assert.equal(grad[0], value);
  assert.ok(f.zernike_rms(coeffs, 0, 0) > 0);
  const xs = [[0], [0.5], [-0.5], [0], [0.25], [-0.25]];
  const ys = [[0], [0], [0], [0.5], [0.25], [-0.25]];
  const values = xs.map((_: number[], i: number): number[] => [
    0.5 * f.zernike(2, 0, Math.hypot(xs[i]?.[0] ?? 0, ys[i]?.[0] ?? 0), 0, 0),
  ]);
  const fit = f.zernike_fit(xs, ys, values, 5, 0, 0);
  assert.equal(fit.length, 5);
  assert.ok(Math.abs((fit[4]?.[0] ?? NaN) - 0.5) < 1e-9);
});

// Scenario 'legendre and zernike invalid input'
await test("Given invalid input, when an Excel function is called, then it gives the Excel error and no other exception", (): void => {
  const bad: [() => unknown, string][] = [
    [(): unknown => f.assoc_legendre_p(2, 3, 0.5), "#NUM!"],
    [(): unknown => f.assoc_legendre_p(2, 1, 2), "#NUM!"],
    [(): unknown => f.assoc_legendre_p(2, 1, 0.5, 7), "#NUM!"],
    [(): unknown => f.assoc_legendre_p(2.5, 1, 0.5), "#NUM!"],
    [(): unknown => f.assoc_legendre_p_all(4294967295, 0.5), "#VALUE!"],
    [(): unknown => f.real_spherical_harmonic(2, 3, 0.5, 0.5), "#NUM!"],
    [(): unknown => f.zernike_radial(2, 0, 1.5), "#NUM!"],
    [(): unknown => f.zernike(2, 1, 0.5, 0.5), "#NUM!"],
    [(): unknown => f.zernike(2, 0, 0.5, 0.5, 9), "#NUM!"],
    [(): unknown => f.zernike_rms([], 0, 1), "#VALUE!"],
    [(): unknown => f.zernike_fit([[0.1]], [[0.1], [0.2]], [[1]], 1), "#VALUE!"],
    [(): unknown => f.zernike_nm_to_osa(1, 2), "#NUM!"],
    [(): unknown => f.zernike_osa_to_nm(-1), "#NUM!"],
  ];
  for (const [run, code] of bad) {
    assert.throws(
      run,
      (e: unknown): boolean => e instanceof Error && "code" in e && e.code === code,
      code,
    );
  }
});
