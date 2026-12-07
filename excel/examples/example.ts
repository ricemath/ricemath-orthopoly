// Print a small sheet of ORTHOPOLY formulas and their cells, as an Excel user sees them.
// Usage: node --experimental-strip-types excel/examples/example.ts <module.wasm>
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/orthopoly.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import type { ExcelErrorCode } from "../src/engine.ts";
import * as f from "../src/functions.ts";

/** An Excel error cell: the code in the cell and the hover message. */
class CellError extends Error {
  code: ExcelErrorCode;
  constructor(code: ExcelErrorCode, message: string) {
    super(message);
    this.code = code;
  }
}

const path = process.argv[2];
if (!path) throw new Error("usage: example.ts <ricemath_orthopoly_wasm.wasm>");
setEngine(await load(await readFile(path)));
setErrorFactory((code: ExcelErrorCode, message: string): Error => new CellError(code, message));

/** Show a number as the General format shows it, with 12 significant digits. */
const show = (value: number): string => String(Number(value.toPrecision(12)));
const range = (n: number): number[][] => Array.from({ length: n }, (): number[] => [0]);

const rows: [string, string, () => number | number[][]][] = [
  ["A1", "=ORTHOPOLY.LEGENDRE_P(3, 0.3)", () => f.legendre_p(3, 0.3)],
  ["A2", "=ORTHOPOLY.CHEBYSHEV_T(7, 0.3)", () => f.chebyshev_t(7, 0.3)],
  ["A3", "=ORTHOPOLY.HERMITE_H(4, 1.5)", () => f.hermite_h(4, 1.5)],
  ["A4", "=ORTHOPOLY.JACOBI_P(2, 0.5, 1.5, 0.25)", () => f.jacobi_p(2, 0.5, 1.5, 0.25)],
  ["A5", "=ORTHOPOLY.GAUSS_LEGENDRE(C1:C3, D1:D3)", () => f.gauss_legendre(range(3), range(3))],
  ["A6", "=ORTHOPOLY.LEGENDRE_P(-1, 0.3)", () => f.legendre_p(-1, 0.3)],
  ["A7", "=ORTHOPOLY.GAUSS_LEGENDRE(C1:C2, D1:D3)", () => f.gauss_legendre(range(2), range(3))],
];

console.log("Cell  Formula                                  Result");
for (const [cell, formula, run] of rows) {
  const head = `${cell.padEnd(6)}${formula.padEnd(41)}`;
  try {
    const value = run();
    if (typeof value === "number") {
      console.log(`${head}${show(value)}`);
    } else {
      console.log(`${head}spills ${String(value.length)} rows:`);
      for (const row of value) console.log(`${" ".repeat(47)}${row.map(show).join("  ")}`);
    }
  } catch (error) {
    if (!(error instanceof CellError)) throw error;
    console.log(`${head}${error.code}  (hover: ${error.message})`);
  }
}
