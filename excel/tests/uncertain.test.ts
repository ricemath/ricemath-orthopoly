import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/orthopoly.js";
import { setEngine } from "../src/engine.ts";
import * as plain from "../src/functions.ts";
import * as u from "../src/uncertain.ts";

const EXCEL_SKIPPED_RECURRENCE = new Set<string>([
  "recurrence_gegenbauer_alpha",
  "recurrence_gegenbauer_beta",
  "recurrence_jacobi_alpha",
  "recurrence_jacobi_beta",
  "recurrence_laguerre_alpha",
  "recurrence_laguerre_beta",
]);
const path = "target/wasm/ricemath_orthopoly_wasm.wasm"; /*TMP*/
assert.ok(path, "RICEMATH_ORTHOPOLY_WASM must name the wasm module");
const wrapper = await load(await readFile(path));
setEngine(wrapper);

type Fn = (...args: number[]) => (number | string | Error)[][];
const table = u as unknown as Record<string, Fn>;
const plainTable = plain as unknown as Record<string, (...args: number[]) => unknown>;

const text = await readFile(
  new URL("../../tests/data/uncertain_reference.tsv", import.meta.url),
  "utf8",
);
const close = (got: number, want: number): boolean =>
  Math.abs(got - want) <= 1e-9 * Math.max(1, Math.abs(want));

const sdOf = (g: number[]): number =>
  Math.sqrt(g.reduce((s, gi, i): number => s + (gi * 0.001 * (i + 1)) ** 2, 0));

// Checks a value row; returns 1 when compared, 0 for a near_limit row.
const checkValueRow = (
  line: string,
  row: readonly unknown[],
  gradient: number[],
  plain: unknown,
): number => {
  if (row[2] !== "") return 0; // a near_limit case: its std_dev has a corner term
  assert.equal(row[0], plain, `${line}: value bits`);
  assert.ok(close(Number(row[1]), sdOf(gradient)), `${line}: std_dev`);
  return 1;
};

// Checks a derivative row; returns 1 when compared, 0 for a near_limit row.
const checkDerivativeRow = (
  line: string,
  row: readonly unknown[],
  gradient: number[],
  plain: unknown,
): number => {
  if (row[2] !== "") return 0;
  assert.equal(row[0], plain, `${line}: derivative bits`);
  assert.ok(close(Number(row[1]), sdOf(gradient)), `${line}: derivative std_dev`);
  return 1;
};

// Checks one reference line; returns 1 when it was compared and 0 when it was skipped.
const checkLine = (line: string): number => {
  const [name = "", output = "", n = "", ins = "", grad = ""] = line.split("\t");
  // The wasm build lacks these six recurrence alpha/beta functions; the Rust tests replay them.
  if (EXCEL_SKIPPED_RECURRENCE.has(name)) return 0;
  const inputs = ins.split(",").map(Number);
  const gradient = grad.split(",").map(Number);
  // Independent inputs: variance = sum of (g[i] u[i])^2, with u[i] = 0.001 (i + 1).
  const sd = inputs.map((_, i): number => 0.001 * (i + 1));
  const rows = (table[`${name}_with_derivative_u`] ?? ((): never[] => []))(
    Number(n),
    ...inputs,
    ...sd,
  );
  const single = (table[`${name}_u`] ?? ((): never[] => []))(Number(n), ...inputs, ...sd);
  assert.equal(rows.length, 2, line);
  const plainPair = plainTable[`${name}_with_derivative`]?.(Number(n), ...inputs) as number[][];
  return output === "value"
    ? checkValueRow(line, single[0] ?? [], gradient, plainTable[name]?.(Number(n), ...inputs))
    : checkDerivativeRow(line, rows[1] ?? [], gradient, plainPair[0]?.[1]);
};

await test("Given the reference table, when the _U functions run, then std_dev and value agree", (): void => {
  let checked = 0;
  for (const line of text.split("\n")) {
    if (line === "" || line.startsWith("#")) continue;
    checked += checkLine(line);
  }
  assert.ok(checked > 100, `checked ${String(checked)}`);
});

await test("Given an empty or exact std_dev, when called, then std_dev is 0 and the note is empty", (): void => {
  const row = u.legendre_p_u(5, 0.3, 0)[0] ?? [];
  assert.deepEqual(row, [plain.legendre_p(5, 0.3), 0, ""]);
  assert.deepEqual(u.legendre_p_u(5, 0.3, undefined as unknown as number)[0], row);
});

await test("Given a refused std_dev, when called, then the error names std_dev", (): void => {
  for (const bad of [-0.01, NaN, Infinity]) {
    assert.throws((): unknown => u.legendre_p_u(5, 0.3, bad), /#NUM!.*std_dev/);
  }
  assert.throws(
    (): unknown => u.legendre_p_u(5, 0.3, "a" as unknown as number),
    /#VALUE!.*std_dev/,
  );
  assert.throws((): unknown => u.legendre_p_u(-1, 0.3, 0.01), /#NUM!.*n/);
});

await test("Given x near its limit, when called, then the note holds the near_limit text", (): void => {
  const row = u.gegenbauer_c_u(3, -0.49, 0.3, 0.01, 0)[0] ?? [];
  assert.equal(row[0], plain.gegenbauer_c(3, -0.49, 0.3));
  assert.match(String(row[2]), /near_limit/);
});

await test("Given a derivative function, when called, then two rows: value, derivative", (): void => {
  const rows = u.legendre_p_with_derivative_u(5, 0.3, 0.01);
  assert.equal(rows.length, 2);
  assert.deepEqual(
    rows.map((r): unknown => r[0]),
    plain.legendre_p_with_derivative(5, 0.3)[0],
  );
});
