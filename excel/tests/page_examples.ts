// Replay the formulas of the examples in docs/excel.md through the add-in code.
// A formula is `=ORTHOPOLY.NAME(args)`. An argument is a number, a cell range such as `A1:A3`
// (a range of zeros, used for its size), or an array constant such as `{1, 2; 3, 4}`.
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/orthopoly.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import type { ExcelErrorCode } from "../src/engine.ts";
import * as f from "../src/functions.ts";
import * as z from "../src/legendre_zernike.ts";
import * as u from "../src/uncertain.ts";

/** An Excel error cell: the code in the cell and the hover message. */
class CellError extends Error {
  code: ExcelErrorCode;
  constructor(code: ExcelErrorCode, message: string) {
    super(message);
    this.code = code;
  }
}

/** Load the module and install the engine and the error factory. */
export async function setup(wasmPath: string): Promise<void> {
  setEngine(await load(await readFile(wasmPath)));
  setErrorFactory((code: ExcelErrorCode, message: string): Error => new CellError(code, message));
}

/** Show a number as the General format shows it, with 12 significant digits. */
const show = (value: number): string => String(Number(value.toPrecision(12)));

/** Show one cell of a result: a number, a note text, or an error code. */
const showCell = (cell: Cell): string =>
  cell instanceof CellError ? cell.code : typeof cell === "number" ? show(cell) : String(cell);

/** Count the cells of a range such as `B2:D4`. */
function rangeRows(text: string): number[][] {
  const m = /^([A-Z]+)(\d+):([A-Z]+)(\d+)$/.exec(text);
  if (!m) throw new Error(`not a range: ${text}`);
  const col = (letters: string): number => {
    let n = 0;
    for (let i = 0; i < letters.length; i++) n = n * 26 + letters.charCodeAt(i) - 64;
    return n;
  };
  const rows = Number(m[4]) - Number(m[2]) + 1;
  const cols = col(m[3] ?? "") - col(m[1] ?? "") + 1;
  return Array.from({ length: rows }, (): number[] => new Array<number>(cols).fill(0));
}

type Cell = number | string | Error;
type Arg = number | number[][] | Cell[][];

/** Parse one argument. */
function parseArg(text: string): Arg {
  const t = text.trim();
  if (t.startsWith("{")) {
    return t
      .slice(1, -1)
      .split(";")
      .map((row: string): number[] => row.split(",").map(Number));
  }
  return t.includes(":") ? rangeRows(t) : Number(t);
}

/** Split the argument text at commas that are outside braces. */
function splitArgs(text: string): string[] {
  const out: string[] = [];
  let depth = 0;
  let start = 0;
  for (let i = 0; i < text.length; i++) {
    const c = text.charAt(i);
    if (c === "{") depth++;
    if (c === "}") depth--;
    if (c === "," && depth === 0) {
      out.push(text.slice(start, i));
      start = i + 1;
    }
  }
  out.push(text.slice(start));
  return out;
}

/** Run a formula and return the lines of its printed result. */
export function evaluate(formula: string): string[] {
  const m = /^=ORTHOPOLY\.([A-Z_]+)\((.*)\)$/.exec(formula.trim());
  if (!m) throw new Error(`not an ORTHOPOLY formula: ${formula}`);
  const all = { ...f, ...z, ...u } as unknown as Record<string, (...a: Arg[]) => Arg>;
  const fn = all[(m[1] ?? "").toLowerCase()];
  if (!fn) throw new Error(`unknown function: ${m[1] ?? ""}`);
  try {
    const value = fn(...splitArgs(m[2] ?? "").map(parseArg));
    if (typeof value === "number") return [show(value)];
    return [
      `spills ${String(value.length)} rows:`,
      ...value.map((r: Cell[]): string => r.map(showCell).join("  ").trimEnd()),
    ];
  } catch (error) {
    if (!(error instanceof CellError)) throw error;
    return [`${error.code}  (hover: ${error.message})`];
  }
}
