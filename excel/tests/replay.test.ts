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
  token === "a" ? [] : token.slice(1).split(",").map((hex: string): number[] => [num("x" + hex)]);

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
  return args.map((token: string): number =>
    token.startsWith("i") ? Number(token.slice(1)) : num(token),
  );
}

/** Write a result in the form of the results file. */
function encode(routine: string, result: unknown): string {
  if (typeof result === "number") return "x" + toBits(result);
  const rows = result as number[][];
  const width = rows[0]?.length ?? 0;
  if (routine.endsWith("_with_derivative")) {
    return (rows[0] ?? []).map((value: number): string => "x" + toBits(value)).join(" ");
  }
  return Array.from({ length: width }, (_: unknown, i: number): string => {
    return "a" + rows.map((row: number[]): string => toBits(row[i] ?? NaN)).join(",");
  }).join(" ");
}

const calls = readResults(resultsPath);
const unbound = new Map<string, number>();
const replayed = new Map<string, number>();
const bump = (map: Map<string, number>, key: string): void => {
  map.set(key, (map.get(key) ?? 0) + 1);
};

await test("Given the results file, when bound functions replay, then bits are equal", (): void => {
  for (const [index, call] of calls.entries()) {
    const fn = bound[call.routine];
    const at = `line ${index}: ${call.routine} ${call.args.join(" ")}`;
    if (typeof fn !== "function") {
      bump(unbound, call.routine);
      continue;
    }
    bump(replayed, call.routine);
    const run = (): unknown => (fn as Bound)(...excelArguments(call.routine, call.args));
    if (call.status === 0) {
      assert.equal(encode(call.routine, run()), call.output, at);
    } else {
      // The degree check of the wrapper functions turns an order above MAX_ORDER into #NUM!.
      const degreeChecked = /^[a-z]+_[a-z]+(_with_derivative)?$/.test(call.routine);
      const code =
        call.status === 1 || (call.status === 2 && degreeChecked && call.args[0]?.startsWith("i"))
          ? "#NUM!"
          : "#VALUE!";
      assert.throws(
        run,
        (e: unknown): boolean => e instanceof Error && "code" in e && e.code === code,
        at,
      );
    }
  }
  const total = [...replayed.values()].reduce((a: number, b: number): number => a + b, 0);
  const rest = [...unbound].map(([name, n]: [string, number]): string => `${name}=${n}`);
  console.log(`replayed ${total} f64 lines with equal bits; not bound yet: ${rest.join(" ")}`);
  assert.ok(total > 0);
});

await test("Given the 21 functions of this row, when replayed, then each has lines", (): void => {
  const names = (
    "chebyshev_u_with_derivative chebyshev_u_all stieltjes lanczos gauss_chebyshev_t " +
    "gauss_chebyshev_u gegenbauer_c gegenbauer_c_with_derivative gegenbauer_c_all " +
    "gauss_from_recurrence hermite_h hermite_h_with_derivative hermite_h_all hermite_he " +
    "hermite_he_with_derivative hermite_he_all jacobi_p jacobi_p_with_derivative jacobi_p_all " +
    "laguerre_l laguerre_l_with_derivative"
  ).split(" ");
  assert.equal(names.length, 21);
  for (const name of names) assert.ok((replayed.get(name) ?? 0) > 0, name);
});

await test("Given the fixture files, when read, then the row counts match", (): void => {
  const dir = new URL("../../tests/fixtures/", import.meta.url).pathname;
  const sizes: [string, number][] = [
    ["discrete", 2600],
    ["discrete_f32", 2600],
    ["eval", 4012],
    ["eval_f32", 3976],
  ];
  for (const [name, rows] of sizes) {
    assert.equal(readFixture(`${dir}${name}.tsv`).rows.length, rows, name);
  }
  const eval64 = readFixture(`${dir}eval.tsv`);
  const column = eval64.columns.indexOf("function");
  for (const row of eval64.rows) {
    const name = row[column] ?? "";
    assert.ok(replayed.has(name) || unbound.has(name), name);
  }
});
