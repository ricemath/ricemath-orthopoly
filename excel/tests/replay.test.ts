import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/orthopoly.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import * as special from "../src/legendre_zernike.ts";
import { fromBits, readFixture, readResults, toBits } from "./lib/fixtures.ts";
type Bound = (...args: unknown[]) => unknown;
const bound: Record<string, unknown> = { ...functions, ...special };
const resultsPath = process.env.RICEMATH_ORTHOPOLY_RESULTS;
const wasmPath = process.env.RICEMATH_ORTHOPOLY_WASM;
await test("Given no results file, when the replay starts, then it fails", (): void => {
  assert.ok(resultsPath, "RICEMATH_ORTHOPOLY_RESULTS must name the results file");
  assert.ok(wasmPath, "RICEMATH_ORTHOPOLY_WASM must name the wasm module");
});
assert.ok(resultsPath && wasmPath);
const wrapper = await load(await readFile(wasmPath));
setEngine(wrapper);
setErrorFactory((code, message): Error => Object.assign(new Error(message), { code }));
const num = (token: string): number => fromBits(token.slice(1)) ?? NaN;
const zeros = (count: number): number[][] => Array.from({ length: count }, (): number[] => [0]);
const list = (token: string): number[][] =>
  token === "a"
    ? []
    : token
        .slice(1)
        .split(",")
        .map((hex: string): number[] => [num("x" + hex)]);
const families = [
  "legendre",
  "chebyshev_t",
  "chebyshev_u",
  "hermite_h",
  "hermite_he",
  "laguerre",
  "gegenbauer",
  "jacobi",
];
const hex = (value: number): string => "x" + toBits(value);
/** Build the Excel arguments of one results line; output ranges are zero filled. */
function excelArguments(routine: string, args: string[]): unknown[] {
  const count = Number(args.at(-1)?.slice(1));
  const [first = "", second = ""] = args;
  if (/^gauss_(chebyshev_[tu]|legendre|lobatto_legendre|radau_legendre)$/.test(routine)) {
    return [zeros(count), zeros(count)];
  }
  if (/^gauss_(hermite|hermite_e|laguerre|gen_laguerre|gegenbauer|jacobi)$/.test(routine)) {
    return [...args.slice(0, -1).map(num), zeros(count), zeros(count), zeros(count)];
  }
  if (
    routine === "recurrence_coefficients" ||
    routine === "recurrence_table" ||
    routine.startsWith("family_")
  ) {
    const [name = "", a = "0", b = "0"] = first.slice(1).split(":");
    const parameters = [a, b].map((t: string): number => (t === "0" ? 0 : num("x" + t)));
    const code = families.indexOf(name);
    if (routine.startsWith("family_")) return [code, ...parameters];
    if (routine === "recurrence_coefficients")
      return [code, Number(second.slice(1)), ...parameters];
    return [code, zeros(count), zeros(count), ...parameters];
  }
  if (routine.endsWith("_series")) return [list(first), num(second)];
  if (routine === "stieltjes" || routine === "lanczos") {
    return [list(first), list(second), zeros(count), zeros(count), zeros(2 * count)];
  }
  if (routine === "gauss_from_recurrence") {
    const size = list(first).length;
    return [list(first), list(second), zeros(size), zeros(size), zeros(size)];
  }
  if (routine.endsWith("_all")) return [...args.slice(0, -1).map(num), zeros(count)];
  return args.map((t: string): number => (t.startsWith("i") ? Number(t.slice(1)) : num(t)));
}
/** Write a result in the form of the results file. */
function encode(routine: string, result: unknown): string {
  if (routine === "family_check") {
    assert.equal(result, 1);
    return "";
  }
  if (routine === "family_is_symmetric") return `i${String(result)}`;
  if (typeof result === "number") return hex(result);
  const rows = result as number[][];
  if (routine.endsWith("_with_derivative") || routine === "recurrence_coefficients")
    return (rows[0] ?? []).map(hex).join(" ");
  return Array.from({ length: rows[0]?.length ?? 0 }, (_: unknown, i: number): string => {
    return "a" + rows.map((row: number[]): string => toBits(row[i] ?? NaN)).join(",");
  }).join(" ");
}
const replayed = new Map<string, number>();
const unbound = new Map<string, number>();
await test("Given the results file, when bound functions replay, then bits are equal", (): void => {
  for (const call of readResults(resultsPath)) {
    const fn = bound[call.routine];
    const seen = typeof fn === "function" ? replayed : unbound;
    seen.set(call.routine, (seen.get(call.routine) ?? 0) + 1);
    if (typeof fn !== "function") continue;
    const at = `${call.routine} ${call.args.join(" ")}`;
    const run = (): unknown => (fn as Bound)(...excelArguments(call.routine, call.args));
    if (call.status === 0) {
      assert.equal(encode(call.routine, run()), call.output, at);
      continue;
    }
    // The degree check of the wrapper functions turns an order above MAX_ORDER into #NUM!.
    const checked = !/^(gauss|stieltjes|lanczos)/.test(call.routine);
    const range = call.status === 2 && checked && call.args[0]?.startsWith("i");
    const code = call.status === 1 || range ? "#NUM!" : "#VALUE!";
    assert.throws(
      run,
      (e: unknown): boolean => e instanceof Error && "code" in e && e.code === code,
      at,
    );
  }
  const total = [...replayed.values()].reduce((a: number, b: number): number => a + b, 0);
  const rest = [...unbound].map(([name, n]: [string, number]): string => `${name}=${String(n)}`);
  console.log(
    `replayed ${String(total)} f64 lines with equal bits; not bound yet: ${rest.join(" ")}`,
  );
  assert.ok(total > 0);
});
await test("Given each f64 member of the wrapper, when replayed, then it has a function", (): void => {
  // Numeric worksheet cells cannot hold the infinite support endpoints of unbounded families.
  const skip = ["family_support"];
  for (const member of Object.keys(wrapper.f64)) {
    // JavaScript number forms accept bigint records or round to f32; worksheet cells use f64.
    if (/(F32|Ratio)$/.test(member)) {
      assert.equal(
        typeof wrapper.f64[member.replace(/(F32|Ratio)$/, "") as keyof typeof wrapper.f64],
        "function",
      );
      continue;
    }
    const name = member.replace(/[A-Z]/g, (c: string): string => "_" + c.toLowerCase());
    if (skip.includes(name)) continue;
    // The work length is a buffer size for the C ABI; a sheet needs no buffer, so no custom function.
    if (name === "zernike_fit_work_len") continue;
    assert.equal(typeof bound[name], "function", `no custom function for ${member}`);
    // The reference files of tests/ replay these members in legendre_zernike.test.ts.
    if (/^(assoc_legendre|complex_spherical|real_spherical|zernike)/.test(name)) continue;
    assert.ok((replayed.get(name) ?? 0) > 0, `no replayed line for ${name}`);
  }
});

