import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/orthopoly.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { fromBits, readFixture, readResults, toBits } from "./lib/fixtures.ts";

type Bound = (...args: unknown[]) => unknown;
const bound: Record<string, unknown> = { ...functions };
const resultsPath = process.env.RICEMATH_ORTHOPOLY_RESULTS;
const wasmPath = process.env.RICEMATH_ORTHOPOLY_WASM;
await test("Given no results file, when the replay starts, then it fails", (): void => {
  assert.ok(resultsPath, "RICEMATH_ORTHOPOLY_RESULTS must name the results file");
  assert.ok(wasmPath, "RICEMATH_ORTHOPOLY_WASM must name the wasm module");
});
assert.ok(resultsPath && wasmPath);
setEngine(await load(await readFile(wasmPath)));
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
const hex = (value: number): string => "x" + toBits(value);

/** Build the Excel arguments of one results line; output ranges are zero filled. */
function excelArguments(routine: string, args: string[]): unknown[] {
  const count = Number(args.at(-1)?.slice(1));
  const [first = "", second = ""] = args;
  if (/^gauss_chebyshev_[tu]$/.test(routine)) return [zeros(count), zeros(count)];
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
  if (typeof result === "number") return hex(result);
  const rows = result as number[][];
  if (routine.endsWith("_with_derivative")) return (rows[0] ?? []).map(hex).join(" ");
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
    const checked = /^[a-z]+_[a-z]+(_with_derivative)?$/.test(call.routine);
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
await test("Given the 21 functions of this row, when replayed, then each has lines", (): void => {
  const names = Object.keys(bound).filter(
    (name: string): boolean => !name.startsWith("chebyshev_t"),
  );
  assert.equal(names.length, 22); // the 21 functions and chebyshev_u
  for (const name of names) assert.ok((replayed.get(name) ?? 0) > 0, name);
});
await test("Given the fixture files, when read, then the row counts match", (): void => {
  const dir = new URL("../../tests/fixtures/", import.meta.url).pathname;
  const sizes = { discrete: 2600, discrete_f32: 2600, eval: 4012, eval_f32: 3976 };
  for (const [name, rows] of Object.entries(sizes)) {
    assert.equal(readFixture(`${dir}${name}.tsv`).length - 1, rows, name);
  }
});
