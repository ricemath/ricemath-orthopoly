import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/orthopoly.js";
import { setEngine } from "../src/engine.ts";
import * as plain from "../src/functions.ts";
import * as u from "../src/uncertain.ts";

const path = process.env.RICEMATH_ORTHOPOLY_WASM;
assert.ok(path, "RICEMATH_ORTHOPOLY_WASM must name the wasm module");
const wrapper = await load(await readFile(path));
setEngine(wrapper);

type Fn = (...args: number[]) => (number | string | Error)[][];
const table = u as unknown as Record<string, Fn>;
const plainTable = plain as unknown as Record<string, (...args: number[]) => unknown>;

const text = await readFile(new URL("../../tests/data/uncertain_reference.tsv", import.meta.url), "utf8");
const close = (got: number, want: number): boolean =>
  Math.abs(got - want) <= 1e-9 * Math.max(1, Math.abs(want));

await test("Given the reference table, when the _U functions run, then std_dev and value agree", (): void => {
  let checked = 0;
  let value: { name: string; n: number; ins: number[]; grad: number[] } | undefined;
  for (const line of text.split("\n")) {
    if (line === "" || line.startsWith("#")) continue;
    const [name = "", output = "", n = "", ins = "", grad = ""] = line.split("\t");
    const inputs = ins.split(",").map(Number);
    const gradient = grad.split(",").map(Number);
    if (output === "value") value = { name, n: Number(n), ins: inputs, grad: gradient };
    // Independent inputs: variance = sum of (g[i] u[i])^2, with u[i] = 0.01 for each input.
    const sd = inputs.map((): number => 0.01);
    const fn = table[`${name}_u`];
    const withDerivative = table[`${name}_with_derivative_u`];
    assert.ok(fn && withDerivative, name);
    if (output === "value") {
      const row = fn(Number(n), ...inputs, ...sd)[0] ?? [];
      const want = Math.sqrt(gradient.reduce((s, g): number => s + (g * 0.01) ** 2, 0));
      assert.equal(row[0], plainTable[name]?.(Number(n), ...inputs), `${line}: value bits`);
      assert.ok(typeof row[1] === "number" && close(row[1], want), `${line}: std_dev`);
      checked++;
    } else if (value) {
      const rows = withDerivative(Number(n), ...inputs, ...sd);
      const row = rows[1] ?? [];
      const want = Math.sqrt(gradient.reduce((s, g): number => s + (g * 0.01) ** 2, 0));
      // The row may be a jump (#N/A); the reference gradient is then not a std_dev check.
      if (typeof row[1] === "number") assert.ok(close(row[1], want), `${line}: derivative std_dev`);
      checked++;
    }
  }
  assert.ok(checked > 100, `checked ${checked}`);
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
  assert.throws((): unknown => u.legendre_p_u(5, 0.3, "a" as unknown as number), /#VALUE!.*std_dev/);
  assert.throws((): unknown => u.legendre_p_u(-1, 0.3, 0.01), /#NUM!.*n/);
});

await test("Given x near its limit, when called, then the note holds the near_limit text", (): void => {
  const row = u.legendre_p_u(5, 0.999, 0.01)[0] ?? [];
  assert.equal(row[0], plain.legendre_p(5, 0.999));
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