await test("Given invalid families, when queried, then Excel errors preserve the input", (): void => {
  for (const name of ["family_check", "family_is_symmetric"]) {
    assert.equal(typeof bound[name], "function");
    const fn = bound[name] as Bound;
    for (const code of [-1, 0.5, 8, NaN, Infinity]) {
      assert.throws((): unknown => fn(code), /family/);
    }
    if (name !== "family_check") continue;
    for (const [code, a, b] of [
      [5, -1, 0],
      [6, 0, 0],
      [7, 0, -1],
      [5, NaN, 0],
      [7, 0, Infinity],
    ]) {
      assert.throws(
        (): unknown => fn(code, a, b),
        (error: unknown): boolean =>
          error instanceof Error && "code" in error && error.code === "#NUM!",
      );
    }
  }
});

await test("Given reference family parameters, when queried, then validation and symmetry agree", (): void => {
  const rows = readFixture("tests/data/recurrence_uncertain_reference.tsv");
  let checked = 0;
  for (const [name = "", k, a, b, output, alpha] of rows) {
    if (k !== "0" || output !== "alpha") continue;
    const code = families.indexOf(name);
    assert.ok(code >= 0, name);
    assert.equal(functions.family_check(code, Number(a), Number(b)), 1, name);
    // For these reference families, zero monic alpha_0 identifies a symmetric weight.
    assert.equal(
      functions.family_is_symmetric(code, Number(a), Number(b)),
      Number(Number(alpha) === 0),
      name,
    );
    checked++;
  }
  assert.ok(checked > 0);
});
